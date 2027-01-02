//! AI edit-plan verification, local machine self-check, video skill discovery,
//! and optional offline-by-default auth/share interfaces.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Default maximum fraction of the source duration that an AI edit plan may cut.
pub const DEFAULT_MAX_CUT_RATIO: f64 = 0.70;
/// Default tolerance (seconds) for snapping cut edges onto detected silences.
pub const DEFAULT_SILENCE_SNAP_TOLERANCE: f64 = 0.15;
/// Maximum `SKILL.md` size inspected during local discovery (matches aqui-studio).
const MAX_SKILL_FILE_BYTES: u64 = 400_000;
/// Maximum number of skills returned by [`discover_video_skills`].
const MAX_DISCOVERED_SKILLS: usize = 60;
/// Maximum number of entries scanned per skills directory.
const MAX_SKILLS_PER_DIR: usize = 200;

/// Extracts the first balanced JSON object (`{...}`) or array (`[...]`) from `raw`,
/// even when surrounded by prose or markdown code fences.
pub fn extract_balanced_json(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut start = None;
    let mut open = b'{';
    let mut close = b'}';
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (i, &b) in bytes.iter().enumerate() {
        if let Some(s) = start {
            if in_string {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    in_string = false;
                }
                continue;
            }
            match b {
                b'"' => in_string = true,
                x if x == open => depth += 1,
                x if x == close => {
                    depth -= 1;
                    if depth == 0 {
                        let candidate = &raw[s..=i];
                        if serde_json::from_str::<Value>(candidate).is_ok() {
                            return Some(candidate.to_owned());
                        }
                        // False start (e.g. prose `{not json}`): reset and keep scanning.
                        start = None;
                    }
                }
                _ => {}
            }
        } else if b == b'{' || b == b'[' {
            start = Some(i);
            open = b;
            close = if b == b'{' { b'}' } else { b']' };
            depth = 1;
            in_string = false;
            escaped = false;
        }
    }
    None
}

/// Masks strings resembling API keys, tokens, emails, or long hex/base64 blobs.
pub fn redact_secrets_and_emails(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if is_token_char(chars[i]) {
            let start = i;
            while i < chars.len() && is_token_char(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if looks_like_secret_or_email(&word) {
                out.push_str("•••");
            } else {
                out.push_str(&word);
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+' | '@' | '/' | '=')
}

fn looks_like_secret_or_email(word: &str) -> bool {
    let trimmed = word.trim_matches(|c: char| matches!(c, '.' | '/' | '='));
    // Known key/token prefixes (matches aqui-studio `trouver.js`).
    const PREFIXES: &[&str] = &[
        "sk-", "sk_", "pk-", "pk_", "rk-", "rk_", "ghp_", "gho_", "xoxb-", "xoxp-", "xoxa-",
        "xoxr-", "xoxs-", "AIza", "AKIA", "ya29.", "ya29-", "ya29_",
    ];
    if PREFIXES
        .iter()
        .any(|p| trimmed.starts_with(p) && trimmed.len() >= p.len() + 12)
    {
        return true;
    }
    // Simple email detection.
    if let Some((local, domain)) = trimmed.split_once('@') {
        if !local.is_empty()
            && !domain.is_empty()
            && !domain.contains('@')
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
        {
            return true;
        }
    }
    // Long hex digest (>= 32 hex chars).
    if trimmed.len() >= 32 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return true;
    }
    // Long base64-like token (>= 40 chars containing both digit and uppercase).
    if trimmed.len() >= 40
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'-' | b'_'))
        && trimmed.bytes().any(|b| b.is_ascii_digit())
        && trimmed.bytes().any(|b| b.is_ascii_uppercase())
    {
        return true;
    }
    false
}

/// A proposed cut interval in seconds to remove from the source media.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CutSegment {
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// A proposed visual shot/plan placed on the timeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanShot {
    pub id: String,
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
}

/// A proposed animation overlay placed on the timeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanAnimation {
    pub id: String,
    pub kind: String,
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// A proposed sound effect cue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoundEffectCue {
    pub at: f64,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
}

