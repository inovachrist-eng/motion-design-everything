use std::f32::consts::PI;
use std::path::Path;
use std::time::Instant;

use ebur128::{EbuR128, Mode};
use realfft::RealFftPlanner;
use serde::{Deserialize, Serialize};

use crate::decode::{decode_file, AudioPcm};

pub const MAX_HITS: usize = 512;
const SHAPE_STEP_SEC: f64 = 0.2;
const SILENCE_THRESHOLD_DB: f64 = -45.0;
const SILENCE_MIN_SEC: f64 = 0.3;
const ABRUPT_END_WINDOW_SEC: f64 = 0.04;
const ABRUPT_END_THRESHOLD_DB: f64 = -32.0;
const HIT_THRESHOLD_DB: f64 = -36.0;
const HIT_RISE_DB: f64 = 8.0;
const HIT_MIN_GAP_SEC: f64 = 0.14;
const FLOOR_DB: f64 = -90.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioAnalysis {
    pub duration_sec: f64,
    pub sample_rate: u32,
    pub channels: usize,
    pub loudness_lufs: Option<f64>,
    pub true_peak_db: Option<f64>,
    pub sub_bass_db: Option<f64>,
    pub low_hits: Vec<f64>,
    pub high_hits: Vec<f64>,
    pub shape: String,
    pub silences: Vec<[f64; 2]>,
    pub abrupt_end: bool,
    pub warnings: Vec<String>,
    pub elapsed_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FftFrame {
    pub t: f64,
    pub rms: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub bands: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FftReport {
    pub duration_sec: f64,
    pub fps: f64,
    pub bands: usize,
    pub sample_rate: u32,
    pub frames: Vec<FftFrame>,
    pub elapsed_ms: f64,
}

#[inline]
fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

#[inline]
fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

#[inline]
fn linear_to_db(lin: f64) -> f64 {
    if lin <= 1e-9 || !lin.is_finite() {
        FLOOR_DB
    } else {
        (20.0 * lin.log10()).max(FLOOR_DB)
    }
}

#[inline]
fn rms_db(samples: &[f32]) -> f64 {
    if samples.is_empty() {
        return FLOOR_DB;
    }
    let sum_sq: f64 = samples.iter().map(|&s| (s as f64) * (s as f64)).sum();
    let rms = (sum_sq / samples.len() as f64).sqrt();
    linear_to_db(rms)
}

fn hann_window(len: usize) -> Vec<f32> {
    if len <= 1 {
        return vec![1.0; len];
    }
    let denom = (len - 1) as f32;
    (0..len)
        .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / denom).cos()))
        .collect()
}

/// Computes BS.1770 integrated loudness (LUFS) and max true peak (dBTP).
pub(crate) fn measure_loudness(pcm: &AudioPcm) -> Result<(Option<f64>, Option<f64>), String> {
    let ch = pcm.channels.max(1) as u32;
    let sr = pcm.sample_rate.max(1);
    let mut ebur = EbuR128::new(ch, sr, Mode::I | Mode::TRUE_PEAK)
        .map_err(|e| format!("ebur128 init error: {e:?}"))?;
    ebur.add_frames_f32(&pcm.samples)
        .map_err(|e| format!("ebur128 process error: {e:?}"))?;

    let loudness_lufs = ebur
        .loudness_global()
        .ok()
        .filter(|v| v.is_finite())
        .map(round2);

    let mut max_peak_lin = 0.0f64;
    for c in 0..ch {
        if let Ok(p) = ebur.true_peak(c) {
            if p.is_finite() && p > max_peak_lin {
                max_peak_lin = p;
            }
        }
    }
    let true_peak_db = if max_peak_lin > 0.0 {
        Some(round2(linear_to_db(max_peak_lin)))
    } else {
        None
    };

    Ok((loudness_lufs, true_peak_db))
}

fn detect_hits(frames: &[(f64, f64)]) -> Vec<f64> {
    let mut hits = Vec::new();
    let Some(&(t0, db0)) = frames.first() else {
        return hits;
    };
    let mut last_hit = -1.0f64;
    if db0 > HIT_THRESHOLD_DB {
        hits.push(round2(t0));
        last_hit = t0;
    }
    for i in 1..frames.len() {
        let (now_t, now_db) = frames[i];
        let (_, prev_db) = frames[i - 1];
        if now_db > HIT_THRESHOLD_DB
            && now_db - prev_db >= HIT_RISE_DB
            && now_t - last_hit >= HIT_MIN_GAP_SEC
        {
            hits.push(round2(now_t));
            last_hit = now_t;
            if hits.len() >= MAX_HITS {
                break;
            }
        }
    }
    hits
}

