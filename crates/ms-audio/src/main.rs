use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use ms_audio::analyze::{analyze_fft_file, analyze_file};
use ms_audio::master::{master_file, MasterOptions};
use ms_audio::sfx_bank::{render_sfx_pitched, write_sfx_wav};
use ms_audio::silence::{analyze_silences_file, SilenceOptions};
use serde_json::json;

fn print_usage() {
    eprintln!(
        "Usage:
  ms-audio analyze <input>
  ms-audio fft <input> [--fps 30] [--bands 64] [--out <file.json>]
  ms-audio master <input> <output.wav> [--lufs -16] [--tp -1.5] [--fade-out 0.4]
  ms-audio silences <input> [--finesse 0] [--margin 0.08] [--join 0.22] [--min-speech 0.06]
  ms-audio sfx <name> <output.wav> [--pitch 1.0]"
    );
}

fn parse_f64_flag(args: &[String], i: &mut usize, name: &str) -> Result<f64, String> {
    *i += 1;
    let val = args
        .get(*i)
        .ok_or_else(|| format!("missing value for {name}"))?;
    val.parse::<f64>()
        .map_err(|_| format!("invalid numeric value for {name}: {val}"))
}

fn parse_usize_flag(args: &[String], i: &mut usize, name: &str) -> Result<usize, String> {
    *i += 1;
    let val = args
        .get(*i)
        .ok_or_else(|| format!("missing value for {name}"))?;
    val.parse::<usize>()
        .map_err(|_| format!("invalid integer value for {name}: {val}"))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(|s| s.as_str()) else {
        print_usage();
        return Err("missing subcommand".to_string());
    };

    match cmd {
        "analyze" => {
            let input = args
                .get(1)
                .ok_or_else(|| "usage: ms-audio analyze <input>".to_string())?;
            let report = analyze_file(&PathBuf::from(input))?;
            let out =
                serde_json::to_string(&report).map_err(|e| format!("json serialize error: {e}"))?;
            println!("{out}");
            Ok(())
        }
        "fft" => {
            let input = args.get(1).ok_or_else(|| {
                "usage: ms-audio fft <input> [--fps 30] [--bands 64] [--out <file.json>]"
                    .to_string()
            })?;
            let mut fps = 30.0f64;
            let mut bands = 64usize;
            let mut out_path: Option<PathBuf> = None;

            let mut i = 2usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--fps" => fps = parse_f64_flag(&args, &mut i, "--fps")?,
                    "--bands" => bands = parse_usize_flag(&args, &mut i, "--bands")?,
                    "--out" => {
                        i += 1;
                        let p = args
                            .get(i)
                            .ok_or_else(|| "missing value for --out".to_string())?;
                        out_path = Some(PathBuf::from(p));
                    }
                    other => return Err(format!("unknown flag: {other}")),
                }
                i += 1;
            }

            let report = analyze_fft_file(&PathBuf::from(input), fps, bands)?;
            let serialized =
                serde_json::to_string(&report).map_err(|e| format!("json serialize error: {e}"))?;

            if let Some(path) = out_path {
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() {
                        fs::create_dir_all(parent).map_err(|e| {
                            format!("failed to create directory {}: {e}", parent.display())
                        })?;
                    }
                }
                fs::write(&path, &serialized)
                    .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
                let summary = json!({
                    "ok": true,
                    "out": path.to_string_lossy(),
                    "frames": report.frames.len(),
                    "bands": report.bands,
                    "fps": report.fps,
                    "duration_sec": report.duration_sec,
                    "elapsed_ms": report.elapsed_ms,
                });
                println!("{summary}");
            } else {
                println!("{serialized}");
            }
            Ok(())
        }
        "master" => {
            let input = args
                .get(1)
                .ok_or_else(|| "usage: ms-audio master <input> <output.wav> [--lufs -16] [--tp -1.5] [--fade-out 0.4]".to_string())?;
            let output = args
                .get(2)
                .ok_or_else(|| "usage: ms-audio master <input> <output.wav> [--lufs -16] [--tp -1.5] [--fade-out 0.4]".to_string())?;
            let mut opts = MasterOptions::default();

            let mut i = 3usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--lufs" => opts.target_lufs = parse_f64_flag(&args, &mut i, "--lufs")?,
                    "--tp" => opts.true_peak_dbtp = parse_f64_flag(&args, &mut i, "--tp")?,
                    "--fade-out" => {
                        opts.fade_out_sec = parse_f64_flag(&args, &mut i, "--fade-out")?
                    }
                    other => return Err(format!("unknown flag: {other}")),
                }
                i += 1;
            }

            let result = master_file(&PathBuf::from(input), &PathBuf::from(output), &opts)?;
            let out =
                serde_json::to_string(&result).map_err(|e| format!("json serialize error: {e}"))?;
            println!("{out}");
            Ok(())
        }
        "silences" => {
            let input = args.get(1).ok_or_else(|| {
                "usage: ms-audio silences <input> [--finesse 0] [--margin 0.08] [--join 0.22] [--min-speech 0.06]"
                    .to_string()
            })?;
            let mut opts = SilenceOptions::default();

            let mut i = 2usize;
            while i < args.len() {
                match args[i].as_str() {
                    flag @ ("--finesse" | "--threshold-db") => {
                        let flag = flag.to_owned();
                        opts.finesse_db = parse_f64_flag(&args, &mut i, &flag)? as f32
                    }
                    "--margin" => opts.margin_sec = parse_f64_flag(&args, &mut i, "--margin")?,
                    flag @ ("--join" | "--min-silence") => {
                        let flag = flag.to_owned();
                        opts.join_sec = parse_f64_flag(&args, &mut i, &flag)?
                    }
                    "--min-speech" => {
                        opts.min_speech_sec = parse_f64_flag(&args, &mut i, "--min-speech")?
                    }
                    other => return Err(format!("unknown flag: {other}")),
                }
                i += 1;
            }

            let report = analyze_silences_file(&PathBuf::from(input), &opts)?;
            let out =
                serde_json::to_string(&report).map_err(|e| format!("json serialize error: {e}"))?;
            println!("{out}");
            Ok(())
        }
        "sfx" => {
            let name = args.get(1).ok_or_else(|| {
                "usage: ms-audio sfx <name> <output.wav> [--pitch 1.0]".to_string()
            })?;
            let output = args.get(2).ok_or_else(|| {
                "usage: ms-audio sfx <name> <output.wav> [--pitch 1.0]".to_string()
            })?;
            let mut pitch = 1.0f64;

            let mut i = 3usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--pitch" => pitch = parse_f64_flag(&args, &mut i, "--pitch")?,
                    other => return Err(format!("unknown flag: {other}")),
                }
                i += 1;
            }

            let rendered = render_sfx_pitched(name, pitch as f32)
                .ok_or_else(|| format!("unknown sfx name: {name}"))?;
            let out_path = PathBuf::from(output);
            write_sfx_wav(&out_path, &rendered.samples)?;
            let summary = json!({
                "ok": true,
                "name": name,
                "out": out_path.to_string_lossy(),
                "samples": rendered.samples.len(),
                "advance_sec": rendered.advance_sec,
                "pitch": pitch,
            });
            println!("{summary}");
            Ok(())
        }
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("unknown subcommand: {other}"))
        }
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("ms-audio error: {err}");
        process::exit(1);
    }
}
