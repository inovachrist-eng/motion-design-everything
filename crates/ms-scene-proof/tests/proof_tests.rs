use ms_scene_proof::{
    compute_canonical_sha256, estimate_render_work, verify_scene_proof, ProofBudget,
    SceneProofSpec, SCHEMA_VERSION,
};
use serde_json::json;

#[test]
fn valid_scene_passes_proof() {
    let spec = SceneProofSpec {
        scene_id: "coastal-shot-01".to_string(),
        width: 1920,
        height: 1080,
        frames: 24,
        samples_per_pixel: 32,
        triangle_count: 250_000,
        seed: 42,
        shutter_active: false,
        payload_json: Some(json!({ "camera": "wide", "exposure": 1.0 })),
    };
    let report = verify_scene_proof(&spec, &ProofBudget::default());
    assert!(report.ok);
    assert_eq!(report.schema_version, SCHEMA_VERSION);
    assert!(report.violations.is_empty());
    assert_eq!(report.digest_sha256.len(), 64);
    assert_eq!(report.estimated_work, 1920_u64 * 1080 * 24 * 32);
}

#[test]
fn zero_dimensions_report_violation() {
    let spec = SceneProofSpec {
        width: 0,
        height: 720,
        frames: 1,
        samples_per_pixel: 8,
        ..Default::default()
    };
    let report = verify_scene_proof(&spec, &ProofBudget::default());
    assert!(!report.ok);
    assert!(report
        .violations
        .iter()
        .any(|v| v.code == "invalid_dimensions"));

    let spec_zero_h = SceneProofSpec {
        width: 640,
        height: 0,
        ..spec
    };
    let report_h = verify_scene_proof(&spec_zero_h, &ProofBudget::default());
    assert!(!report_h.ok);
    assert!(report_h
        .violations
        .iter()
        .any(|v| v.code == "invalid_dimensions"));
}

#[test]
fn triangle_sample_frame_and_work_violations() {
    let budget = ProofBudget {
        max_frames: 10,
        max_triangles: 1_000,
        max_samples: 16,
        max_work: 500_000,
    };
    let spec = SceneProofSpec {
        scene_id: "over-budget".to_string(),
        width: 1024,
        height: 1024,
        frames: 12,
        samples_per_pixel: 64,
        triangle_count: 5_000,
        seed: 7,
        shutter_active: false,
        payload_json: None,
    };
    let report = verify_scene_proof(&spec, &budget);
    assert!(!report.ok);
    let codes: Vec<&str> = report.violations.iter().map(|v| v.code.as_str()).collect();
    assert!(codes.contains(&"frame_budget_exceeded"));
    assert!(codes.contains(&"sample_budget_exceeded"));
    assert!(codes.contains(&"triangle_budget_exceeded"));
    assert!(codes.contains(&"work_budget_exceeded"));
}

#[test]
fn zero_frames_and_zero_samples_fail() {
    let spec = SceneProofSpec {
        frames: 0,
        samples_per_pixel: 0,
        ..Default::default()
    };
    let report = verify_scene_proof(&spec, &ProofBudget::default());
    assert!(!report.ok);
    assert!(report
        .violations
        .iter()
        .any(|v| v.code == "frame_budget_exceeded"));
    assert!(report
        .violations
        .iter()
        .any(|v| v.code == "sample_budget_exceeded"));
}

#[test]
fn shutter_overhead_increases_estimated_work() {
    let base = SceneProofSpec {
        scene_id: "shutter-test".to_string(),
        width: 64,
        height: 64,
        frames: 2,
        samples_per_pixel: 4,
        shutter_active: false,
        ..Default::default()
    };
    let with_shutter = SceneProofSpec {
        shutter_active: true,
        ..base.clone()
    };
    let work_off = estimate_render_work(&base);
    let work_on = estimate_render_work(&with_shutter);
    assert!(work_on > work_off);

    let large_base = SceneProofSpec {
        width: 1920,
        height: 1080,
        frames: 10,
        samples_per_pixel: 8,
        shutter_active: false,
        ..base
    };
    let large_shutter = SceneProofSpec {
        shutter_active: true,
        ..large_base.clone()
    };
    assert!(estimate_render_work(&large_shutter) > estimate_render_work(&large_base));
}

#[test]
fn canonical_sha256_is_invariant_to_key_order() {
    let v1: serde_json::Value =
        serde_json::from_str(r#"{"z":1,"a":{"d":true,"b":[3,2,1],"c":"hi"}}"#).unwrap();
    let v2: serde_json::Value =
        serde_json::from_str(r#"{"a":{"c":"hi","b":[3,2,1],"d":true},"z":1}"#).unwrap();

    assert_eq!(compute_canonical_sha256(&v1), compute_canonical_sha256(&v2));

    let v3: serde_json::Value =
        serde_json::from_str(r#"{"a":{"c":"hi","b":[1,2,3],"d":true},"z":1}"#).unwrap();
    assert_ne!(compute_canonical_sha256(&v1), compute_canonical_sha256(&v3));
}

#[test]
fn saturating_work_does_not_overflow() {
    let huge = SceneProofSpec {
        width: u32::MAX,
        height: u32::MAX,
        frames: u32::MAX,
        samples_per_pixel: u32::MAX,
        shutter_active: true,
        ..Default::default()
    };
    let report = verify_scene_proof(&huge, &ProofBudget::default());
    assert!(!report.ok);
    assert_eq!(report.estimated_work, u64::MAX);
}
