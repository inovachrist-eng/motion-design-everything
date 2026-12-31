//! CLI for `ms-2d`:
//!   ms-2d --scene <scene.json> --out <out.png|out.mp4|out.mov|rien> [--duree 10] [--fps 60] [--width 1920] [--height 1080] [--t 0]
//!   ms-2d --stdin --out <out.mp4|out.mov|rien> [--fps 30] [--width 1920] [--height 1080]
use ms_2d::{Renderer2D, Scene2D};
use serde_json::json;
use std::io::{BufRead, Write};
use std::process::{Command, Stdio};
use std::time::Instant;

fn pct(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn spawn_ffmpeg(
    out: &str,
    width: u32,
    height: u32,
    fps: f32,
) -> Result<std::process::Child, String> {
    let lower = out.to_ascii_lowercase();
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-v",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-s",
        &format!("{width}x{height}"),
        "-r",
        &fps.to_string(),
        "-i",
        "-",
    ]);
    if lower.ends_with(".mov") {
        cmd.args(["-c:v", "png", "-pix_fmt", "rgba", out]);
    } else {
        cmd.args([
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-preset", "fast", "-crf", "19", out,
        ]);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start ffmpeg: {e}"))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let val = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let num = |flag: &str, def: f32| -> Result<f32, String> {
        val(flag).map_or(Ok(def), |v| {
            v.parse::<f32>()
                .map_err(|_| format!("{flag} expects a number, got '{v}'"))
        })
    };

    let out = val("--out").ok_or("missing --out <out.png|out.mp4|out.mov|rien>")?;
    let duree = num("--duree", 10.0)?;
    let fps = num("--fps", 60.0)?;
    let t_single = num("--t", 0.0)?;
    let mut width = val("--width")
        .map(|w| {
            w.parse::<u32>()
                .map_err(|_| format!("invalid --width '{w}'"))
        })
        .transpose()?
        .unwrap_or(1920);
    let mut height = val("--height")
        .map(|h| {
            h.parse::<u32>()
                .map_err(|_| format!("invalid --height '{h}'"))
        })
        .transpose()?
        .unwrap_or(1080);

    let mut samples_ms = Vec::new();
    let t_start = Instant::now();
    let lower = out.to_ascii_lowercase();

    if has("--stdin") {
        let mut renderer = Renderer2D::new(width, height);
        let stdin_in = std::io::stdin();
        let mut ff_child = if lower.ends_with(".mp4") || lower.ends_with(".mov") {
            Some(spawn_ffmpeg(&out, width, height, fps)?)
        } else if out == "rien" {
            None
        } else {
            return Err(format!(
                "unsupported --out '{out}' for --stdin: expected .mp4, .mov, or rien"
            ));
        };
        let mut ff_stdin = ff_child.as_mut().and_then(|c| c.stdin.take());

        for (i, line) in stdin_in.lock().lines().enumerate() {
            let line = line.map_err(|e| format!("stdin read failed at line {i}: {e}"))?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let mut scene: Scene2D = serde_json::from_str(trimmed)
                .map_err(|e| format!("invalid NDJSON scene at frame {i}: {e}"))?;
            scene.width = width;
            scene.height = height;
            let f0 = Instant::now();
            let rgba = renderer.render_scene(&scene, i as f32 / fps);
            samples_ms.push(f0.elapsed().as_secs_f64() * 1000.0);
            if let Some(ref mut w) = ff_stdin {
                w.write_all(&rgba)
                    .map_err(|e| format!("failed writing frame {i} to ffmpeg: {e}"))?;
            } else {
                std::hint::black_box(&rgba);
            }
        }
        drop(ff_stdin);
        if let Some(child) = ff_child {
            let output = child
                .wait_with_output()
                .map_err(|e| format!("ffmpeg wait failed: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "ffmpeg failed ({}): {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        }
    } else {
        let scene_path = val("--scene").ok_or("missing --scene <scene.json> (or pass --stdin)")?;
        let raw = std::fs::read_to_string(&scene_path)
            .map_err(|e| format!("failed to read {scene_path}: {e}"))?;
        let mut scene: Scene2D = serde_json::from_str(&raw)
            .map_err(|e| format!("invalid scene JSON {scene_path}: {e}"))?;
        if val("--width").is_some() {
            scene.width = width;
        } else if scene.width > 0 {
            width = scene.width;
        } else {
            scene.width = width;
        }
        if val("--height").is_some() {
            scene.height = height;
        } else if scene.height > 0 {
            height = scene.height;
        } else {
            scene.height = height;
        }

        let mut renderer = Renderer2D::new(width, height);
        if lower.ends_with(".png") {
            let f0 = Instant::now();
            let rgba = renderer.render_scene(&scene, t_single);
            samples_ms.push(f0.elapsed().as_secs_f64() * 1000.0);
            let img = image::RgbaImage::from_raw(width, height, rgba)
                .ok_or("rendered RGBA buffer size mismatch")?;
            img.save(&out)
                .map_err(|e| format!("failed to save PNG {out}: {e}"))?;
        } else if lower.ends_with(".mp4") || lower.ends_with(".mov") {
            let mut child = spawn_ffmpeg(&out, width, height, fps)?;
            let mut stdin = child.stdin.take().ok_or("failed to open ffmpeg stdin")?;
            let frames = (duree * fps).round().max(1.0) as usize;
            for i in 0..frames {
                let f0 = Instant::now();
                let rgba = renderer.render_scene(&scene, i as f32 / fps);
                samples_ms.push(f0.elapsed().as_secs_f64() * 1000.0);
                stdin
                    .write_all(&rgba)
                    .map_err(|e| format!("failed writing frame {i} to ffmpeg: {e}"))?;
            }
            drop(stdin);
            let output = child
                .wait_with_output()
                .map_err(|e| format!("ffmpeg wait failed: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "ffmpeg failed ({}): {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        } else if out == "rien" {
            let frames = (duree * fps).round().max(1.0) as usize;
            for i in 0..frames {
                let f0 = Instant::now();
                let rgba = renderer.render_scene(&scene, i as f32 / fps);
                std::hint::black_box(&rgba);
                samples_ms.push(f0.elapsed().as_secs_f64() * 1000.0);
            }
        } else {
            return Err(format!(
                "unsupported --out '{out}': expected .png, .mp4, .mov, or rien"
            ));
        }
    }

    let total_ms = t_start.elapsed().as_secs_f64() * 1000.0;
    let mut sorted = samples_ms.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let avg_ms = if sorted.is_empty() {
        0.0
    } else {
        sorted.iter().sum::<f64>() / sorted.len() as f64
    };
    let telemetry = json!({
        "images": samples_ms.len(),
        "total_ms": total_ms,
        "avg_ms": avg_ms,
        "p50_ms": pct(&sorted, 0.50),
        "p95_ms": pct(&sorted, 0.95),
        "p99_ms": pct(&sorted, 0.99),
        "max_ms": sorted.last().copied().unwrap_or(0.0),
    });
    println!("{telemetry}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ms-2d : {e}");
        std::process::exit(1);
    }
}