fn band_energy_db(
    spectrum: &[realfft::num_complex::Complex<f32>],
    fft_size: usize,
    sample_rate: f64,
    window_power_sum: f64,
    f_low: f64,
    f_high: f64,
) -> f64 {
    let max_bin = spectrum.len().saturating_sub(1);
    if max_bin == 0 || window_power_sum <= 1e-12 {
        return FLOOR_DB;
    }
    let bin_hz = sample_rate / fft_size as f64;
    let start = (f_low / bin_hz).floor().max(1.0) as usize;
    let end = ((f_high / bin_hz).ceil() as usize).min(max_bin);
    if start > end {
        return FLOOR_DB;
    }
    let mut power = 0.0f64;
    for (k, &c) in spectrum.iter().enumerate().take(end + 1).skip(start) {
        let mag_sq = (c.re as f64) * (c.re as f64) + (c.im as f64) * (c.im as f64);
        // Double interior bins to account for negative frequencies in R2C FFT
        let weight = if k == 0 || k == max_bin { 1.0 } else { 2.0 };
        power += weight * mag_sq;
    }
    // Parseval normalization: sum(x[n]^2) / N = sum(|X[k]|^2) / N^2
    let mean_sq = power / (fft_size as f64 * window_power_sum);
    linear_to_db(mean_sq.sqrt())
}

fn analyze_bands(mono: &[f32], sample_rate: u32) -> (Option<f64>, Vec<f64>, Vec<f64>) {
    if mono.is_empty() || sample_rate == 0 {
        return (None, Vec::new(), Vec::new());
    }
    let sr = sample_rate as f64;
    let fft_size = 2048usize;
    let hop = ((sr * 0.03).round() as usize).max(256);
    let hann = hann_window(fft_size);
    let hann_power: f64 = hann.iter().map(|&w| (w as f64) * (w as f64)).sum();
    let rect_power: f64 = fft_size as f64;

    let mut planner = RealFftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(fft_size);
    let mut input = fft.make_input_vec();
    let mut spectrum = fft.make_output_vec();

    let mut sub_lin_sum = 0.0f64;
    let mut sub_count = 0usize;
    let mut low_frames: Vec<(f64, f64)> = Vec::new();
    let mut high_frames: Vec<(f64, f64)> = Vec::new();

    let mut pos = 0usize;
    let mut frame_idx = 0usize;
    while pos < mono.len() {
        let t = pos as f64 / sr;
        let is_first = frame_idx == 0;
        let avail = (mono.len() - pos).min(fft_size);

        input.fill(0.0);
        if is_first {
            // Use rectangular window on frame 0 so an impulse right at t = 0.0 is never attenuated
            input[..avail].copy_from_slice(&mono[pos..pos + avail]);
        } else {
            for i in 0..avail {
                input[i] = mono[pos + i] * hann[i];
            }
        }

        if fft.process(&mut input, &mut spectrum).is_ok() {
            let w_pow = if is_first { rect_power } else { hann_power };
            let sub_db = band_energy_db(&spectrum, fft_size, sr, w_pow, 20.0, 120.0);
            let low_db = band_energy_db(&spectrum, fft_size, sr, w_pow, 20.0, 250.0);
            let high_db = band_energy_db(&spectrum, fft_size, sr, w_pow, 2000.0, 12000.0);

            sub_lin_sum += 10f64.powf(sub_db / 10.0);
            sub_count += 1;
            low_frames.push((t, low_db));
            high_frames.push((t, high_db));
        }

        pos += hop;
        frame_idx += 1;
    }

    let sub_bass_db = if sub_count > 0 {
        let mean_lin = sub_lin_sum / sub_count as f64;
        Some(if mean_lin > 1e-9 {
            round1(10.0 * mean_lin.log10())
        } else {
            FLOOR_DB
        })
    } else {
        None
    };

    let low_hits = detect_hits(&low_frames);
    let high_hits = detect_hits(&high_frames);
    (sub_bass_db, low_hits, high_hits)
}

fn build_shape(mono: &[f32], sample_rate: u32) -> String {
    if mono.is_empty() || sample_rate == 0 {
        return String::new();
    }
    let step_samples = ((sample_rate as f64 * SHAPE_STEP_SEC).round() as usize).max(1);
    let mut out = String::with_capacity(mono.len().div_ceil(step_samples));
    for chunk in mono.chunks(step_samples) {
        let db = rms_db(chunk);
        let digit = ((db + 46.0) / 4.0).round().clamp(0.0, 9.0) as u8;
        out.push((b'0' + digit) as char);
    }
    out
}

