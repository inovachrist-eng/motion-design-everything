use std::path::Path;
use std::time::Instant;

use hound::{SampleFormat, WavSpec, WavWriter};
use rubato::{FftFixedIn, Resampler};
use serde::{Deserialize, Serialize};

use crate::analyze::measure_loudness;
use crate::decode::{decode_file, AudioPcm};

const TARGET_SAMPLE_RATE: usize = 48_000;
const OVERSAMPLE_FACTOR: usize = 4;
const OVERSAMPLED_RATE: usize = TARGET_SAMPLE_RATE * OVERSAMPLE_FACTOR;
const RESAMPLE_CHUNK: usize = 1024;
const MAX_I24: f32 = 8_388_607.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterOptions {
    pub target_lufs: f64,
    pub true_peak_dbtp: f64,
    pub fade_out_sec: f64,
}

impl Default for MasterOptions {
    fn default() -> Self {
        Self {
            target_lufs: -16.0,
            true_peak_dbtp: -1.5,
            fade_out_sec: 0.4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterResult {
    pub before_lufs: Option<f64>,
    pub after_lufs: Option<f64>,
    pub before_true_peak_db: Option<f64>,
    pub after_true_peak_db: Option<f64>,
    pub applied_gain_db: f64,
    pub duration_sec: f64,
    pub elapsed_ms: f64,
}

#[inline]
fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn deinterleave_stereo(interleaved: &[f32]) -> [Vec<f32>; 2] {
    let frames = interleaved.len() / 2;
    let mut left = Vec::with_capacity(frames);
    let mut right = Vec::with_capacity(frames);
    for f in 0..frames {
        left.push(interleaved[f * 2]);
        right.push(interleaved[f * 2 + 1]);
    }
    [left, right]
}

fn interleave_stereo(left: &[f32], right: &[f32]) -> Vec<f32> {
    let frames = left.len().min(right.len());
    let mut out = Vec::with_capacity(frames * 2);
    for f in 0..frames {
        out.push(left[f]);
        out.push(right[f]);
    }
    out
}

/// Resamples a planar stereo signal from `in_rate` to `out_rate` using `rubato::FftFixedIn`.
fn resample_stereo(
    in_left: &[f32],
    in_right: &[f32],
    in_rate: usize,
    out_rate: usize,
) -> Result<[Vec<f32>; 2], String> {
    let in_frames = in_left.len().min(in_right.len());
    if in_frames == 0 {
        return Ok([Vec::new(), Vec::new()]);
    }
    if in_rate == out_rate {
        return Ok([
            in_left[..in_frames].to_vec(),
            in_right[..in_frames].to_vec(),
        ]);
    }

    let chunk_size = RESAMPLE_CHUNK;
    let mut resampler = FftFixedIn::<f32>::new(in_rate, out_rate, chunk_size, 2, 2)
        .map_err(|e| format!("resampler init error ({in_rate}->{out_rate}): {e}"))?;

    let delay = resampler.output_delay();
    let expected_out = ((in_frames as f64 * out_rate as f64) / in_rate as f64).round() as usize;

    let mut out_left = Vec::with_capacity(expected_out + delay + chunk_size * 2);
    let mut out_right = Vec::with_capacity(expected_out + delay + chunk_size * 2);

    let mut in_buf = vec![vec![0.0f32; chunk_size]; 2];
    let mut pos = 0usize;

    while pos < in_frames {
        let take = (in_frames - pos).min(chunk_size);
        in_buf[0][..take].copy_from_slice(&in_left[pos..pos + take]);
        in_buf[1][..take].copy_from_slice(&in_right[pos..pos + take]);
        if take < chunk_size {
            in_buf[0][take..].fill(0.0);
            in_buf[1][take..].fill(0.0);
        }
        let processed = resampler
            .process(&in_buf, None)
            .map_err(|e| format!("resampler process error ({in_rate}->{out_rate}): {e}"))?;
        out_left.extend_from_slice(&processed[0]);
        out_right.extend_from_slice(&processed[1]);
        pos += chunk_size;
    }

    // Flush resampler delay tail
    in_buf[0].fill(0.0);
    in_buf[1].fill(0.0);
    while out_left.len() < delay + expected_out {
        let processed = resampler
            .process(&in_buf, None)
            .map_err(|e| format!("resampler flush error ({in_rate}->{out_rate}): {e}"))?;
        out_left.extend_from_slice(&processed[0]);
        out_right.extend_from_slice(&processed[1]);
    }

    let start = delay.min(out_left.len());
    let end = (start + expected_out).min(out_left.len());
    Ok([
        out_left[start..end].to_vec(),
        out_right[start..end].to_vec(),
    ])
}

/// Applies a smooth exponential fade-out over the last `fade_out_sec` seconds of a stereo buffer.
fn apply_fade_out(left: &mut [f32], right: &mut [f32], sample_rate: usize, fade_out_sec: f64) {
    if fade_out_sec <= 0.0 || left.is_empty() {
        return;
    }
    let frames = left.len().min(right.len());
    let fade_frames = ((sample_rate as f64 * fade_out_sec).round() as usize).min(frames);
    if fade_frames == 0 {
        return;
    }
    let start = frames - fade_frames;
    let denom = (fade_frames.saturating_sub(1)).max(1) as f64;
    for i in 0..fade_frames {
        let p = i as f64 / denom;
        let gain = (1.0 - p).powf(2.5) as f32;
        left[start + i] *= gain;
        right[start + i] *= gain;
    }
}

/// Linked stereo brickwall limiter with lookahead peak envelope follower.
fn brickwall_limit_stereo(left: &mut [f32], right: &mut [f32], ceiling: f32, sample_rate: usize) {
    let frames = left.len().min(right.len());
    if frames == 0 || ceiling <= 0.0 {
        return;
    }
    let lookahead = ((sample_rate as f64 * 0.002).round() as usize).max(16);
    let release_coeff = (-1.0 / (sample_rate as f64 * 0.04)).exp() as f32;

    // Precompute sliding peak gain reduction target over lookahead window
    let mut env_gain = 1.0f32;
    let mut gain_curve = vec![1.0f32; frames];

    for (i, slot) in gain_curve.iter_mut().enumerate().take(frames) {
        let end = (i + lookahead).min(frames);
        let mut peak = 0.0f32;
        for j in i..end {
            let p = left[j].abs().max(right[j].abs());
            if p > peak {
                peak = p;
            }
        }
        let target_gain = if peak > ceiling { ceiling / peak } else { 1.0 };
        if target_gain < env_gain {
            // Instant attack for brickwall protection
            env_gain = target_gain;
        } else {
            // Smooth release
            env_gain = target_gain + release_coeff * (env_gain - target_gain);
        }
        *slot = env_gain;
    }

    for i in 0..frames {
        let g = gain_curve[i];
        left[i] = (left[i] * g).clamp(-ceiling, ceiling);
        right[i] = (right[i] * g).clamp(-ceiling, ceiling);
    }
}

/// Masters an in-memory PCM buffer:
/// 1. Resamples to 48 kHz stereo via `rubato::FftFixedIn`.
/// 2. Measures BS.1770 loudness with `ebur128` and applies linear gain toward `target_lufs`.
/// 3. Applies smooth exponential end fade-out.
/// 4. Applies a 4× oversampled brickwall true-peak limiter (`48 kHz -> 192 kHz -> 48 kHz`).
/// 5. Safety-clamps and verifies final true peak `<= true_peak_dbtp`.
pub fn master_pcm(
    pcm: &AudioPcm,
    opts: &MasterOptions,
) -> Result<(AudioPcm, MasterResult), String> {
    let start = Instant::now();
    if pcm.samples.is_empty() || pcm.sample_rate == 0 || pcm.channels == 0 {
        return Err("cannot master empty audio buffer".to_string());
    }

    // Measure input loudness before processing
    let (before_lufs, before_true_peak_db) = measure_loudness(pcm)?;

    // Convert to stereo and resample to 48 kHz
    let stereo_in = pcm.to_stereo();
    let [raw_l, raw_r] = deinterleave_stereo(&stereo_in);
    let [mut left, mut right] =
        resample_stereo(&raw_l, &raw_r, pcm.sample_rate as usize, TARGET_SAMPLE_RATE)?;

    // Compute and apply linear loudness gain
    let applied_gain_db = match before_lufs {
        Some(lufs) if lufs.is_finite() && lufs > -60.0 => {
            (opts.target_lufs - lufs).clamp(-24.0, 24.0)
        }
        _ => 0.0,
    };
    let gain_lin = 10f64.powf(applied_gain_db / 20.0) as f32;
    for s in left.iter_mut() {
        *s *= gain_lin;
    }
    for s in right.iter_mut() {
        *s *= gain_lin;
    }

    // Apply smooth exponential end fade-out
    apply_fade_out(&mut left, &mut right, TARGET_SAMPLE_RATE, opts.fade_out_sec);

    // 4× oversampled brickwall true-peak limiter (48 kHz -> 192 kHz -> limit -> 48 kHz)
    let tp_ceiling = 10f64.powf(opts.true_peak_dbtp / 20.0) as f32;
    let [mut up_l, mut up_r] =
        resample_stereo(&left, &right, TARGET_SAMPLE_RATE, OVERSAMPLED_RATE)?;
    brickwall_limit_stereo(&mut up_l, &mut up_r, tp_ceiling, OVERSAMPLED_RATE);
    let [mut out_l, mut out_r] =
        resample_stereo(&up_l, &up_r, OVERSAMPLED_RATE, TARGET_SAMPLE_RATE)?;

    // Final hard safety clamp at (true_peak_dbtp - 0.1 dB)
    let safety_ceiling = 10f64.powf((opts.true_peak_dbtp - 0.1) / 20.0) as f32;
    for s in out_l.iter_mut() {
        *s = s.clamp(-safety_ceiling, safety_ceiling);
    }
    for s in out_r.iter_mut() {
        *s = s.clamp(-safety_ceiling, safety_ceiling);
    }

    let mut mastered = AudioPcm {
        samples: interleave_stereo(&out_l, &out_r),
        sample_rate: TARGET_SAMPLE_RATE as u32,
        channels: 2,
    };

    // Re-measure and apply tiny post-trim if inter-sample ringing pushed peak above target
    let (mut after_lufs, mut after_true_peak_db) = measure_loudness(&mastered)?;
    if let Some(tp) = after_true_peak_db {
        if tp > opts.true_peak_dbtp {
            let trim_db = (opts.true_peak_dbtp - 0.05) - tp;
            let trim_lin = 10f64.powf(trim_db / 20.0) as f32;
            for s in mastered.samples.iter_mut() {
                *s *= trim_lin;
            }
            let (l, p) = measure_loudness(&mastered)?;
            after_lufs = l;
            after_true_peak_db = p;
        }
    }

    let duration_sec = mastered.duration_sec();
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    let result = MasterResult {
        before_lufs,
        after_lufs,
        before_true_peak_db,
        after_true_peak_db,
        applied_gain_db: round2(applied_gain_db),
        duration_sec: round2(duration_sec),
        elapsed_ms: round2(elapsed_ms),
    };

    Ok((mastered, result))
}

/// Writes an interleaved `AudioPcm` buffer to a 24-bit integer PCM WAV file.
pub fn write_wav(path: &Path, pcm: &AudioPcm) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
        }
    }
    let spec = WavSpec {
        channels: pcm.channels as u16,
        sample_rate: pcm.sample_rate,
        bits_per_sample: 24,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(path, spec)
        .map_err(|e| format!("failed to create WAV {}: {e}", path.display()))?;
    for &s in &pcm.samples {
        let clamped = s.clamp(-1.0, 1.0);
        let sample = (clamped * MAX_I24).round() as i32;
        writer
            .write_sample(sample)
            .map_err(|e| format!("failed to write WAV sample: {e}"))?;
    }
    writer
        .finalize()
        .map_err(|e| format!("failed to finalize WAV {}: {e}", path.display()))?;
    Ok(())
}

/// Decodes `input`, masters it, writes a 48 kHz 24-bit WAV to `output`, and returns the mastering report.
pub fn master_file(
    input: &Path,
    output: &Path,
    opts: &MasterOptions,
) -> Result<MasterResult, String> {
    let pcm = decode_file(input)?;
    let (mastered, result) = master_pcm(&pcm, opts)?;
    write_wav(output, &mastered)?;
    Ok(result)
}
