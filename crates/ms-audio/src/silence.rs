//! Native voice-activity and silence detection ported from `silences.js`.
//! All timestamps are in seconds of the original take.

use std::path::Path;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::decode::{decode_file, AudioPcm};

/// Energy analysis window step in seconds (10 ms).
pub const STEP_SEC: f64 = 0.01;

/// Floor energy in decibels when no samples are present.
const FLOOR_DB: f32 = -90.0;

/// Minimum dB threshold for voice activity detection.
const MIN_THRESHOLD_DB: f32 = -62.0;

/// Configuration for silence detection and kept-interval computation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SilenceOptions {
    /// Fine-tuning offset (in dB) added to the adaptive threshold.
    pub finesse_db: f32,
    /// Air margin (in seconds) preserved before and after each speech segment.
    pub margin_sec: f64,
    /// Maximum gap (in seconds) between active frames to merge into one speech segment.
    pub join_sec: f64,
    /// Minimum duration (in seconds) of a speech segment to be kept.
    pub min_speech_sec: f64,
    /// Maximum gap (in seconds) between padded speech segments to merge in `compute_kept_intervals`.
    pub keep_join_sec: f64,
    /// Extra tail padding (in seconds) appended to the final kept interval.
    pub tail_pad_sec: f64,
    /// Whether silence cutting is enabled.
    pub silences_enabled: bool,
}

impl Default for SilenceOptions {
    fn default() -> Self {
        Self {
            finesse_db: 0.0,
            margin_sec: 0.08,
            join_sec: 0.22,
            min_speech_sec: 0.06,
            keep_join_sec: 0.09,
            tail_pad_sec: 0.30,
            silences_enabled: true,
        }
    }
}

/// Complete silence analysis report serialized by `ms-audio silences`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SilenceReport {
    pub duration_sec: f64,
    pub sample_rate: u32,
    pub step_sec: f64,
    pub speech: Vec<[f64; 2]>,
    pub kept: Vec<[f64; 2]>,
    pub gaps: Vec<[f64; 2]>,
    pub kept_duration_sec: f64,
    pub cut_duration_sec: f64,
    pub active_ratio: f64,
    pub options: SilenceOptions,
    pub elapsed_ms: f64,
}

