//! Montage cut planning and timeline projection backed by `ms-audio::silence`.

use std::fs;
use std::path::{Path, PathBuf};

use ms_audio::silence::{
    analyze_silences_file, compute_kept_intervals, is_in_intervals, kept_duration,
    montage_to_take_time, silence_gaps, take_to_montage_time, SilenceOptions, STEP_SEC,
};
use serde::{Deserialize, Serialize};

/// File written into a film project directory when montage cuts are saved.
pub const MONTAGE_CUTS_FILE: &str = "montage_cuts.json";

/// A single cut range in seconds of the original take.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MontageCut {
    pub start_sec: f64,
    pub end_sec: f64,
    #[serde(default)]
    pub reason: String,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

/// Options for automatic silence detection and montage planning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AutoSilenceOptions {
    pub finesse_db: f32,
    pub margin_sec: f64,
    pub join_sec: f64,
    pub min_speech_sec: f64,
    pub keep_silences: bool,
    pub snap_window_sec: f64,
}

impl Default for AutoSilenceOptions {
    fn default() -> Self {
        Self {
            finesse_db: 0.0,
            margin_sec: 0.08,
            join_sec: 0.22,
            min_speech_sec: 0.06,
            keep_silences: false,
            snap_window_sec: 0.45,
        }
    }
}

/// Editable montage cut plan (take coordinates) before compaction.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MontagePlan {
    pub duration_sec: f64,
    #[serde(default)]
    pub cuts: Vec<MontageCut>,
    #[serde(default)]
    pub restored: Vec<[f64; 2]>,
    #[serde(default)]
    pub speech: Vec<[f64; 2]>,
    #[serde(default = "default_true")]
    pub silences_enabled: bool,
    #[serde(default = "default_margin")]
    pub margin_sec: f64,
    #[serde(default = "default_join")]
    pub join_sec: f64,
}

fn default_margin() -> f64 {
    0.08
}

fn default_join() -> f64 {
    0.09
}

impl Default for MontagePlan {
    fn default() -> Self {
        Self {
            duration_sec: 0.0,
            cuts: Vec::new(),
            restored: Vec::new(),
            speech: Vec::new(),
            silences_enabled: true,
            margin_sec: default_margin(),
            join_sec: default_join(),
        }
    }
}

/// Compacted montage timeline ready for previewing, saving, or rendering.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MontageTimeline {
    pub source_duration_sec: f64,
    pub montage_duration_sec: f64,
    pub kept: Vec<[f64; 2]>,
    pub gaps: Vec<[f64; 2]>,
    pub cuts: Vec<MontageCut>,
}

impl MontageTimeline {
    /// Convert a take timestamp to its position on the compacted montage timeline.
    pub fn take_to_montage(&self, t: f64) -> f64 {
        take_to_montage_time(t, &self.kept)
    }

    /// Convert a montage timestamp back to its position in the original take.
    pub fn montage_to_take(&self, m: f64) -> f64 {
        montage_to_take_time(m, &self.kept)
    }

    /// Whether a take timestamp remains in the final montage.
    pub fn is_kept(&self, t: f64) -> bool {
        is_in_intervals(t, &self.kept)
    }
}

/// Snap a proposed cut timestamp to the nearest inactive (silent) frame within `max_dist_sec`.
pub fn snap_to_silence(t: f64, active: &[u8], max_dist_sec: f64) -> f64 {
    if active.is_empty() {
        return (t * 100.0).round() / 100.0;
    }
    let idx = ((t / STEP_SEC).round() as isize).clamp(0, active.len() as isize - 1) as usize;
    if active[idx] == 0 {
        return (t * 100.0).round() / 100.0;
    }
    let max_steps = (max_dist_sec.max(0.0) / STEP_SEC).ceil() as isize;
    for k in 1..max_steps {
        for cand in [idx as isize - k, idx as isize + k] {
            if cand >= 0 && (cand as usize) < active.len() && active[cand as usize] == 0 {
                return ((cand as f64 * STEP_SEC) * 100.0).round() / 100.0;
            }
        }
    }
    (t * 100.0).round() / 100.0
}

/// Build a compacted `MontageTimeline` from a `MontagePlan`.
pub fn build_montage_timeline(plan: &MontagePlan) -> MontageTimeline {
    let removed: Vec<[f64; 2]> = plan
        .cuts
        .iter()
        .filter(|c| c.active && c.end_sec > c.start_sec)
        .map(|c| [c.start_sec, c.end_sec])
        .collect();
    let kept = compute_kept_intervals(
        &plan.speech,
        plan.duration_sec,
        plan.margin_sec,
        plan.join_sec,
        &removed,
        &plan.restored,
        plan.silences_enabled,
    );
    let gaps = silence_gaps(&kept, plan.duration_sec);
    let montage_duration_sec = (kept_duration(&kept) * 1000.0).round() / 1000.0;
    MontageTimeline {
        source_duration_sec: (plan.duration_sec * 1000.0).round() / 1000.0,
        montage_duration_sec,
        kept,
        gaps,
        cuts: plan.cuts.clone(),
    }
}

