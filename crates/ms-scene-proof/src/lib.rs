#![forbid(unsafe_code)]

//! Deterministic pre-render scene proof and budget validator.
//!
//! Validates scene dimensions, frame count, sample count, triangle budget, and
//! shutter-adjusted work estimates using saturating integer arithmetic, and
//! produces a canonical SHA-256 digest that is invariant to JSON key order.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Current schema version for [`SceneProofReport`].
pub const SCHEMA_VERSION: u32 = 1;

/// Per-sample shutter setup cost expressed as equivalent pixels.
pub const SHUTTER_SETUP_PIXELS: u64 = 256;

/// Minimum held-frame memory/work cost per sample when motion shutter is active.
pub const SHUTTER_HELD_FLOOR_PER_SAMPLE: u64 = 1 << 18;

fn default_scene_id() -> String {
    "untitled".to_string()
}

fn default_width() -> u32 {
    1280
}

fn default_height() -> u32 {
    720
}

fn default_frames() -> u32 {
    1
}

fn default_samples_per_pixel() -> u32 {
    16
}

/// Input specification describing a render job to verify before execution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneProofSpec {
    #[serde(default = "default_scene_id")]
    pub scene_id: String,
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default = "default_frames")]
    pub frames: u32,
    #[serde(default = "default_samples_per_pixel")]
    pub samples_per_pixel: u32,
    #[serde(default)]
    pub triangle_count: u64,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub shutter_active: bool,
    #[serde(default)]
    pub payload_json: Option<serde_json::Value>,
}

impl Default for SceneProofSpec {
    fn default() -> Self {
        Self {
            scene_id: default_scene_id(),
            width: default_width(),
            height: default_height(),
            frames: default_frames(),
            samples_per_pixel: default_samples_per_pixel(),
            triangle_count: 0,
            seed: 0,
            shutter_active: false,
            payload_json: None,
        }
    }
}

fn default_max_frames() -> u32 {
    10_000
}

fn default_max_triangles() -> u64 {
    50_000_000
}

fn default_max_samples() -> u32 {
    4_096
}

fn default_max_work() -> u64 {
    1 << 34
}

/// Resource budget limits enforced by [`verify_scene_proof`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofBudget {
    #[serde(default = "default_max_frames")]
    pub max_frames: u32,
    #[serde(default = "default_max_triangles")]
    pub max_triangles: u64,
    #[serde(default = "default_max_samples")]
    pub max_samples: u32,
    #[serde(default = "default_max_work")]
    pub max_work: u64,
}

impl Default for ProofBudget {
    fn default() -> Self {
        Self {
            max_frames: default_max_frames(),
            max_triangles: default_max_triangles(),
            max_samples: default_max_samples(),
            max_work: default_max_work(),
        }
    }
}

/// A single budget or validity violation detected during proof verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofViolation {
    pub code: String,
    pub message: String,
}

impl ProofViolation {
    fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// Result returned by [`verify_scene_proof`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneProofReport {
    pub ok: bool,
    pub schema_version: u32,
    pub digest_sha256: String,
    pub estimated_work: u64,
    pub violations: Vec<ProofViolation>,
    pub warnings: Vec<String>,
}

/// Recursively serializes a JSON value with lexicographically sorted object keys
/// and no insignificant whitespace.
fn write_canonical_json(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::Null => out.push_str("null"),
        serde_json::Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        serde_json::Value::Number(n) => out.push_str(&n.to_string()),
        serde_json::Value::String(s) => {
            if let Ok(encoded) = serde_json::to_string(s) {
                out.push_str(&encoded);
            }
        }
        serde_json::Value::Array(items) => {
            out.push('[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_canonical_json(item, out);
            }
            out.push(']');
        }
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_unstable();
            out.push('{');
            for (idx, key) in keys.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                if let Ok(encoded_key) = serde_json::to_string(key) {
                    out.push_str(&encoded_key);
                }
                out.push(':');
                if let Some(v) = map.get(*key) {
                    write_canonical_json(v, out);
                }
            }
            out.push('}');
        }
    }
}

/// Computes a deterministic SHA-256 hex digest over a JSON value using canonical
/// sorted-key serialization.
pub fn compute_canonical_sha256(value: &serde_json::Value) -> String {
    let mut canonical = String::new();
    write_canonical_json(value, &mut canonical);
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    hex::encode(hasher.finalize())
}

