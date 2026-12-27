use ms_mde_core::{validate_project, LiveSession, PropPatch, ValidationOptions};
use serde_json::Value;
use std::fs;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: ms-mde-core <validate|patch-bench> <spec.mde.json> [--strict-keys] [--audio-duration SEC] [--xfade-overlap SEC]");
        std::process::exit(2);
    }
    let cmd = args[1].as_str();
    let spec_path = &args[2];
    let raw = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        eprintln!("Failed to read {spec_path}: {e}");
        std::process::exit(1);
    });

    let t0 = Instant::now();
    let val: Value = serde_json::from_str(&raw).unwrap_or_else(|e| {
        eprintln!("Invalid JSON: {e}");
        std::process::exit(1);
    });

    match cmd {
        "validate" => {
            let mut opts = ValidationOptions::default();
            for i in 3..args.len() {
                match args[i].as_str() {
                    "--strict-keys" => opts.strict_keys = true,
                    "--audio-duration" => {
                        if let Some(v) = args.get(i + 1).and_then(|s| s.parse::<f64>().ok()) {
                            opts.audio_duration_sec = Some(v);
                        }
                    }
                    "--xfade-overlap" => {
                        if let Some(v) = args.get(i + 1).and_then(|s| s.parse::<f64>().ok()) {
                            opts.xfade_overlap_sec = Some(v);
                        }
                    }
                    _ => {}
                }
            }
            let report = validate_project(&val, &opts);
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let out = serde_json::json!({
                "elapsedMs": (elapsed_ms * 1000.0).round() / 1000.0,
                "report": report,
            });
            println!("{}", serde_json::to_string(&out).unwrap());
            if !report.ok {
                std::process::exit(1);
            }
        }
        "patch-bench" => {
            let mut session = LiveSession::new(val.clone());
            let first_key = val
                .get("scenes")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|s| s.get("key").or_else(|| s.get("id")))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if first_key.is_empty() {
                println!(
                    "{}",
                    serde_json::json!({ "ok": false, "reason": "No key found in first scene" })
                );
                std::process::exit(1);
            }
            let delta = session
                .apply_patch(PropPatch {
                    key: first_key,
                    prop: "title".into(),
                    value: Value::String("Patched title".into()),
                    t_sec: 1.2,
                })
                .unwrap();
            println!(
                "{}",
                serde_json::json!({ "ok": true, "keysIndexed": session.key_count(), "delta": delta })
            );
        }
        _ => {
            eprintln!("Unknown command: {cmd}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_hallucinated_flow_subtitle_and_duplicate_key() {
        let spec = json!({
            "scenes": [
                {
                    "key": "s1",
                    "layout": "flow-diagram",
                    "durationSec": 10,
                    "flowDiagram": { "sources": [], "target": { "id": "t", "label": "X", "subtitle": "bad" } }
                },
                { "key": "s1", "layout": "unknown-xyz", "durationSec": 10 }
            ]
        });
        let report = validate_project(
            &spec,
            &ValidationOptions {
                strict_keys: true,
                ..Default::default()
            },
        );
        assert!(!report.ok);
        let codes: Vec<_> = report.issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"HALLUCINATED_FIELD"));
        assert!(codes.contains(&"DUPLICATE_KEY"));
        assert!(codes.contains(&"UNKNOWN_LAYOUT"));
    }

    #[test]
    fn live_prop_patch_updates_in_microseconds() {
        let spec = json!({
            "scenes": [{ "key": "scene.act1.intro", "layout": "punchline", "title": "Old", "durationSec": 8 }]
        });
        let mut session = LiveSession::new(spec);
        let delta = session
            .apply_patch(PropPatch {
                key: "scene.act1.intro".into(),
                prop: "title".into(),
                value: json!("New"),
                t_sec: 2.0,
            })
            .unwrap();
        assert_eq!(delta.frame_state.len(), 3);
        assert!(delta.frame_state[0] > 0.99);
    }
}