fn percentile(values: &[f32], p: f64) -> f32 {
    if values.is_empty() {
        return FLOOR_DB;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let idx = ((p.clamp(0.0, 1.0) * sorted.len() as f64).floor() as usize).min(sorted.len() - 1);
    sorted[idx]
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Compute RMS energy in 10 ms steps, smoothed over a 50 ms centered window, in dB.
pub fn compute_energy_db(mono: &[f32], sample_rate: u32) -> Vec<f32> {
    if sample_rate == 0 || mono.is_empty() {
        return Vec::new();
    }
    let n = (sample_rate as f64 * STEP_SEC).round() as usize;
    if n == 0 || mono.len() < n {
        return Vec::new();
    }
    let k = mono.len() / n;
    let mut power = Vec::with_capacity(k);
    for i in 0..k {
        let start = i * n;
        let end = start + n;
        let sum: f64 = mono[start..end]
            .iter()
            .map(|&s| (s as f64) * (s as f64))
            .sum();
        power.push((sum / n as f64) as f32);
    }
    let mut db = Vec::with_capacity(k);
    for i in 0..k {
        let lo = i.saturating_sub(2);
        let hi = (i + 2).min(k - 1);
        let mut sum = 0.0f64;
        let mut count = 0usize;
        for &p in &power[lo..=hi] {
            sum += p as f64;
            count += 1;
        }
        let avg = sum / count.max(1) as f64;
        db.push((10.0 * (avg + 1e-9).log10()) as f32);
    }
    db
}

/// Adaptive voice-activity detection per 10 ms frame.
///
/// The threshold stays above the local room noise (+10 dB over a +/-5 s window)
/// while remaining well below the speaker's typical voice level (-14 dB),
/// floored at `-62 dB`, then offset by `finesse_db`.
pub fn detect_active_voice(db: &[f32], finesse_db: f32) -> Vec<u8> {
    if db.is_empty() {
        return Vec::new();
    }
    let mut act = vec![0u8; db.len()];
    let floor = percentile(db, 0.05);
    let voiced: Vec<f32> = db.iter().copied().filter(|&v| v > floor + 12.0).collect();
    let voice_level = percentile(&voiced, 0.6);

    let mut i = 0usize;
    while i < db.len() {
        let lo = i.saturating_sub(500);
        let hi = (i + 500).min(db.len());
        let local_noise = percentile(&db[lo..hi], 0.1);
        let threshold =
            MIN_THRESHOLD_DB.max((local_noise + 10.0).min(voice_level - 14.0)) + finesse_db;
        let end = (i + 25).min(db.len());
        for j in i..end {
            act[j] = u8::from(db[j] > threshold);
        }
        i += 25;
    }
    act
}

/// Extract speech segments from an active-frame mask, joining short gaps
/// and rejecting mouse clicks / short weak transients (`< 0.14 s` and `< ref - 9 dB`).
pub fn extract_speech_segments(
    act: &[u8],
    db: &[f32],
    join_sec: f64,
    min_speech_sec: f64,
) -> Vec<[f64; 2]> {
    let mut raw: Vec<[usize; 2]> = Vec::new();
    for (i, &flag) in act.iter().enumerate() {
        if flag == 0 {
            continue;
        }
        if let Some(last) = raw.last_mut() {
            if (i - last[1]) as f64 * STEP_SEC < join_sec {
                last[1] = i + 1;
                continue;
            }
        }
        raw.push([i, i + 1]);
    }

    let levels: Vec<f32> = raw
        .iter()
        .map(|&[a, b]| {
            let b_clamped = b.min(db.len());
            let a_clamped = a.min(b_clamped);
            percentile(&db[a_clamped..b_clamped], 0.8)
        })
        .collect();
    let ref_level = if levels.is_empty() {
        FLOOR_DB
    } else {
        percentile(&levels, 0.6)
    };

    raw.into_iter()
        .zip(levels)
        .filter(|&([a, b], level)| {
            let dur = (b - a) as f64 * STEP_SEC;
            dur >= min_speech_sec && !(dur < 0.14 && level < ref_level - 9.0)
        })
        .map(|([a, b], _)| [a as f64 * STEP_SEC, b as f64 * STEP_SEC])
        .collect()
}

/// Merge overlapping or nearby intervals separated by at most `max_gap` seconds.
pub fn merge_intervals(intervals: &[[f64; 2]], max_gap: f64) -> Vec<[f64; 2]> {
    let mut sorted: Vec<[f64; 2]> = intervals.to_vec();
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = Vec::new();
    for [a, b] in sorted {
        if let Some(last) = out.last_mut() {
            if a <= last[1] + max_gap {
                last[1] = last[1].max(b);
                continue;
            }
        }
        out.push([a, b]);
    }
    out
}

/// Subtract `removed` intervals from `kept`, discarding leftover slivers `<= 0.05 s`.
pub fn subtract_intervals(kept: &[[f64; 2]], removed: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut result = kept.to_vec();
    for &[r0, r1] in removed {
        let mut next = Vec::with_capacity(result.len());
        for [a, b] in result {
            if r1 <= a || r0 >= b {
                next.push([a, b]);
            } else {
                if r0 - a > 0.05 {
                    next.push([a, r0]);
                }
                if b - r1 > 0.05 {
                    next.push([r1, b]);
                }
            }
        }
        result = next;
    }
    result
}

/// Compute the final kept intervals from speech segments, margins, manual cuts, and restored silences.
pub fn compute_kept_intervals(
    speech: &[[f64; 2]],
    duration_sec: f64,
    margin_sec: f64,
    join_sec: f64,
    removed: &[[f64; 2]],
    restored: &[[f64; 2]],
    silences_enabled: bool,
) -> Vec<[f64; 2]> {
    let duration_sec = duration_sec.max(0.0);
    let mut base = if silences_enabled {
        let padded: Vec<[f64; 2]> = speech
            .iter()
            .map(|&[a, b]| {
                [
                    (a - margin_sec).max(0.0),
                    (b + margin_sec).min(duration_sec),
                ]
            })
            .collect();
        merge_intervals(&padded, join_sec)
    } else if duration_sec > 0.0 {
        vec![[0.0, duration_sec]]
    } else {
        Vec::new()
    };

    if silences_enabled {
        if let Some(last) = base.last_mut() {
            last[1] = (last[1] + 0.3).min(duration_sec);
        }
    }

    let combined = if restored.is_empty() {
        base
    } else {
        let mut all = base;
        all.extend_from_slice(restored);
        merge_intervals(&all, 0.001)
    };

    subtract_intervals(&combined, removed)
        .into_iter()
        .map(|[a, b]| [round3(a), round3(b)])
        .collect()
}

/// Return the silence gaps (> 0.05 s) between kept intervals over `[0, duration_sec]`.
pub fn silence_gaps(kept: &[[f64; 2]], duration_sec: f64) -> Vec<[f64; 2]> {
    let mut gaps = Vec::new();
    let mut pos = 0.0;
    for &[a, b] in kept {
        if a - pos > 0.05 {
            gaps.push([round3(pos), round3(a)]);
        }
        pos = pos.max(b);
    }
    if duration_sec - pos > 0.05 {
        gaps.push([round3(pos), round3(duration_sec)]);
    }
    gaps
}

/// Total duration (in seconds) of all kept intervals.
pub fn kept_duration(kept: &[[f64; 2]]) -> f64 {
    kept.iter().map(|&[a, b]| (b - a).max(0.0)).sum()
}

/// Project a timestamp from the original take to the compacted montage timeline.
pub fn take_to_montage_time(t: f64, kept: &[[f64; 2]]) -> f64 {
    let mut acc = 0.0;
    for &[a, b] in kept {
        if t < b {
            return acc + (t - a).max(0.0);
        }
        acc += (b - a).max(0.0);
    }
    acc
}

/// Project a timestamp from the compacted montage timeline back to the original take.
pub fn montage_to_take_time(m: f64, kept: &[[f64; 2]]) -> f64 {
    let mut acc = 0.0;
    for &[a, b] in kept {
        let len = (b - a).max(0.0);
        if m < acc + len {
            return a + (m - acc);
        }
        acc += len;
    }
    kept.last().map_or(0.0, |&[_, b]| b)
}

/// Return `true` when `t` falls inside any half-open interval `[a, b)`.
pub fn is_in_intervals(t: f64, intervals: &[[f64; 2]]) -> bool {
    intervals.iter().any(|&[a, b]| t >= a && t < b)
}

/// Slowly level voice volume over a 2 s window, clamped to `[0.45, 2.2]`,
/// measured only on active-voice frames.
pub fn equalize_voice_level(samples: &mut [f32], act: &[u8], kept: &[[f64; 2]], sample_rate: u32) {
    if sample_rate == 0 || samples.is_empty() || act.is_empty() {
        return;
    }
    let block = (0.1 * sample_rate as f64).round() as usize;
    if block == 0 {
        return;
    }
    let n = samples.len().div_ceil(block);
    if n < 5 {
        return;
    }

    let mut energy = vec![0.0f64; n];
    let mut count = vec![0.0f64; n];
    for i in 0..n {
        let take_t =
            montage_to_take_time((i as f64 + 0.5) * block as f64 / sample_rate as f64, kept);
        let idx = (take_t / STEP_SEC).floor().max(0.0) as usize;
        if act.get(idx).copied().unwrap_or(0) == 0 {
            continue;
        }
        let start = i * block;
        let end = (start + block).min(samples.len());
        let mut j = start;
        while j < end {
            let s = samples[j] as f64;
            energy[i] += s * s;
            count[i] += 1.0;
            j += 4;
        }
    }

    let mut cum_e = Vec::with_capacity(n + 1);
    let mut cum_k = Vec::with_capacity(n + 1);
    cum_e.push(0.0f64);
    cum_k.push(0.0f64);
    for i in 0..n {
        cum_e.push(cum_e[i] + energy[i]);
        cum_k.push(cum_k[i] + count[i]);
    }
    if cum_k[n] <= 0.0 {
        return;
    }

    let target = (cum_e[n] / cum_k[n]).sqrt();
    let mut gains = vec![1.0f64; n];
    let mut last_gain = 1.0f64;
    let min_q = block as f64 / 4.0;
    for (i, slot) in gains.iter_mut().enumerate() {
        let a = i.saturating_sub(10);
        let b = (i + 11).min(n);
        let q = cum_k[b] - cum_k[a];
        if q > min_q {
            let local_rms = ((cum_e[b] - cum_e[a]) / q + 1e-12).sqrt();
            last_gain = (target / local_rms).powf(0.75).clamp(0.45, 2.2);
        }
        *slot = last_gain;
    }

    for (i, sample) in samples.iter_mut().enumerate() {
        let pos = i as f64 / block as f64 - 0.5;
        let a = (pos.floor().max(0.0) as usize).min(n - 1);
        let b = (a + 1).min(n - 1);
        let f = (pos - a as f64).clamp(0.0, 1.0);
        let g = gains[a] * (1.0 - f) + gains[b] * f;
        *sample = (*sample as f64 * g) as f32;
    }
}

/// Analyze an in-memory PCM buffer and produce a `SilenceReport`.
pub fn analyze_silences_pcm(
    pcm: &AudioPcm,
    opts: &SilenceOptions,
) -> Result<SilenceReport, String> {
    if pcm.sample_rate == 0 || pcm.channels == 0 {
        return Err("invalid audio buffer: zero sample rate or channels".to_string());
    }
    let started = Instant::now();
    let duration_sec = pcm.duration_sec();
    let mono = pcm.to_mono();
    let db = compute_energy_db(&mono, pcm.sample_rate);
    let act = detect_active_voice(&db, opts.finesse_db);
    let active_frames = act.iter().filter(|&&v| v != 0).count();
    let active_ratio = if act.is_empty() {
        0.0
    } else {
        round3(active_frames as f64 / act.len() as f64)
    };
    let speech = extract_speech_segments(&act, &db, opts.join_sec, opts.min_speech_sec);
    let kept = compute_kept_intervals(
        &speech,
        duration_sec,
        opts.margin_sec,
        opts.keep_join_sec,
        &[],
        &[],
        opts.silences_enabled,
    );
    let gaps = silence_gaps(&kept, duration_sec);
    let kept_dur = round3(kept_duration(&kept));
    let cut_dur = round3((duration_sec - kept_dur).max(0.0));

    Ok(SilenceReport {
        duration_sec: round3(duration_sec),
        sample_rate: pcm.sample_rate,
        step_sec: STEP_SEC,
        speech: speech
            .into_iter()
            .map(|[a, b]| [round3(a), round3(b)])
            .collect(),
        kept,
        gaps,
        kept_duration_sec: kept_dur,
        cut_duration_sec: cut_dur,
        active_ratio,
        options: opts.clone(),
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
    })
}

/// Decode an audio file and analyze its voice/silence structure.
pub fn analyze_silences_file(path: &Path, opts: &SilenceOptions) -> Result<SilenceReport, String> {
    let pcm = decode_file(path)?;
    analyze_silences_pcm(&pcm, opts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn speech_with_silence_pcm(sr: u32) -> AudioPcm {
        let total_sec = 4.0;
        let frames = (sr as f64 * total_sec).round() as usize;
        let mut samples = vec![0.0005f32; frames];
        // Active speech burst 1: 0.5s..1.4s
        let s1 = (sr as f64 * 0.5) as usize;
        let e1 = (sr as f64 * 1.4) as usize;
        for (i, s) in samples[s1..e1].iter_mut().enumerate() {
            *s = (TAU * 220.0 * i as f32 / sr as f32).sin() * 0.35;
        }
        // Short weak click at 2.0s (0.04s, low amp)
        let c0 = (sr as f64 * 2.0) as usize;
        let c1 = (sr as f64 * 2.04) as usize;
        for (i, s) in samples[c0..c1].iter_mut().enumerate() {
            *s = (TAU * 900.0 * i as f32 / sr as f32).sin() * 0.04;
        }
        // Active speech burst 2: 2.6s..3.5s
        let s2 = (sr as f64 * 2.6) as usize;
        let e2 = (sr as f64 * 3.5) as usize;
        for (i, s) in samples[s2..e2].iter_mut().enumerate() {
            *s = (TAU * 180.0 * i as f32 / sr as f32).sin() * 0.35;
        }
        AudioPcm {
            samples,
            sample_rate: sr,
            channels: 1,
        }
    }

    #[test]
    fn energy_db_matches_silence_and_tone() {
        let sr = 16_000;
        let pcm = speech_with_silence_pcm(sr);
        let db = compute_energy_db(&pcm.samples, sr);
        assert_eq!(db.len(), 400);
        // Silence region near t=0.2s should be very low
        assert!(db[20] < -55.0, "expected silence <-55 dB, got {}", db[20]);
        // Speech region near t=1.0s should be loud
        assert!(db[100] > -20.0, "expected speech >-20 dB, got {}", db[100]);
    }

    #[test]
    fn detects_two_speech_segments_and_rejects_mouse_click() {
        let sr = 16_000;
        let pcm = speech_with_silence_pcm(sr);
        let opts = SilenceOptions::default();
        let report = analyze_silences_pcm(&pcm, &opts).expect("analyze_silences_pcm");

        assert_eq!(
            report.speech.len(),
            2,
            "expected 2 speech segments (click rejected), got {:?}",
            report.speech
        );
        assert!((report.speech[0][0] - 0.5).abs() < 0.06);
        assert!((report.speech[0][1] - 1.4).abs() < 0.06);
        assert!((report.speech[1][0] - 2.6).abs() < 0.06);
        assert!((report.speech[1][1] - 3.5).abs() < 0.06);
        assert!(!report.gaps.is_empty());
        assert!(report.kept_duration_sec < report.duration_sec);
    }

    #[test]
    fn interval_math_and_time_projection_roundtrip() {
        let speech = vec![[0.5, 1.5], [2.5, 3.5]];
        let kept = compute_kept_intervals(&speech, 4.0, 0.08, 0.09, &[], &[], true);
        assert_eq!(kept.len(), 2);
        // Last interval gets +0.3s tail pad clamped to duration
        assert!((kept[1][1] - 3.88).abs() < 0.005);

        let gaps = silence_gaps(&kept, 4.0);
        assert_eq!(gaps.len(), 3);
        assert!((gaps[0][0] - 0.0).abs() < 0.001);

        let total = kept_duration(&kept);
        let mid_take = 2.8;
        let mid_montage = take_to_montage_time(mid_take, &kept);
        let back = montage_to_take_time(mid_montage, &kept);
        assert!((back - mid_take).abs() < 1e-6);
        assert!(is_in_intervals(mid_take, &kept));
        assert!(!is_in_intervals(0.1, &kept));
        assert!(total > 2.0 && total < 3.0);

        let after_cut = subtract_intervals(&kept, &[[0.9, 1.2]]);
        assert_eq!(after_cut.len(), 3);
    }

    #[test]
    fn merge_intervals_combines_close_spans() {
        let merged = merge_intervals(&[[2.0, 3.0], [0.5, 1.0], [1.05, 1.5]], 0.1);
        assert_eq!(merged, vec![[0.5, 1.5], [2.0, 3.0]]);
    }

    #[test]
    fn equalize_voice_level_brings_quiet_section_up() {
        let sr = 8_000u32;
        let total = sr as usize * 4;
        let mut samples = vec![0.0f32; total];
        for (i, sample) in samples.iter_mut().enumerate().take(sr as usize * 2) {
            *sample = (TAU * 200.0 * i as f32 / sr as f32).sin() * 0.5;
        }
        for (i, sample) in samples
            .iter_mut()
            .enumerate()
            .take(total)
            .skip(sr as usize * 2)
        {
            *sample = (TAU * 200.0 * i as f32 / sr as f32).sin() * 0.15;
        }
        let before_quiet = samples[sr as usize * 3..sr as usize * 3 + 400]
            .iter()
            .map(|s| s * s)
            .sum::<f32>()
            .sqrt();
        let act = vec![1u8; 400];
        let kept = vec![[0.0, 4.0]];
        equalize_voice_level(&mut samples, &act, &kept, sr);
        let after_quiet = samples[sr as usize * 3..sr as usize * 3 + 400]
            .iter()
            .map(|s| s * s)
            .sum::<f32>()
            .sqrt();
        assert!(
            after_quiet > before_quiet * 1.3,
            "expected quiet voice to be boosted: before={before_quiet}, after={after_quiet}"
        );
    }
}
