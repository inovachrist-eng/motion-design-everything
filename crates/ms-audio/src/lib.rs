pub mod analyze;
pub mod decode;
pub mod master;
pub mod sfx_bank;
pub mod silence;

pub use analyze::{
    analyze_fft_file, analyze_fft_pcm, analyze_file, analyze_pcm, AudioAnalysis, FftFrame,
    FftReport,
};
pub use decode::{decode_file, AudioPcm};
pub use master::{master_file, master_pcm, write_wav, MasterOptions, MasterResult};
pub use sfx_bank::{
    auto_name_recipe, is_pitch_flexible, pick_variant, recipe_fingerprint, recipe_similarity,
    render_recipe, render_sfx, render_sfx_pitched, sanitize_recipe, sfx_info, variant_count,
    write_sfx_wav, NamedSound, RecipeLine, RenderedSfx, SfxInfo, SoundRecipe, BUILTIN_SFX,
    NAMED_SOUNDS, SR,
};
pub use silence::{
    analyze_silences_file, analyze_silences_pcm, compute_energy_db, compute_kept_intervals,
    detect_active_voice, equalize_voice_level, extract_speech_segments, is_in_intervals,
    kept_duration, merge_intervals, montage_to_take_time, silence_gaps, subtract_intervals,
    take_to_montage_time, SilenceOptions, SilenceReport, STEP_SEC,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn sine_wave(sample_rate: u32, duration_sec: f64, freq_hz: f32, amp: f32) -> AudioPcm {
        let frames = (sample_rate as f64 * duration_sec).round() as usize;
        let mut samples = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let t = i as f32 / sample_rate as f32;
            let s = (TAU * freq_hz * t).sin() * amp;
            samples.push(s);
            samples.push(s);
        }
        AudioPcm {
            samples,
            sample_rate,
            channels: 2,
        }
    }

    #[test]
    fn analyzes_60s_wav_detects_t0_and_more_than_16_hits() {
        let sr = 48_000u32;
        let duration = 60.0;
        let frames = (sr as f64 * duration).round() as usize;
        let mut samples = vec![0.0f32; frames * 2];

        // Place a sharp 80 Hz low-band kick every 2.0 seconds starting at t = 0.0 (30 hits total)
        let kick_len = (sr as f64 * 0.08).round() as usize;
        for hit in 0..30usize {
            let start_frame = hit * 2 * sr as usize;
            for k in 0..kick_len {
                let f = start_frame + k;
                if f >= frames {
                    break;
                }
                let t = k as f32 / sr as f32;
                let env = (-t * 35.0).exp();
                let s = (TAU * 80.0 * t).sin() * env * 0.9;
                samples[f * 2] = s;
                samples[f * 2 + 1] = s;
            }
        }

        let pcm = AudioPcm {
            samples,
            sample_rate: sr,
            channels: 2,
        };
        let analysis = analyze_pcm(&pcm).expect("analyze_pcm should succeed");

        assert!((analysis.duration_sec - 60.0).abs() < 0.1);
        assert!(
            analysis.low_hits.first().copied().unwrap_or(99.0) <= 0.05,
            "expected hit near t=0.0, got {:?}",
            analysis.low_hits.first()
        );
        assert!(
            analysis.low_hits.len() > 16,
            "expected > 16 low_hits, got {}",
            analysis.low_hits.len()
        );
        assert!(
            !analysis.shape.is_empty(),
            "shape envelope string should not be empty"
        );
        assert!(analysis.elapsed_ms >= 0.0);
    }

    #[test]
    fn fft_64_bands_peaks_near_440hz() {
        let sr = 48_000u32;
        let pcm = sine_wave(sr, 1.0, 440.0, 0.7);
        let report = analyze_fft_pcm(&pcm, 30.0, 64).expect("analyze_fft_pcm should succeed");

        assert_eq!(report.bands, 64);
        assert_eq!(report.fps, 30.0);
        assert!(report.frames.len() >= 29 && report.frames.len() <= 31);

        // Compute expected log-spaced band index for 440 Hz between 20 Hz and 20,000 Hz
        let f_min = 20.0f64;
        let f_max = 20_000.0f64;
        let expected_band = ((440.0 / f_min).ln() / (f_max / f_min).ln() * 64.0).floor() as usize;

        let mid_frame = &report.frames[report.frames.len() / 2];
        let (peak_band, peak_val) = mid_frame
            .bands
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .expect("frame must have bands");

        assert!(
            (peak_band as isize - expected_band as isize).abs() <= 2,
            "expected peak near band {expected_band} (440 Hz), got band {peak_band} (val={peak_val})"
        );
        assert!(
            *peak_val > 0.8,
            "peak band should be normalized near 1.0, got {peak_val}"
        );
    }

    #[test]
    fn master_hot_clipped_audio_enforces_true_peak_and_fade_out() {
        let sr = 44_100u32;
        // Very hot signal exceeding 0 dBFS so true peak is dangerously clipped
        let pcm = sine_wave(sr, 2.0, 440.0, 1.8);
        let opts = MasterOptions {
            target_lufs: -16.0,
            true_peak_dbtp: -1.5,
            fade_out_sec: 0.4,
        };

        let (mastered, result) = master_pcm(&pcm, &opts).expect("master_pcm should succeed");
        assert_eq!(mastered.sample_rate, 48_000);
        assert_eq!(mastered.channels, 2);

        let before_tp = result
            .before_true_peak_db
            .expect("before true peak expected");
        let after_tp = result.after_true_peak_db.expect("after true peak expected");
        assert!(
            before_tp > 0.0,
            "input signal should be hot (>0 dBTP), got {before_tp}"
        );
        assert!(
            after_tp <= -1.5 + 0.01,
            "mastered true peak must not exceed -1.5 dBTP, got {after_tp}"
        );

        let post_analysis = analyze_pcm(&mastered).expect("analyze_pcm on mastered should succeed");
        assert!(
            !post_analysis.abrupt_end,
            "mastered audio with 0.4s fade-out should not have an abrupt end"
        );
    }
}