fn detect_silences(mono: &[f32], sample_rate: u32) -> Vec<[f64; 2]> {
    if mono.is_empty() || sample_rate == 0 {
        return Vec::new();
    }
    let sr = sample_rate as f64;
    let win = ((sr * 0.02).round() as usize).max(64);
    let mut silences = Vec::new();
    let mut run_start: Option<f64> = None;
    let duration = mono.len() as f64 / sr;

    let mut pos = 0usize;
    while pos < mono.len() {
        let end = (pos + win).min(mono.len());
        let db = rms_db(&mono[pos..end]);
        let t = pos as f64 / sr;
        if db < SILENCE_THRESHOLD_DB {
            if run_start.is_none() {
                run_start = Some(t);
            }
        } else if let Some(start) = run_start.take() {
            if t - start >= SILENCE_MIN_SEC {
                silences.push([round2(start), round2(t)]);
            }
        }
        pos = end;
    }

    if let Some(start) = run_start {
        if duration - start >= SILENCE_MIN_SEC {
            silences.push([round2(start), round2(duration)]);
        }
    }

    silences
}

/// Analyzes an in-memory PCM buffer for loudness, true peak, sub-bass, transients, silences, and abrupt endings.
pub fn analyze_pcm(pcm: &AudioPcm) -> Result<AudioAnalysis, String> {
    let start = Instant::now();
    if pcm.samples.is_empty() || pcm.sample_rate == 0 || pcm.channels == 0 {
        return Err("cannot analyze empty audio buffer".to_string());
    }

    let duration_sec = pcm.duration_sec();
    let (loudness_lufs, true_peak_db) = measure_loudness(pcm)?;
    let mono = pcm.to_mono();
    let (sub_bass_db, low_hits, high_hits) = analyze_bands(&mono, pcm.sample_rate);
    let shape = build_shape(&mono, pcm.sample_rate);
    let silences = detect_silences(&mono, pcm.sample_rate);

    let tail_samples = ((pcm.sample_rate as f64 * ABRUPT_END_WINDOW_SEC).round() as usize)
        .max(1)
        .min(mono.len());
    let tail_db = rms_db(&mono[mono.len() - tail_samples..]);
    let abrupt_end = tail_db > ABRUPT_END_THRESHOLD_DB;

    let mut warnings = Vec::new();
    match loudness_lufs {
        None => warnings.push("Nothing is heard: the sound is missing or silent".to_string()),
        Some(l) if l < -60.0 => {
            warnings.push("Nothing is heard: the sound is missing or silent".to_string())
        }
        Some(l) if l < -18.0 => warnings.push(format!(
            "Too quiet: raise it by {} dB (aim at -16 to -14 LUFS)",
            round1(-15.0 - l)
        )),
        Some(l) if l > -13.0 => {
            warnings.push(format!("Too loud: lower it by {} dB", round1(l + 15.0)))
        }
        _ => {}
    }
    if let Some(tp) = true_peak_db {
        if tp > -1.0 {
            warnings.push("The peak is over -1 dB: it may crackle".to_string());
        }
    }
    if abrupt_end {
        warnings.push("The sound stops at once at the end: add a fade of 0.3 s".to_string());
    }

    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    Ok(AudioAnalysis {
        duration_sec: round2(duration_sec),
        sample_rate: pcm.sample_rate,
        channels: pcm.channels,
        loudness_lufs,
        true_peak_db,
        sub_bass_db,
        low_hits,
        high_hits,
        shape,
        silences,
        abrupt_end,
        warnings,
        elapsed_ms: round2(elapsed_ms),
    })
}

/// Decodes and analyzes an audio file.
pub fn analyze_file(path: &Path) -> Result<AudioAnalysis, String> {
    let pcm = decode_file(path)?;
    analyze_pcm(&pcm)
}