/// Estimates render work in pixel-samples using saturating arithmetic.
///
/// When `shutter_active` is enabled, each sample incurs setup overhead equivalent
/// to [`SHUTTER_SETUP_PIXELS`] and a minimum held-frame floor of
/// [`SHUTTER_HELD_FLOOR_PER_SAMPLE`] per sample.
pub fn estimate_render_work(spec: &SceneProofSpec) -> u64 {
    let mut pixels = u64::from(spec.width).saturating_mul(u64::from(spec.height));
    if spec.shutter_active {
        pixels = pixels.saturating_add(SHUTTER_SETUP_PIXELS);
    }
    let samples = u64::from(spec.samples_per_pixel);
    let frames = u64::from(spec.frames);
    let base_work = pixels.saturating_mul(samples).saturating_mul(frames);
    if spec.shutter_active {
        base_work.max(samples.saturating_mul(SHUTTER_HELD_FLOOR_PER_SAMPLE))
    } else {
        base_work
    }
}

/// Validates a [`SceneProofSpec`] against a [`ProofBudget`] and computes its
/// canonical SHA-256 digest.
pub fn verify_scene_proof(spec: &SceneProofSpec, budget: &ProofBudget) -> SceneProofReport {
    let mut violations = Vec::new();
    let mut warnings = Vec::new();

    if spec.scene_id.trim().is_empty() {
        warnings.push("scene_id is empty; using blank identifier in digest".to_string());
    }

    if spec.width == 0 || spec.height == 0 {
        violations.push(ProofViolation::new(
            "invalid_dimensions",
            format!(
                "width ({}) and height ({}) must both be greater than 0",
                spec.width, spec.height
            ),
        ));
    }

    if spec.frames == 0 || spec.frames > budget.max_frames {
        violations.push(ProofViolation::new(
            "frame_budget_exceeded",
            format!(
                "frames ({}) must be in range 1..={}",
                spec.frames, budget.max_frames
            ),
        ));
    }

    if spec.samples_per_pixel == 0 || spec.samples_per_pixel > budget.max_samples {
        violations.push(ProofViolation::new(
            "sample_budget_exceeded",
            format!(
                "samples_per_pixel ({}) must be in range 1..={}",
                spec.samples_per_pixel, budget.max_samples
            ),
        ));
    }

    if spec.triangle_count > budget.max_triangles {
        violations.push(ProofViolation::new(
            "triangle_budget_exceeded",
            format!(
                "triangle_count ({}) exceeds max_triangles ({})",
                spec.triangle_count, budget.max_triangles
            ),
        ));
    }

    let estimated_work = estimate_render_work(spec);
    if estimated_work > budget.max_work {
        violations.push(ProofViolation::new(
            "work_budget_exceeded",
            format!(
                "estimated_work ({}) exceeds max_work ({})",
                estimated_work, budget.max_work
            ),
        ));
    } else if budget.max_work > 0 && estimated_work >= budget.max_work.saturating_mul(4) / 5 {
        warnings.push(format!(
            "estimated_work ({}) is at or above 80% of max_work ({})",
            estimated_work, budget.max_work
        ));
    }

    if spec.shutter_active {
        let base_no_shutter = u64::from(spec.width)
            .saturating_mul(u64::from(spec.height))
            .saturating_mul(u64::from(spec.samples_per_pixel))
            .saturating_mul(u64::from(spec.frames));
        let floor = u64::from(spec.samples_per_pixel).saturating_mul(SHUTTER_HELD_FLOOR_PER_SAMPLE);
        if floor > base_no_shutter {
            warnings.push(format!(
                "shutter_active raised estimated_work from {base_no_shutter} to held-frame floor {floor}"
            ));
        }
    }

    let canonical_payload = serde_json::to_value(spec).unwrap_or(serde_json::Value::Null);
    let digest_sha256 = compute_canonical_sha256(&canonical_payload);

    SceneProofReport {
        ok: violations.is_empty(),
        schema_version: SCHEMA_VERSION,
        digest_sha256,
        estimated_work,
        violations,
        warnings,
    }
}