/// Structured edit plan produced by an AI before it is applied to a film.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AiEditPlan {
    #[serde(default)]
    pub cuts: Vec<CutSegment>,
    #[serde(default)]
    pub shots: Vec<PlanShot>,
    #[serde(default)]
    pub animations: Vec<PlanAnimation>,
    #[serde(default)]
    pub sound_effects: Vec<SoundEffectCue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Constraints and context used to validate and sanitize an [`AiEditPlan`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VerifyContext {
    pub total_duration: f64,
    #[serde(default = "default_max_cut_ratio")]
    pub max_cut_ratio: f64,
    #[serde(default)]
    pub silences: Vec<(f64, f64)>,
    #[serde(default = "default_silence_snap_tolerance")]
    pub silence_snap_tolerance: f64,
    #[serde(default)]
    pub known_icons: Vec<String>,
    #[serde(default)]
    pub known_effects: Vec<String>,
    #[serde(default)]
    pub known_animations: Vec<String>,
}

fn default_max_cut_ratio() -> f64 {
    DEFAULT_MAX_CUT_RATIO
}

fn default_silence_snap_tolerance() -> f64 {
    DEFAULT_SILENCE_SNAP_TOLERANCE
}

impl Default for VerifyContext {
    fn default() -> Self {
        Self {
            total_duration: 0.0,
            max_cut_ratio: DEFAULT_MAX_CUT_RATIO,
            silences: Vec::new(),
            silence_snap_tolerance: DEFAULT_SILENCE_SNAP_TOLERANCE,
            known_icons: Vec::new(),
            known_effects: Vec::new(),
            known_animations: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IssueSeverity {
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyIssue {
    pub severity: IssueSeverity,
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl VerifyIssue {
    fn warn(code: impl Into<String>, message: impl Into<String>, path: Option<String>) -> Self {
        Self {
            severity: IssueSeverity::Warning,
            code: code.into(),
            message: message.into(),
            path,
        }
    }
    fn err(code: impl Into<String>, message: impl Into<String>, path: Option<String>) -> Self {
        Self {
            severity: IssueSeverity::Error,
            code: code.into(),
            message: message.into(),
            path,
        }
    }
}

/// Output of [`verify_ai_edit_plan`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VerifiedEditPlan {
    pub ok: bool,
    pub plan: AiEditPlan,
    pub warnings: Vec<VerifyIssue>,
    pub errors: Vec<VerifyIssue>,
    pub cut_ratio: f64,
    pub removed_duration: f64,
    pub kept_duration: f64,
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn clamp_time(t: f64, total: f64) -> f64 {
    let v = if t.is_finite() { t } else { 0.0 };
    if total > 0.0 {
        v.clamp(0.0, total)
    } else {
        v.max(0.0)
    }
}

fn snap_to_silence(t: f64, silences: &[(f64, f64)], tol: f64, is_start: bool) -> (f64, bool) {
    if tol <= 0.0 || silences.is_empty() {
        return (t, false);
    }
    let mut best = t;
    let mut best_dist = tol;
    let mut snapped = false;
    for &(s, e) in silences {
        let edge = if is_start { s } else { e };
        let dist = (edge - t).abs();
        if dist > 0.001 && dist <= best_dist {
            best = edge;
            best_dist = dist;
            snapped = true;
        }
    }
    (best, snapped)
}

/// Validates and sanitizes an [`AiEditPlan`] against [`VerifyContext`].
pub fn verify_ai_edit_plan(plan: &AiEditPlan, ctx: &VerifyContext) -> VerifiedEditPlan {
    let mut warnings = Vec::new();
    let mut errors = Vec::new();
    let total = if ctx.total_duration.is_finite() && ctx.total_duration > 0.0 {
        ctx.total_duration
    } else {
        0.0
    };
    let max_ratio = if ctx.max_cut_ratio.is_finite() && ctx.max_cut_ratio > 0.0 {
        ctx.max_cut_ratio.min(1.0)
    } else {
        DEFAULT_MAX_CUT_RATIO
    };

    // 1. Validate, snap to silences, sort and merge cuts.
    let mut raw_cuts = Vec::new();
    for (idx, cut) in plan.cuts.iter().enumerate() {
        let mut s = clamp_time(cut.start, total);
        let mut e = clamp_time(cut.end, total);
        let (ns, s_snapped) = snap_to_silence(s, &ctx.silences, ctx.silence_snap_tolerance, true);
        let (ne, e_snapped) = snap_to_silence(e, &ctx.silences, ctx.silence_snap_tolerance, false);
        if s_snapped {
            s = ns;
            warnings.push(VerifyIssue::warn(
                "CUT_SNAPPED_SILENCE",
                format!(
                    "cut[{idx}].start snapped from {:.3}s to silence edge {:.3}s",
                    cut.start, s
                ),
                Some(format!("cuts[{idx}].start")),
            ));
        }
        if e_snapped {
            e = ne;
            warnings.push(VerifyIssue::warn(
                "CUT_SNAPPED_SILENCE",
                format!(
                    "cut[{idx}].end snapped from {:.3}s to silence edge {:.3}s",
                    cut.end, e
                ),
                Some(format!("cuts[{idx}].end")),
            ));
        }
        if e <= s + 0.001 {
            warnings.push(VerifyIssue::warn(
                "INVALID_CUT_DROPPED",
                format!("cut[{idx}] has invalid range ({s:.3}s..{e:.3}s) and was dropped"),
                Some(format!("cuts[{idx}]")),
            ));
            continue;
        }
        raw_cuts.push(CutSegment {
            start: round3(s),
            end: round3(e),
            reason: cut.reason.as_deref().map(redact_secrets_and_emails),
        });
    }
    raw_cuts.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    let mut cuts: Vec<CutSegment> = Vec::new();
    for cut in raw_cuts {
        if let Some(last) = cuts.last_mut() {
            if cut.start <= last.end {
                warnings.push(VerifyIssue::warn(
                    "CUT_OVERLAP_MERGED",
                    format!(
                        "merged overlapping cuts ({:.3}s..{:.3}s) and ({:.3}s..{:.3}s)",
                        last.start, last.end, cut.start, cut.end
                    ),
                    Some("cuts".into()),
                ));
                if cut.end > last.end {
                    last.end = cut.end;
                }
                if last.reason.is_none() {
                    last.reason = cut.reason;
                }
                continue;
            }
        }
        cuts.push(cut);
    }

    let removed_duration = round3(cuts.iter().map(|c| c.end - c.start).sum());
    let (kept_duration, cut_ratio) = if total > 0.0 {
        let kept = round3((total - removed_duration).max(0.0));
        let ratio = (removed_duration / total).clamp(0.0, 1.0);
        (kept, (ratio * 10_000.0).round() / 10_000.0)
    } else {
        (0.0, 0.0)
    };
    if total > 0.0 && cut_ratio > max_ratio {
        errors.push(VerifyIssue::err(
            "OVER_CUT_RATIO",
            format!(
                "edit cuts {:.1}% of source duration ({removed_duration:.2}s / {total:.2}s), exceeding limit {:.1}%",
                cut_ratio * 100.0,
                max_ratio * 100.0
            ),
            Some("cuts".into()),
        ));
    }

    // 2. Shots: clamp, validate icons/effects, redact labels, remove overlaps.
    let known_icons: HashSet<String> = ctx.known_icons.iter().map(|s| s.to_lowercase()).collect();
    let known_effects: HashSet<String> =
        ctx.known_effects.iter().map(|s| s.to_lowercase()).collect();
    let mut raw_shots = Vec::new();
    for (idx, shot) in plan.shots.iter().enumerate() {
        let s = round3(clamp_time(shot.start, total));
        let e = round3(clamp_time(shot.end, total));
        if e <= s + 0.001 {
            warnings.push(VerifyIssue::warn(
                "INVALID_SHOT_DROPPED",
                format!(
                    "shot '{}' has invalid range ({s:.3}s..{e:.3}s) and was dropped",
                    shot.id
                ),
                Some(format!("shots[{idx}]")),
            ));
            continue;
        }
        let icon = shot.icon.as_ref().and_then(|ic| {
            if known_icons.is_empty() || known_icons.contains(&ic.to_lowercase()) {
                Some(ic.clone())
            } else {
                warnings.push(VerifyIssue::warn(
                    "UNKNOWN_ICON",
                    format!(
                        "shot '{}' references unknown icon '{ic}' (removed)",
                        shot.id
                    ),
                    Some(format!("shots[{idx}].icon")),
                ));
                None
            }
        });
        let effect = shot.effect.as_ref().and_then(|ef| {
            if known_effects.is_empty() || known_effects.contains(&ef.to_lowercase()) {
                Some(ef.clone())
            } else {
                warnings.push(VerifyIssue::warn(
                    "UNKNOWN_EFFECT",
                    format!(
                        "shot '{}' references unknown effect '{ef}' (removed)",
                        shot.id
                    ),
                    Some(format!("shots[{idx}].effect")),
                ));
                None
            }
        });
        raw_shots.push(PlanShot {
            id: shot.id.clone(),
            start: s,
            end: e,
            label: shot.label.as_deref().map(redact_secrets_and_emails),
            icon,
            effect,
        });
    }
    raw_shots.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    let mut shots: Vec<PlanShot> = Vec::new();
    for mut shot in raw_shots {
        if let Some(prev) = shots.last() {
            if shot.start < prev.end {
                let trimmed_start = round3(prev.end);
                if shot.end <= trimmed_start + 0.001 {
                    warnings.push(VerifyIssue::warn(
                        "SHOT_OVERLAP_DROPPED",
                        format!(
                            "shot '{}' ({:.3}s..{:.3}s) fully overlapped '{}' and was dropped",
                            shot.id, shot.start, shot.end, prev.id
                        ),
                        Some("shots".into()),
                    ));
                    continue;
                }
                warnings.push(VerifyIssue::warn(
                    "SHOT_OVERLAP_TRIMMED",
                    format!(
                        "shot '{}' start trimmed from {:.3}s to {trimmed_start:.3}s to avoid overlap with '{}'",
                        shot.id, shot.start, prev.id
                    ),
                    Some("shots".into()),
                ));
                shot.start = trimmed_start;
            }
        }
        shots.push(shot);
    }

    // 3. Animations: clamp, validate known kinds, remove overlaps.
    let known_anims: HashSet<String> = ctx
        .known_animations
        .iter()
        .map(|s| s.to_lowercase())
        .collect();
    let mut raw_anims = Vec::new();
    for (idx, anim) in plan.animations.iter().enumerate() {
        let s = round3(clamp_time(anim.start, total));
        let e = round3(clamp_time(anim.end, total));
        if e <= s + 0.001 {
            warnings.push(VerifyIssue::warn(
                "INVALID_ANIMATION_DROPPED",
                format!(
                    "animation '{}' has invalid range ({s:.3}s..{e:.3}s) and was dropped",
                    anim.id
                ),
                Some(format!("animations[{idx}]")),
            ));
            continue;
        }
        if !known_anims.is_empty() && !known_anims.contains(&anim.kind.to_lowercase()) {
            warnings.push(VerifyIssue::warn(
                "UNKNOWN_ANIMATION",
                format!(
                    "animation '{}' uses unknown kind '{}' (dropped)",
                    anim.id, anim.kind
                ),
                Some(format!("animations[{idx}].kind")),
            ));
            continue;
        }
        raw_anims.push(PlanAnimation {
            id: anim.id.clone(),
            kind: anim.kind.clone(),
            start: s,
            end: e,
            target: anim.target.clone(),
            params: anim.params.clone(),
        });
    }
    raw_anims.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    let mut animations: Vec<PlanAnimation> = Vec::new();
    for mut anim in raw_anims {
        if let Some(prev) = animations.last() {
            if anim.start < prev.end {
                let trimmed_start = round3(prev.end);
                if anim.end <= trimmed_start + 0.001 {
                    warnings.push(VerifyIssue::warn(
                        "ANIMATION_OVERLAP_DROPPED",
                        format!(
                            "animation '{}' ({:.3}s..{:.3}s) fully overlapped '{}' and was dropped",
                            anim.id, anim.start, anim.end, prev.id
                        ),
                        Some("animations".into()),
                    ));
                    continue;
                }
                warnings.push(VerifyIssue::warn(
                    "ANIMATION_OVERLAP_TRIMMED",
                    format!(
                        "animation '{}' start trimmed from {:.3}s to {trimmed_start:.3}s to avoid overlap with '{}'",
                        anim.id, anim.start, prev.id
                    ),
                    Some("animations".into()),
                ));
                anim.start = trimmed_start;
            }
        }
        animations.push(anim);
    }

    // 4. Sound effects: clamp timestamp & gain, redact names if needed.
    let mut sound_effects = Vec::new();
    for (idx, cue) in plan.sound_effects.iter().enumerate() {
        let at = round3(clamp_time(cue.at, total));
        if total > 0.0 && (cue.at < 0.0 || cue.at > total) {
            warnings.push(VerifyIssue::warn(
                "SFX_CLAMPED",
                format!(
                    "sound_effects[{idx}] '{}' timestamp {:.3}s clamped to {at:.3}s",
                    cue.name, cue.at
                ),
                Some(format!("sound_effects[{idx}].at")),
            ));
        }
        let gain_db = cue.gain_db.map(|g| {
            let clamped = g.clamp(-48.0, 6.0);
            if (clamped - g).abs() > 0.001 {
                warnings.push(VerifyIssue::warn(
                    "SFX_GAIN_CLAMPED",
                    format!(
                        "sound_effects[{idx}] '{}' gain {g:.1} dB clamped to {clamped:.1} dB",
                        cue.name
                    ),
                    Some(format!("sound_effects[{idx}].gain_db")),
                ));
            }
            clamped
        });
        sound_effects.push(SoundEffectCue {
            at,
            name: cue.name.trim().to_owned(),
            gain_db,
        });
    }
    sound_effects.sort_by(|a, b| a.at.total_cmp(&b.at));

    let sanitized = AiEditPlan {
        cuts,
        shots,
        animations,
        sound_effects,
        notes: plan.notes.as_deref().map(redact_secrets_and_emails),
    };

    VerifiedEditPlan {
        ok: errors.is_empty(),
        plan: sanitized,
        warnings,
        errors,
        cut_ratio,
        removed_duration,
        kept_duration,
    }
}

/// Attempts to extract and verify a structured [`AiEditPlan`] from free-form assistant text.
/// Returns `None` when the text does not contain a structured edit plan.
pub fn inspect_assistant_edit_plan(
    text: &str,
    total_duration: Option<f64>,
) -> Option<VerifiedEditPlan> {
    let json_str = extract_balanced_json(text)?;
    let value: Value = serde_json::from_str(&json_str).ok()?;
    let obj = value.as_object()?;
    let has_plan_field = ["cuts", "shots", "animations", "sound_effects"]
        .iter()
        .any(|k| obj.get(*k).is_some_and(|v| v.is_array()));
    if !has_plan_field {
        return None;
    }
    let plan: AiEditPlan = serde_json::from_value(value).ok()?;
    if plan.cuts.is_empty()
        && plan.shots.is_empty()
        && plan.animations.is_empty()
        && plan.sound_effects.is_empty()
    {
        return None;
    }
    let ctx = VerifyContext {
        total_duration: total_duration.unwrap_or(0.0),
        ..VerifyContext::default()
    };
    Some(verify_ai_edit_plan(&plan, &ctx))
}

/// Offline self-check report of the local machine (inspired by `aqui-studio/src/verifier.js`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentCheck {
    pub ok: bool,
    pub ffmpeg_available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ffmpeg_version: Option<String>,
    pub has_libx264: bool,
    pub has_aac: bool,
    pub workspace_writable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_cli_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_cli_path: Option<String>,
    pub issues: Vec<String>,
}

fn find_in_path(names: &[&str]) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Runs a local, offline machine check: FFmpeg, codecs (`libx264`, `aac`),
/// workspace write permission, and presence of Claude Code / Codex CLIs.
pub fn run_environment_self_check(workspace: &Path) -> EnvironmentCheck {
    let mut issues = Vec::new();
    let ffmpeg_output = Command::new("ffmpeg").arg("-version").output().ok();
    let (ffmpeg_available, ffmpeg_version) = match ffmpeg_output {
        Some(out) if out.status.success() => {
            let first = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
                .to_owned();
            (true, (!first.is_empty()).then_some(first))
        }
        _ => {
            issues.push("ffmpeg is not available on PATH".to_owned());
            (false, None)
        }
    };

    let (has_libx264, has_aac) = if ffmpeg_available {
        let enc = Command::new("ffmpeg")
            .args(["-hide_banner", "-encoders"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let x264 = enc.contains("libx264");
        let aac = enc.lines().any(|l| {
            let trimmed = l.trim();
            trimmed.contains(" aac ")
        });
        if !x264 {
            issues.push("ffmpeg encoder 'libx264' is missing".to_owned());
        }
        if !aac {
            issues.push("ffmpeg encoder 'aac' is missing".to_owned());
        }
        (x264, aac)
    } else {
        (false, false)
    };

    let probe = workspace.join(".ms-self-check.tmp");
    let workspace_writable = std::fs::create_dir_all(workspace)
        .and_then(|()| std::fs::write(&probe, b"ok"))
        .is_ok();
    let _ = std::fs::remove_file(&probe);
    if !workspace_writable {
        issues.push(format!(
            "workspace is not writable: {}",
            workspace.display()
        ));
    }

    let claude_names: &[&str] = if cfg!(windows) {
        &["claude.exe", "claude.cmd", "claude"]
    } else {
        &["claude"]
    };
    let codex_names: &[&str] = if cfg!(windows) {
        &["codex.exe", "codex.cmd", "codex"]
    } else {
        &["codex"]
    };
    let claude_cli_path = find_in_path(claude_names).map(|p| p.display().to_string());
    let codex_cli_path = find_in_path(codex_names).map(|p| p.display().to_string());

    EnvironmentCheck {
        ok: ffmpeg_available && has_libx264 && has_aac && workspace_writable,
        ffmpeg_available,
        ffmpeg_version,
        has_libx264,
        has_aac,
        workspace_writable,
        claude_cli_path,
        codex_cli_path,
        issues,
    }
}

/// A locally discovered video/motion skill parsed from a `SKILL.md` file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoSkillEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

/// Parses simple YAML frontmatter (`--- ... ---`) into a key/value map, supporting
/// single-line values and indented multi-line blocks (`|`, `>`, or continuation lines).
pub fn parse_skill_frontmatter(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let stripped = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = stripped
        .strip_prefix("---\r\n")
        .or_else(|| stripped.strip_prefix("---\n"))
    else {
        return map;
    };
    let end = rest
        .find("\r\n---")
        .or_else(|| rest.find("\n---"))
        .unwrap_or(rest.len());
    let header = &rest[..end];
    let mut current_key: Option<String> = None;

    for line in header.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let valid_key = !key.is_empty()
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
            if valid_key && !line.starts_with([' ', '\t']) {
                let raw_val = v.trim();
                let clean = if matches!(raw_val, "|" | ">" | "|-" | ">-" | "|+" | ">+") {
                    String::new()
                } else {
                    raw_val
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .or_else(|| {
                            raw_val
                                .strip_prefix('\'')
                                .and_then(|s| s.strip_suffix('\''))
                        })
                        .unwrap_or(raw_val)
                        .to_owned()
                };
                map.insert(key.to_owned(), clean);
                current_key = Some(key.to_owned());
                continue;
            }
        }
        if let Some(ref k) = current_key {
            if line.starts_with([' ', '\t']) {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let entry = map.entry(k.clone()).or_default();
                    if !entry.is_empty() {
                        entry.push(' ');
                    }
                    entry.push_str(trimmed);
                }
            }
        }
    }
    map
}

fn is_video_related(text: &str) -> bool {
    let lower = text.to_lowercase();
    const KEYWORDS: &[&str] = &[
        "video",
        "vidéo",
        "reel",
        "reels",
        "short",
        "shorts",
        "motion design",
        "motion graphic",
        "b-roll",
        "broll",
        "sous-titres",
        "subtitles",
        "captions",
    ];
    KEYWORDS.iter().any(|k| lower.contains(k))
}

fn short_skill_id(path: &Path) -> String {
    let mut hasher = Sha256::new();
    hasher.update(path.to_string_lossy().as_bytes());
    let digest = hasher.finalize();
    digest[..6].iter().map(|b| format!("{b:02x}")).collect()
}

/// Discovers local video/motion `SKILL.md` entries inside `home/.claude/skills`,
/// any projects listed in `home/.claude.json`, and `extra_roots`.
pub fn discover_video_skills(home: &Path, extra_roots: &[PathBuf]) -> Vec<VideoSkillEntry> {
    let mut roots: Vec<(PathBuf, Option<String>)> =
        vec![(home.join(".claude").join("skills"), None)];
    for root in extra_roots {
        let label = root.file_name().map(|n| n.to_string_lossy().into_owned());
        roots.push((root.join(".claude").join("skills"), label.clone()));
        roots.push((root.clone(), label));
    }
    let claude_json = home.join(".claude.json");
    if let Ok(raw) = std::fs::read_to_string(&claude_json) {
        if let Ok(val) = serde_json::from_str::<Value>(&raw) {
            if let Some(projects) = val.get("projects").and_then(Value::as_object) {
                for proj_path in projects.keys().take(300) {
                    let p = PathBuf::from(proj_path);
                    let label = p.file_name().map(|n| n.to_string_lossy().into_owned());
                    roots.push((p.join(".claude").join("skills"), label));
                }
            }
        }
    }

    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut found = Vec::new();
    for (skills_dir, project) in roots {
        let Ok(entries) = std::fs::read_dir(&skills_dir) else {
            continue;
        };
        for entry in entries.flatten().take(MAX_SKILLS_PER_DIR) {
            let name_os = entry.file_name();
            let dir_name = name_os.to_string_lossy();
            if dir_name.starts_with('.') {
                continue;
            }
            let dir_path = entry.path();
            if !dir_path.is_dir() {
                continue;
            }
            let real = dir_path.canonicalize().unwrap_or_else(|_| dir_path.clone());
            if !seen.insert(real.clone()) {
                continue;
            }
            let skill_file = real.join("SKILL.md");
            let Ok(meta) = std::fs::metadata(&skill_file) else {
                continue;
            };
            if !meta.is_file() || meta.len() > MAX_SKILL_FILE_BYTES {
                continue;
            }
            let Ok(content) = std::fs::read_to_string(&skill_file) else {
                continue;
            };
            let fm = parse_skill_frontmatter(&content);
            let name = fm
                .get("name")
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| dir_name.as_ref().to_owned());
            let desc_raw = fm.get("description").cloned().unwrap_or_default();
            let haystack = format!("{name} {dir_name} {desc_raw}");
            if !is_video_related(&haystack) {
                continue;
            }
            let clean_desc: String = redact_secrets_and_emails(&desc_raw)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(700)
                .collect();
            let clean_name: String = name.chars().take(60).collect();
            found.push(VideoSkillEntry {
                id: short_skill_id(&real),
                name: clean_name,
                description: clean_desc,
                path: real,
                project: project.clone(),
            });
            if found.len() >= MAX_DISCOVERED_SKILLS {
                return found;
            }
        }
    }
    found
}

/// Optional authenticated session metadata (inspired by `aqui-studio/src/compte.js`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSession {
    pub token: String,
    pub account_label: String,
}

/// Non-blocking, optional authentication interface. Disabled by default via [`NoopAuthProvider`].
pub trait AuthProvider: Send + Sync {
    fn is_enabled(&self) -> bool;
    fn status(&self) -> Option<AuthSession>;
    fn sign_out(&self) -> Result<(), String>;
}

/// Default offline authentication provider: always disabled, never touches the network.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopAuthProvider;

impl AuthProvider for NoopAuthProvider {
    fn is_enabled(&self) -> bool {
        false
    }
    fn status(&self) -> Option<AuthSession> {
        None
    }
    fn sign_out(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Receipt returned when an optional external sharing service publishes an artifact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareReceipt {
    pub id: String,
    pub url: String,
}

/// Non-blocking, optional sharing/community service interface (inspired by `aqui-studio/src/service.js`).
pub trait ShareService: Send + Sync {
    fn is_enabled(&self) -> bool;
    fn publish(&self, title: &str, artifact: &Path) -> Result<ShareReceipt, String>;
}

/// Default offline sharing service: always disabled, never touches the network.
#[derive(Clone, Copy, Debug, Default)]
pub struct OfflineShareService;

impl ShareService for OfflineShareService {
    fn is_enabled(&self) -> bool {
        false
    }
    fn publish(&self, _title: &str, _artifact: &Path) -> Result<ShareReceipt, String> {
        Err("sharing service is disabled in offline mode".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_balanced_json_handles_prose_and_code_fences() {
        let raw = r#"Here is the plan:
```json
{"cuts": [{"start": 1.0, "end": 2.5, "reason": "pause {long}"}], "notes": "ok"}
```
Hope this helps!"#;
        let extracted = extract_balanced_json(raw).expect("should extract json");
        let parsed: Value = serde_json::from_str(&extracted).unwrap();
        assert_eq!(parsed["cuts"][0]["start"], 1.0);
        assert_eq!(parsed["notes"], "ok");
    }

    #[test]
    fn extract_balanced_json_skips_invalid_leading_braces() {
        let raw = "note {not json} then {\"shots\": []}";
        let extracted = extract_balanced_json(raw).expect("should skip prose brace");
        assert_eq!(extracted, r#"{"shots": []}"#);
    }

    #[test]
    fn verify_ai_edit_plan_enforces_overcut_guardrail() {
        let plan = AiEditPlan {
            cuts: vec![CutSegment {
                start: 0.0,
                end: 8.0,
                reason: None,
            }],
            ..AiEditPlan::default()
        };
        let ctx = VerifyContext {
            total_duration: 10.0,
            max_cut_ratio: 0.70,
            ..VerifyContext::default()
        };
        let res = verify_ai_edit_plan(&plan, &ctx);
        assert!(!res.ok);
        assert!(res.errors.iter().any(|e| e.code == "OVER_CUT_RATIO"));
        assert!((res.cut_ratio - 0.8).abs() < 0.001);
        assert!((res.kept_duration - 2.0).abs() < 0.001);
    }

    #[test]
    fn verify_ai_edit_plan_snaps_silences_merges_and_validates_assets() {
        let plan = AiEditPlan {
            cuts: vec![
                CutSegment {
                    start: 1.08,
                    end: 2.0,
                    reason: Some("email test@example.com".into()),
                },
                CutSegment {
                    start: 1.8,
                    end: 3.0,
                    reason: None,
                },
            ],
            shots: vec![
                PlanShot {
                    id: "s1".into(),
                    start: 0.0,
                    end: 4.0,
                    label: Some("token sk-1234567890abcdef".into()),
                    icon: Some("unknown-icon".into()),
                    effect: Some("blur".into()),
                },
                PlanShot {
                    id: "s2".into(),
                    start: 3.0,
                    end: 6.0,
                    label: None,
                    icon: Some("play".into()),
                    effect: Some("bad-fx".into()),
                },
            ],
            animations: vec![
                PlanAnimation {
                    id: "a1".into(),
                    kind: "fade".into(),
                    start: 0.5,
                    end: 2.5,
                    target: None,
                    params: None,
                },
                PlanAnimation {
                    id: "a2".into(),
                    kind: "fade".into(),
                    start: 2.0,
                    end: 3.0,
                    target: None,
                    params: None,
                },
                PlanAnimation {
                    id: "a3".into(),
                    kind: "explode".into(),
                    start: 4.0,
                    end: 5.0,
                    target: None,
                    params: None,
                },
            ],
            sound_effects: vec![SoundEffectCue {
                at: 12.0,
                name: "whoosh".into(),
                gain_db: Some(12.0),
            }],
            notes: Some("contact dev@studio.org".into()),
        };
        let ctx = VerifyContext {
            total_duration: 10.0,
            max_cut_ratio: 0.70,
            silences: vec![(1.0, 2.05)],
            silence_snap_tolerance: 0.15,
            known_icons: vec!["play".into()],
            known_effects: vec!["blur".into()],
            known_animations: vec!["fade".into()],
        };
        let res = verify_ai_edit_plan(&plan, &ctx);
        assert!(res.ok);
        assert_eq!(res.plan.cuts.len(), 1);
        assert!((res.plan.cuts[0].start - 1.0).abs() < 0.001);
        assert_eq!(res.plan.cuts[0].reason.as_deref(), Some("email •••"));
        assert_eq!(res.plan.shots[0].label.as_deref(), Some("token •••"));
        assert_eq!(res.plan.shots[0].icon, None);
        assert_eq!(res.plan.shots[0].effect.as_deref(), Some("blur"));
        assert!((res.plan.shots[1].start - 4.0).abs() < 0.001);
        assert_eq!(res.plan.shots[1].effect, None);
        assert_eq!(res.plan.animations.len(), 2);
        assert!((res.plan.animations[1].start - 2.5).abs() < 0.001);
        assert!((res.plan.sound_effects[0].at - 10.0).abs() < 0.001);
        assert_eq!(res.plan.sound_effects[0].gain_db, Some(6.0));
        assert_eq!(res.plan.notes.as_deref(), Some("contact •••"));
    }

    #[test]
    fn redact_secrets_and_emails_masks_all_patterns() {
        let s =
            "key sk-abcDEF1234567890 mail alice@domain.test hex 0123456789abcdef0123456789abcdef";
        let masked = redact_secrets_and_emails(s);
        assert!(!masked.contains("sk-abcDEF"));
        assert!(!masked.contains("alice@domain.test"));
        assert!(!masked.contains("0123456789abcdef0123456789abcdef"));
        assert_eq!(masked.matches("•••").count(), 3);
    }

    #[test]
    fn discover_video_skills_parses_frontmatter_and_filters() {
        let tmp = std::env::temp_dir().join(format!("ms-verify-skills-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let skills_dir = tmp.join(".claude").join("skills");
        let vid_dir = skills_dir.join("my-reels");
        let other_dir = skills_dir.join("sql-helper");
        std::fs::create_dir_all(&vid_dir).unwrap();
        std::fs::create_dir_all(&other_dir).unwrap();
        std::fs::write(
            vid_dir.join("SKILL.md"),
            "---\nname: Reel Montage\ndescription: >\n  Dynamic motion design reels for user@example.com\n---\nBody\n",
        )
        .unwrap();
        std::fs::write(
            other_dir.join("SKILL.md"),
            "---\nname: SQL Helper\ndescription: Writes Postgres queries\n---\n",
        )
        .unwrap();
        let found = discover_video_skills(&tmp, &[]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Reel Montage");
        assert!(found[0].description.contains("•••"));
        assert!(!found[0].description.contains("user@example.com"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn self_check_reports_workspace_writability_offline() {
        let tmp = std::env::temp_dir().join(format!("ms-verify-check-{}", std::process::id()));
        let check = run_environment_self_check(&tmp);
        assert!(check.workspace_writable);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn noop_auth_and_offline_share_are_disabled() {
        let auth = NoopAuthProvider;
        assert!(!auth.is_enabled());
        assert!(auth.status().is_none());
        assert!(auth.sign_out().is_ok());

        let share = OfflineShareService;
        assert!(!share.is_enabled());
        assert!(share.publish("demo", Path::new("out.mp4")).is_err());
    }
}