/// Computes a per-frame log-spaced FFT spectrum report from an in-memory PCM buffer.
pub fn analyze_fft_pcm(pcm: &AudioPcm, fps: f64, bands: usize) -> Result<FftReport, String> {
    let start = Instant::now();
    if pcm.samples.is_empty() || pcm.sample_rate == 0 || pcm.channels == 0 {
        return Err("cannot run FFT on empty audio buffer".to_string());
    }
    let fps = fps.clamp(1.0, 240.0);
    let bands = bands.clamp(1, 512);
    let sr = pcm.sample_rate as f64;
    let nyquist = sr * 0.5;
    let f_min = 20.0f64.min(nyquist * 0.5);
    let f_max = 20_000.0f64.min(nyquist).max(f_min * 1.1);

    let mono = pcm.to_mono();
    let duration_sec = mono.len() as f64 / sr;
    let fft_size = 2048usize;
    let half_fft = fft_size / 2;
    let hop = (sr / fps).max(1.0);
    let num_frames = ((duration_sec * fps).ceil() as usize).max(1);

    let hann = hann_window(fft_size);
    let mut planner = RealFftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(fft_size);
    let mut input = fft.make_input_vec();
    let mut spectrum = fft.make_output_vec();
    let bin_hz = sr / fft_size as f64;

    // Precompute log-spaced bin edges for each band.
    let log_ratio = (f_max / f_min).ln();
    let mut band_ranges: Vec<(usize, usize)> = Vec::with_capacity(bands);
    for b in 0..bands {
        let f0 = f_min * (log_ratio * b as f64 / bands as f64).exp();
        let f1 = f_min * (log_ratio * (b + 1) as f64 / bands as f64).exp();
        let k0 = ((f0 / bin_hz).floor() as usize).clamp(1, half_fft);
        let k1 = ((f1 / bin_hz).ceil() as usize).clamp(k0, half_fft);
        band_ranges.push((k0, k1));
    }

    let bass_range = (
        ((20.0 / bin_hz).floor() as usize).clamp(1, half_fft),
        ((250.0 / bin_hz).ceil() as usize).clamp(1, half_fft),
    );
    let mid_range = (
        ((250.0 / bin_hz).floor() as usize).clamp(1, half_fft),
        ((2000.0 / bin_hz).ceil() as usize).clamp(1, half_fft),
    );
    let high_range = (
        ((2000.0 / bin_hz).floor() as usize).clamp(1, half_fft),
        ((20000.0 / bin_hz).ceil() as usize).clamp(1, half_fft),
    );

    let mut raw_frames: Vec<(f64, f32, f32, f32, f32, Vec<f32>)> = Vec::with_capacity(num_frames);
    let mut max_band = 1e-9f32;
    let mut max_rms = 1e-9f32;
    let mut max_summary = 1e-9f32;

    for fi in 0..num_frames {
        let t = fi as f64 / fps;
        let center = (fi as f64 * hop).round() as isize;
        let win_start = center - half_fft as isize;

        let mut rms_acc = 0.0f64;
        let mut rms_count = 0usize;
        for i in 0..fft_size {
            let idx = win_start + i as isize;
            let sample = if idx >= 0 && (idx as usize) < mono.len() {
                let s = mono[idx as usize];
                rms_acc += (s as f64) * (s as f64);
                rms_count += 1;
                s
            } else {
                0.0
            };
            input[i] = sample * hann[i];
        }

        let rms = if rms_count > 0 {
            (rms_acc / rms_count as f64).sqrt() as f32
        } else {
            0.0
        };
        if rms > max_rms {
            max_rms = rms;
        }

        fft.process(&mut input, &mut spectrum)
            .map_err(|e| format!("fft process error: {e:?}"))?;

        let mag = |k: usize| -> f32 {
            let c = spectrum[k];
            (c.re * c.re + c.im * c.im).sqrt()
        };

        let avg_mag = |range: (usize, usize)| -> f32 {
            let (k0, k1) = range;
            let mut sum = 0.0f32;
            let count = (k1 - k0 + 1) as f32;
            for k in k0..=k1 {
                sum += mag(k);
            }
            sum / count.max(1.0)
        };

        let mut band_vals = Vec::with_capacity(bands);
        for &range in &band_ranges {
            let mut peak = 0.0f32;
            for k in range.0..=range.1 {
                let m = mag(k);
                if m > peak {
                    peak = m;
                }
            }
            if peak > max_band {
                max_band = peak;
            }
            band_vals.push(peak);
        }

        let bass = avg_mag(bass_range);
        let mid = avg_mag(mid_range);
        let high = avg_mag(high_range);
        let frame_max = bass.max(mid).max(high);
        if frame_max > max_summary {
            max_summary = frame_max;
        }

        raw_frames.push((round2(t), rms, bass, mid, high, band_vals));
    }

    let frames = raw_frames
        .into_iter()
        .map(|(t, rms, bass, mid, high, mut band_vals)| {
            for v in &mut band_vals {
                *v = (*v / max_band).clamp(0.0, 1.0);
            }
            FftFrame {
                t,
                rms: (rms / max_rms).clamp(0.0, 1.0),
                bass: (bass / max_summary).clamp(0.0, 1.0),
                mid: (mid / max_summary).clamp(0.0, 1.0),
                high: (high / max_summary).clamp(0.0, 1.0),
                bands: band_vals,
            }
        })
        .collect();

    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    Ok(FftReport {
        duration_sec: round2(duration_sec),
        fps,
        bands,
        sample_rate: pcm.sample_rate,
        frames,
        elapsed_ms: round2(elapsed_ms),
    })
}

/// Decodes an audio file and computes its log-spaced FFT report.
pub fn analyze_fft_file(path: &Path, fps: f64, bands: usize) -> Result<FftReport, String> {
    let pcm = decode_file(path)?;
    analyze_fft_pcm(&pcm, fps, bands)
}
