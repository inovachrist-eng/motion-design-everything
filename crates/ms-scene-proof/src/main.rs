#![forbid(unsafe_code)]

use std::io::{self, Read};

use ms_scene_proof::{verify_scene_proof, ProofBudget, SceneProofSpec};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct WrappedInput {
    spec: SceneProofSpec,
    #[serde(default)]
    budget: Option<ProofBudget>,
}

#[derive(Debug, Deserialize)]
struct FlatInput {
    #[serde(flatten)]
    spec: SceneProofSpec,
    #[serde(default)]
    max_frames: Option<u32>,
    #[serde(default)]
    max_triangles: Option<u64>,
    #[serde(default)]
    max_samples: Option<u32>,
    #[serde(default)]
    max_work: Option<u64>,
}

fn parse_input(raw: &str) -> Result<(SceneProofSpec, ProofBudget), String> {
    let value: serde_json::Value =
        serde_json::from_str(raw).map_err(|err| format!("invalid JSON input: {err}"))?;

    if value.get("spec").is_some() {
        let wrapped: WrappedInput = serde_json::from_value(value)
            .map_err(|err| format!("invalid wrapped proof input: {err}"))?;
        Ok((wrapped.spec, wrapped.budget.unwrap_or_default()))
    } else {
        let flat: FlatInput = serde_json::from_value(value)
            .map_err(|err| format!("invalid flat proof input: {err}"))?;
        let mut budget = ProofBudget::default();
        if let Some(v) = flat.max_frames {
            budget.max_frames = v;
        }
        if let Some(v) = flat.max_triangles {
            budget.max_triangles = v;
        }
        if let Some(v) = flat.max_samples {
            budget.max_samples = v;
        }
        if let Some(v) = flat.max_work {
            budget.max_work = v;
        }
        Ok((flat.spec, budget))
    }
}

fn main() {
    let mut input = String::new();
    if let Err(err) = io::stdin().read_to_string(&mut input) {
        eprintln!("failed to read stdin: {err}");
        std::process::exit(1);
    }

    let (spec, budget) = match parse_input(&input) {
        Ok(pair) => pair,
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(1);
        }
    };

    let report = verify_scene_proof(&spec, &budget);
    match serde_json::to_string_pretty(&report) {
        Ok(json) => println!("{json}"),
        Err(err) => {
            eprintln!("failed to serialize report: {err}");
            std::process::exit(1);
        }
    }
}
