#![forbid(unsafe_code)]

use std::io::{self, Read};

use ms_physics::{estimate_physics_budget, PhysicsBudgetSpec};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 || args[1] != "--budget" {
        eprintln!("usage: ms-physics --budget < spec.json");
        std::process::exit(2);
    }

    let mut input = String::new();
    if let Err(err) = io::stdin().read_to_string(&mut input) {
        eprintln!("failed to read stdin: {err}");
        std::process::exit(1);
    }

    let spec: PhysicsBudgetSpec = match serde_json::from_str(&input) {
        Ok(spec) => spec,
        Err(err) => {
            eprintln!("invalid PhysicsBudgetSpec JSON: {err}");
            std::process::exit(1);
        }
    };

    let report = estimate_physics_budget(&spec);
    match serde_json::to_string_pretty(&report) {
        Ok(json) => {
            println!("{json}");
        }
        Err(err) => {
            eprintln!("failed to serialize PhysicsBudgetReport: {err}");
            std::process::exit(1);
        }
    }
}
