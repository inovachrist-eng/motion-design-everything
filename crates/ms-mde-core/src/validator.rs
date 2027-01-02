//! Anti-hallucination MDE validator (Oxide-style strict schema, key uniqueness, WCAG, audio duration).
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MdeError {
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Key not found: {0}")]
    KeyNotFound(String),
    #[error("Invalid patch: {0}")]
    InvalidPatch(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MdeIssue {
    pub severity: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_key: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidationOptions {
    pub strict_keys: bool,
    pub audio_duration_sec: Option<f64>,
    pub xfade_overlap_sec: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    pub ok: bool,
    pub engine: String,
    pub scene_count: usize,
    pub key_count: usize,
    pub error_count: usize,
    pub warn_count: usize,
    pub total_duration_sec: f64,
    pub issues: Vec<MdeIssue>,
}

const KNOWN_LAYOUTS: &[&str] = &[
    "hero",
    "features",
    "stats",
    "code",
    "cta",
    "cinema-title",
    "browser-tour",
    "split-story",
    "code-evolution",
    "data-chart",
    "collage-nostalgia",
    "quote-cinema",
    "flow-diagram",
    "cycle-loop",
    "timeline-rail",
    "comparison-arena",
    "chapter-card",
    "punchline",
    "decomposition-tree",
    "before-after",
    "strikethrough-stamp",
    "editorial-data",
    "comparison-matrix",
    "isometric-voxel",
    "spatial-3d",
    "spatial-world",
    "migration-grid",
    "hybrid-tool-cards",
    "inline-char-diff",
    "latency-brace",
    "kinetic-text",
    "character-stage",
    "video-overlay-card",
    "donut-breakdown",
    "metaphor-diagram",
    "custom-tailwind",
];

const KNOWN_METAPHOR_KINDS: &[&str] = &[
    "closed-circuit",
    "balance-scale",
    "age-pyramid",
    "pressure-gauge",
    "horizon-timeline",
];

fn hex_to_rgb(hex: &str) -> Option<(f64, f64, f64)> {
    let raw = hex.trim().trim_start_matches('#');
    if raw.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&raw[0..2], 16).ok()? as f64;
    let g = u8::from_str_radix(&raw[2..4], 16).ok()? as f64;
    let b = u8::from_str_radix(&raw[4..6], 16).ok()? as f64;
    Some((r, g, b))
}

fn rel_luminance(hex: &str) -> Option<f64> {
    let (r, g, b) = hex_to_rgb(hex)?;
    let lin = |c: f64| {
        let s = c / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    Some(0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b))
}

pub fn contrast_ratio(fg: &str, bg: &str) -> Option<f64> {
    let l1 = rel_luminance(fg)?;
    let l2 = rel_luminance(bg)?;
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    Some(((hi + 0.05) / (lo + 0.05) * 100.0).round() / 100.0)
}

fn collect_keys(val: &Value, seen: &mut HashSet<String>, dups: &mut Vec<String>) {
    match val {
        Value::Object(map) => {
            if let Some(Value::String(k)) = map.get("key") {
                if !k.is_empty() && !seen.insert(k.clone()) {
                    dups.push(k.clone());
                }
            }
            for v in map.values() {
                collect_keys(v, seen, dups);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_keys(item, seen, dups);
            }
        }
        _ => {}
    }
}

fn extract_scenes_recursive(spec: &Value) -> Vec<Value> {
    if let Some(chapters) = spec.get("chapters").and_then(Value::as_array) {
        let mut out = Vec::new();
        for ch in chapters {
            if let Some(seqs) = ch.get("sequences").and_then(Value::as_array) {
                for seq in seqs {
                    if let Some(sc) = seq.get("scenes").and_then(Value::as_array) {
                        out.extend(sc.iter().cloned());
                    }
                }
            } else if let Some(sc) = ch.get("scenes").and_then(Value::as_array) {
                out.extend(sc.iter().cloned());
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    spec.get("scenes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

pub fn validate_project(spec: &Value, opts: &ValidationOptions) -> ValidationReport {
    let mut issues = Vec::new();
    let mut all_keys = HashSet::new();
    let mut dup_keys = Vec::new();
    collect_keys(spec, &mut all_keys, &mut dup_keys);

    for dk in dup_keys {
        issues.push(MdeIssue {
            severity: "error".into(),
            code: "DUPLICATE_KEY".into(),
            scene_key: None,
            message: format!("Duplicate stable key \"{dk}\" detected."),
        });
    }

    if let Some(palette) = spec.get("direction").and_then(|d| d.get("palette")) {
        if let (Some(Value::String(ink)), Some(Value::String(canvas))) =
            (palette.get("ink"), palette.get("canvas"))
        {
            if let Some(ratio) = contrast_ratio(ink, canvas) {
                if ratio < 4.5 {
                    issues.push(MdeIssue {
                        severity: "error".into(),
                        code: "WCAG_CONTRAST_FAIL".into(),
                        scene_key: None,
                        message: format!(
                            "WCAG contrast failure ({ratio}:1 < 4.5:1) between {ink} and {canvas}."
                        ),
                    });
                }
            }
        }
    }

    let scenes = extract_scenes_recursive(spec);
    let mut total_dur = 0.0_f64;

    for (idx, scene) in scenes.iter().enumerate() {
        let skey = scene
            .get("key")
            .or_else(|| scene.get("id"))
            .and_then(Value::as_str)
            .map(String::from);
        let _ = idx;

        if opts.strict_keys
            && scene
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or("")
                .is_empty()
        {
            issues.push(MdeIssue {
                severity: "error".into(),
                code: "MISSING_KEY".into(),
                scene_key: skey.clone(),
                message: format!("Scene {:?} is missing required stable \"key\".", skey),
            });
        }

        let dur = scene
            .get("durationSec")
            .or_else(|| scene.get("minDuration"))
            .and_then(Value::as_f64)
            .unwrap_or(4.0);
        total_dur += dur;

        if let Some(layout) = scene.get("layout").and_then(Value::as_str) {
            if !KNOWN_LAYOUTS.contains(&layout) {
                issues.push(MdeIssue {
                    severity: "error".into(),
                    code: "UNKNOWN_LAYOUT".into(),
                    scene_key: skey.clone(),
                    message: format!("Layout \"{layout}\" does not exist in LayoutRegistry."),
                });
            }
            if layout == "metaphor-diagram" {
                let kind = scene
                    .get("data")
                    .or_else(|| scene.get("content"))
                    .or_else(|| scene.get("archetypeData"))
                    .and_then(|c| c.get("kind"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if !KNOWN_METAPHOR_KINDS.contains(&kind) {
                    issues.push(MdeIssue {
                        severity: "error".into(),
                        code: "UNKNOWN_METAPHOR_KIND".into(),
                        scene_key: skey.clone(),
                        message: format!("Unknown metaphor-diagram kind \"{kind}\"."),
                    });
                }
            }
            if layout == "flow-diagram"
                && scene
                    .get("flowDiagram")
                    .and_then(|f| f.get("target"))
                    .and_then(|t| t.get("subtitle"))
                    .is_some()
            {
                issues.push(MdeIssue {
                    severity: "error".into(),
                    code: "HALLUCINATED_FIELD".into(),
                    scene_key: skey.clone(),
                    message:
                        "flowDiagram.target.subtitle is not implemented; use sublabel or codeLines."
                            .into(),
                });
            }
        }

        // Validate cue targetKey references within scene subtree
        let mut scene_keys = HashSet::new();
        let mut ignored_dups = Vec::new();
        collect_keys(scene, &mut scene_keys, &mut ignored_dups);
        if let Some(cues) = scene.get("cues").and_then(Value::as_array) {
            for cue in cues {
                if let Some(tk) = cue.get("targetKey").and_then(Value::as_str) {
                    if !scene_keys.contains(tk) {
                        issues.push(MdeIssue {
                            severity: "error".into(),
                            code: "INVALID_CUE_TARGET_KEY".into(),
                            scene_key: skey.clone(),
                            message: format!(
                                "Cue targetKey \"{tk}\" does not match any element key in scene."
                            ),
                        });
                    }
                }
            }
        }

        // SIGN_CONTRADICTION: positive chart value with negative note ("-28 %")
        let pts = scene
            .get("chart")
            .and_then(|c| c.get("points"))
            .or_else(|| scene.get("data").and_then(|c| c.get("points")))
            .or_else(|| scene.get("content").and_then(|c| c.get("points")))
            .and_then(Value::as_array);
        if let Some(points) = pts {
            for pt in points {
                let val = pt.get("value").and_then(Value::as_f64).unwrap_or(0.0);
                let note = pt.get("note").and_then(Value::as_str).unwrap_or("").trim();
                if val > 0.0 && note.starts_with('-') {
                    issues.push(MdeIssue {
                        severity: "error".into(),
                        code: "SIGN_CONTRADICTION".into(),
                        scene_key: skey.clone(),
                        message: format!(
                            "Positive chart value {val} contradicts negative note \"{note}\"."
                        ),
                    });
                }
            }
        }
    }

    if spec
        .get("direction")
        .and_then(|d| d.get("strictSync"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        let mut moods = HashSet::new();
        let mut tr_counts = std::collections::HashMap::<String, usize>::new();
        for sc in &scenes {
            moods.insert(
                sc.get("mood")
                    .and_then(Value::as_str)
                    .unwrap_or("default")
                    .to_string(),
            );
            let tr = sc
                .get("transition")
                .and_then(|t| t.get("type"))
                .and_then(Value::as_str)
                .unwrap_or("default")
                .to_string();
            *tr_counts.entry(tr).or_insert(0) += 1;
        }
        if scenes.len() >= 10 && moods.len() < 2 {
            issues.push(MdeIssue {
                severity: "error".into(),
                code: "MOOD_MONOTONY".into(),
                scene_key: None,
                message: "All scenes share a single mood in strictSync mode.".into(),
            });
        }
        if scenes.len() >= 10 {
            if let Some((tr, cnt)) = tr_counts.iter().max_by_key(|(_, c)| *c) {
                if (*cnt as f64 / scenes.len() as f64) > 0.75 {
                    issues.push(MdeIssue {
                        severity: "error".into(),
                        code: "TRANSITION_MONOTONY".into(),
                        scene_key: None,
                        message: format!("Transition \"{tr}\" exceeds 75% of scenes."),
                    });
                }
            }
        }
    }

    if let Some(audio_dur) = opts.audio_duration_sec {
        let overlap = opts.xfade_overlap_sec.unwrap_or(0.0);
        let net_dur = total_dur - overlap;
        if (net_dur - audio_dur).abs() > 3.5 {
            issues.push(MdeIssue {
                severity: "error".into(),
                code: "AUDIO_DURATION_MISMATCH".into(),
                scene_key: None,
                message: format!(
                    "Net scene duration ({net_dur:.2}s) diverges from master audio ({audio_dur:.2}s) by > 3.5s."
                ),
            });
        }
    }

    let error_count = issues.iter().filter(|i| i.severity == "error").count();
    let warn_count = issues.iter().filter(|i| i.severity == "warn").count();

    ValidationReport {
        ok: error_count == 0,
        engine: "ms-mde-core/rust".into(),
        scene_count: scenes.len(),
        key_count: all_keys.len(),
        error_count,
        warn_count,
        total_duration_sec: (total_dur * 100.0).round() / 100.0,
        issues,
    }
}
