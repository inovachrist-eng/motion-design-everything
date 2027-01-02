#![forbid(unsafe_code)]

use std::io::{self, Read};

use ms_procedural_world::{eval_procedural_world, list_procedural_primitives, ProceduralWorldSpec};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--list") | None => {
            let catalog = list_procedural_primitives();
            match serde_json::to_string_pretty(&catalog) {
                Ok(json) => println!("{json}"),
                Err(err) => {
                    eprintln!("failed to serialize primitive catalog: {err}");
                    std::process::exit(1);
                }
            }
        }
        Some("--eval") => {
            let mut input = String::new();
            if let Err(err) = io::stdin().read_to_string(&mut input) {
                eprintln!("failed to read stdin: {err}");
                std::process::exit(1);
            }
            let spec: ProceduralWorldSpec = match serde_json::from_str(&input) {
                Ok(spec) => spec,
                Err(err) => {
                    eprintln!("invalid ProceduralWorldSpec JSON: {err}");
                    std::process::exit(1);
                }
            };
            match eval_procedural_world(&spec) {
                Ok(summary) => match serde_json::to_string_pretty(&summary) {
                    Ok(json) => println!("{json}"),
                    Err(err) => {
                        eprintln!("failed to serialize eval summary: {err}");
                        std::process::exit(1);
                    }
                },
                Err(err) => {
                    eprintln!("evaluation failed: {err}");
                    std::process::exit(1);
                }
            }
        }
        Some(flag) => {
            eprintln!("unknown argument '{flag}'; expected --list or --eval");
            std::process::exit(1);
        }
    }
}