/// Analyze an audio file with `ms-audio::silence` and plan automatic silence cuts.
pub fn detect_and_plan_silence_cuts(
    audio_path: &Path,
    opts: &AutoSilenceOptions,
) -> Result<MontageTimeline, String> {
    let silence_opts = SilenceOptions {
        finesse_db: opts.finesse_db,
        margin_sec: opts.margin_sec,
        join_sec: opts.join_sec,
        min_speech_sec: opts.min_speech_sec,
        silences_enabled: !opts.keep_silences,
        ..SilenceOptions::default()
    };
    let report = analyze_silences_file(audio_path, &silence_opts)?;
    let cuts: Vec<MontageCut> = report
        .gaps
        .iter()
        .map(|&[start_sec, end_sec]| MontageCut {
            start_sec,
            end_sec,
            reason: "silence".to_string(),
            active: !opts.keep_silences,
        })
        .collect();
    let plan = MontagePlan {
        duration_sec: report.duration_sec,
        cuts,
        restored: Vec::new(),
        speech: report.speech,
        silences_enabled: !opts.keep_silences,
        margin_sec: opts.margin_sec,
        join_sec: silence_opts.keep_join_sec,
    };
    Ok(build_montage_timeline(&plan))
}

/// Persist a `MontageTimeline` into `project_dir/montage_cuts.json`.
pub fn save_montage_cuts(
    project_dir: &Path,
    timeline: &MontageTimeline,
) -> Result<PathBuf, String> {
    fs::create_dir_all(project_dir).map_err(|e| {
        format!(
            "failed to create project directory {}: {e}",
            project_dir.display()
        )
    })?;
    let path = project_dir.join(MONTAGE_CUTS_FILE);
    let json = serde_json::to_string_pretty(timeline)
        .map_err(|e| format!("failed to serialize montage timeline: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    Ok(path)
}

/// Load a previously saved `MontageTimeline` from `project_dir/montage_cuts.json`.
pub fn load_montage_cuts(project_dir: &Path) -> Result<Option<MontageTimeline>, String> {
    let path = project_dir.join(MONTAGE_CUTS_FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let raw =
        fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let timeline: MontageTimeline = serde_json::from_str(&raw)
        .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
    Ok(Some(timeline))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_audio::master::write_wav;
    use ms_audio::AudioPcm;
    use std::f32::consts::TAU;

    #[test]
    fn snap_to_silence_finds_nearest_inactive_frame() {
        let mut active = vec![1u8; 100];
        active[45] = 0;
        let snapped = snap_to_silence(0.50, &active, 0.2);
        assert!((snapped - 0.45).abs() < 0.001);
        // If already silent, returns unchanged
        let same = snap_to_silence(0.45, &active, 0.2);
        assert!((same - 0.45).abs() < 0.001);
    }

    #[test]
    fn build_montage_timeline_applies_active_cuts_and_projects_times() {
        let plan = MontagePlan {
            duration_sec: 10.0,
            speech: vec![[0.5, 4.5], [5.5, 9.0]],
            cuts: vec![
                MontageCut {
                    start_sec: 2.0,
                    end_sec: 3.0,
                    reason: "hesitation".to_string(),
                    active: true,
                },
                MontageCut {
                    start_sec: 6.0,
                    end_sec: 7.0,
                    reason: "ignored".to_string(),
                    active: false,
                },
            ],
            restored: Vec::new(),
            silences_enabled: true,
            margin_sec: 0.08,
            join_sec: 0.09,
        };
        let tl = build_montage_timeline(&plan);
        assert!(tl.montage_duration_sec < tl.source_duration_sec);
        assert!(!tl.is_kept(2.5));
        assert!(tl.is_kept(6.5));

        let m = tl.take_to_montage(6.5);
        let back = tl.montage_to_take(m);
        assert!((back - 6.5).abs() < 1e-6);
    }

    #[test]
    fn detect_save_and_load_silence_cuts_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ms-montage-test-{}", ms_core::new_id()));
        fs::create_dir_all(&dir).unwrap();
        let wav = dir.join("voice.wav");

        let sr = 16_000u32;
        let mut samples = vec![0.0005f32; sr as usize * 3];
        for (i, s) in samples[(sr as usize / 2)..(sr as usize * 3 / 2)]
            .iter_mut()
            .enumerate()
        {
            *s = (TAU * 210.0 * i as f32 / sr as f32).sin() * 0.4;
        }
        let pcm = AudioPcm {
            samples,
            sample_rate: sr,
            channels: 1,
        };
        write_wav(&wav, &pcm).expect("write_wav");

        let timeline = detect_and_plan_silence_cuts(&wav, &AutoSilenceOptions::default())
            .expect("detect_and_plan_silence_cuts");
        assert!(!timeline.kept.is_empty());
        assert!(!timeline.gaps.is_empty());
        assert_eq!(timeline.cuts.len(), timeline.gaps.len());

        let saved = save_montage_cuts(&dir, &timeline).expect("save_montage_cuts");
        assert!(saved.is_file());
        let loaded = load_montage_cuts(&dir)
            .expect("load_montage_cuts")
            .expect("timeline must exist");
        assert_eq!(loaded, timeline);

        let _ = fs::remove_dir_all(&dir);
    }
}
