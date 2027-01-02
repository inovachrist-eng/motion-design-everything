use ms_uv_atlas::{generate_uv_atlas, UvAtlasConfig, UvMeshInput, UvPreset};
use std::io::Read;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().map(String::as_str) == Some("uv-atlas") {
        args.next();
    }

    let mut input_path: Option<String> = None;
    let mut config = UvAtlasConfig::default();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" | "-i" => {
                input_path = Some(
                    args.next()
                        .ok_or_else(|| format!("Missing value for {arg}"))?,
                );
            }
            "--preset" => {
                let val = args
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                config.preset = UvPreset::from_name(&val)?;
            }
            "--margin" => {
                let val = args
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                config.margin_px = val
                    .parse::<u32>()
                    .map_err(|e| format!("Invalid --margin value '{val}': {e}"))?;
            }
            "--resolution" => {
                let val = args
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                config.resolution = val
                    .parse::<u32>()
                    .map_err(|e| format!("Invalid --resolution value '{val}': {e}"))?;
            }
            "--front" => {
                let val = args
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                config.front_axis = Some(val);
            }
            "--no-weld" => {
                config.weld_positions = false;
            }
            "--compact" => {
                config.compact_output = true;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: ms-uv-atlas [uv-atlas] [--input <file>] [--preset balanced|fewer-islands|low-stretch|compact] [--margin <px>] [--resolution <px>] [--front <axis>] [--no-weld] [--compact]"
                );
                return Ok(());
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    let payload = match input_path {
        Some(path) => {
            std::fs::read_to_string(&path).map_err(|e| format!("Failed to read '{path}': {e}"))?
        }
        None => {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("Failed to read stdin: {e}"))?;
            buf
        }
    };

    let mesh: UvMeshInput =
        serde_json::from_str(&payload).map_err(|e| format!("Invalid mesh JSON input: {e}"))?;
    let output = generate_uv_atlas(&mesh, &config)?;
    let encoded = if config.compact_output {
        serde_json::to_string(&output)
    } else {
        serde_json::to_string_pretty(&output)
    }
    .map_err(|e| format!("Failed to serialize UV atlas JSON: {e}"))?;

    println!("{encoded}");
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("ms-uv-atlas: {err}");
        std::process::exit(1);
    }
}
