//! Process supervisor for Node.js render workers and FFmpeg pipelines.

pub mod tts;

use ms_core::{new_id, RenderJob, RenderProfile, Scene, Video, VideoVersion};
use ms_db::Database;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::process::Command;
use tokio::sync::watch;
use tracing::{error, info};

/// A tool started from here. The program has no console: without this flag, Windows opens a black window for each voice.
pub(crate) fn quiet(tool: &str) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(tool);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    cmd
}

#[derive(Clone)]
pub struct RenderManager {
    data_dir: PathBuf,
    active_jobs: Arc<Mutex<HashMap<String, watch::Sender<bool>>>>,
}

impl RenderManager {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            active_jobs: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn cancel_job(&self, job_id: &str) -> bool {
        if let Ok(guard) = self.active_jobs.lock() {
            if let Some(tx) = guard.get(job_id) {
                let _ = tx.send(true);
                return true;
            }
        }
        false
    }

    pub fn spawn_render(
        &self,
        db: Database,
        job: RenderJob,
        video: Video,
        version: VideoVersion,
        scenes: Vec<Scene>,
    ) {
        let (tx, rx) = watch::channel(false);
        if let Ok(mut guard) = self.active_jobs.lock() {
            guard.insert(job.id.clone(), tx);
        }

        let manager = self.clone();
        tokio::spawn(async move {
            let job_id = job.id.clone();
            if let Err(err) = manager
                .execute_render(&db, &job, &video, &version, &scenes, rx)
                .await
            {
                error!(job_id = %job_id, error = %err, "Render job failed");
                let _ = db.update_job_status(&job_id, "failed", 0, Some(&err)).await;
            }
            if let Ok(mut guard) = manager.active_jobs.lock() {
                guard.remove(&job_id);
            }
        });
    }

    async fn execute_render(
        &self,
        db: &Database,
        job: &RenderJob,
        video: &Video,
        version: &VideoVersion,
        scenes: &[Scene],
        mut cancel_rx: watch::Receiver<bool>,
    ) -> Result<(), String> {
        let started = Instant::now();
        let profile = RenderProfile::parse_str(&job.profile);
        db.update_job_status(&job.id, "running", 5, None)
            .await
            .map_err(|e| e.to_string())?;

        let cache_dir = self.data_dir.join("cache").join("scenes");
        let render_dir = self
            .data_dir
            .join("renders")
            .join(&video.project_id)
            .join(&video.id);
        std::fs::create_dir_all(&cache_dir).map_err(|e| format!("create cache dir: {e}"))?;
        std::fs::create_dir_all(&render_dir).map_err(|e| format!("create render dir: {e}"))?;

        let effective_scenes: Vec<Scene> = if scenes.is_empty() {
            vec![Scene {
                id: "default".into(),
                video_id: video.id.clone(),
                order_index: 0,
                name: video.title.clone(),
                template_id: "hero-title".into(),
                duration_frames: video.fps * 2,
                config_json: "{}".into(),
                content_hash: "default".into(),
                updated_at: video.updated_at.clone(),
            }]
        } else {
            scenes.to_vec()
        };

        let scaled_w = even_dim(((video.width as f32) * profile.scale()).round() as i64);
        let scaled_h = even_dim(((video.height as f32) * profile.scale()).round() as i64);

        let mut segment_paths = Vec::with_capacity(effective_scenes.len());
        let total = effective_scenes.len() as i64;

        for (idx, scene) in effective_scenes.iter().enumerate() {
            if *cancel_rx.borrow() {
                let _ = db
                    .update_job_status(&job.id, "cancelled", 0, Some("cancelled by user"))
                    .await;
                return Ok(());
            }

            let scene_hash = compute_scene_hash(scene, video.fps, scaled_w, scaled_h, profile);
            let seg_path = cache_dir.join(format!("{scene_hash}.mp4"));

            if seg_path.exists() {
                info!(job_id = %job.id, scene = %scene.name, hash = %scene_hash, "Scene cache HIT");
            } else {
                info!(job_id = %job.id, scene = %scene.name, hash = %scene_hash, "Scene cache MISS - rendering");
                let used_artistique = try_render_scene_artistique(
                    scene,
                    video.fps,
                    scaled_w,
                    scaled_h,
                    profile,
                    &seg_path,
                    &mut cancel_rx,
                )
                .await?;
                if !used_artistique {
                    render_scene_ffmpeg(
                        scene,
                        video.fps,
                        scaled_w,
                        scaled_h,
                        profile,
                        &seg_path,
                        &mut cancel_rx,
                    )
                    .await?;
                }
            }

            segment_paths.push(seg_path);
            let pct = 10 + (((idx as i64 + 1) * 75) / total);
            let _ = db.update_job_status(&job.id, "running", pct, None).await;
        }

        if *cancel_rx.borrow() {
            let _ = db
                .update_job_status(&job.id, "cancelled", 0, Some("cancelled by user"))
                .await;
            return Ok(());
        }

        let output_name = format!(
            "v{}_{}_{}.mp4",
            version.version_number,
            new_id()[..8].to_lowercase(),
            profile.as_str()
        );
        let output_path = render_dir.join(output_name);

        concat_segments_ffmpeg(&segment_paths, &output_path, &mut cancel_rx).await?;

        let metadata =
            std::fs::metadata(&output_path).map_err(|e| format!("read output metadata: {e}"))?;
        let sha256 = hash_file_sha256(&output_path)?;
        let duration_ms = started.elapsed().as_millis() as i64;
        let total_frames: i64 = effective_scenes.iter().map(|s| s.duration_frames).sum();
        let avg_fps = if duration_ms > 0 {
            (total_frames as f64) / (duration_ms as f64 / 1000.0)
        } else {
            video.fps as f64
        };

        db.complete_render_job(
            &job.id,
            &version.id,
            profile.as_str(),
            &output_path.to_string_lossy(),
            metadata.len() as i64,
            duration_ms,
            avg_fps,
            0,
            &sha256,
        )
        .await
        .map_err(|e| e.to_string())?;

        info!(
            job_id = %job.id,
            output = %output_path.display(),
            bytes = metadata.len(),
            duration_ms = duration_ms,
            "Render job completed"
        );
        Ok(())
    }
}

pub fn compute_scene_hash(
    scene: &Scene,
    fps: i64,
    width: i64,
    height: i64,
    profile: RenderProfile,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(scene.template_id.as_bytes());
    hasher.update(scene.config_json.as_bytes());
    hasher.update(scene.duration_frames.to_le_bytes());
    hasher.update(fps.to_le_bytes());
    hasher.update(width.to_le_bytes());
    hasher.update(height.to_le_bytes());
    hasher.update(profile.as_str().as_bytes());
    hex::encode(hasher.finalize())
}

fn even_dim(v: i64) -> i64 {
    let clamped = v.max(64);
    if clamped % 2 == 0 {
        clamped
    } else {
        clamped + 1
    }
}

fn template_color(template_id: &str) -> &'static str {
    match template_id {
        "hero-title" => "0x090A0D",
        "feature-showcase" => "0x111827",
        "metrics-pulse" => "0x064E3B",
        "outro-cta" => "0x1E3A8A",
        _ => "0x0F172A",
    }
}

async fn try_render_scene_artistique(
    scene: &Scene,
    fps: i64,
    width: i64,
    height: i64,
    profile: RenderProfile,
    output: &Path,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<bool, String> {
    let script = PathBuf::from("scripts").join("render-artistique.mjs");
    if !script.exists() {
        return Ok(false);
    }
    let cfg: serde_json::Value =
        serde_json::from_str(&scene.config_json).unwrap_or_else(|_| serde_json::json!({}));
    let wants_artistique = cfg.get("voiceover").is_some()
        || cfg
            .get("renderer")
            .and_then(|v| v.as_str())
            .map(|r| r == "artistique")
            .unwrap_or(false);
    if !wants_artistique {
        return Ok(false);
    }

    let format = if height > width { "9:16" } else { "16:9" };
    let mut scene_obj = cfg.as_object().cloned().unwrap_or_default();
    scene_obj
        .entry("id".to_string())
        .or_insert_with(|| serde_json::Value::String(scene.id.clone()));
    scene_obj
        .entry("title".to_string())
        .or_insert_with(|| serde_json::Value::String(scene.name.clone()));
    scene_obj
        .entry("voiceover".to_string())
        .or_insert_with(|| serde_json::Value::String(scene.name.clone()));

    let spec = serde_json::json!({
        "$schema": "mde/v5",
        "id": format!("rust-bridge-{}", scene.id),
        "direction": {
            "format": format,
            "fps": fps,
            "syncMode": "voice",
            "captions": true
        },
        "scenes": [serde_json::Value::Object(scene_obj)]
    });

    let tmp_spec = output.with_extension("mde.json");
    std::fs::write(
        &tmp_spec,
        serde_json::to_string_pretty(&spec).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write temp mde spec: {e}"))?;

    let prof = match profile {
        RenderProfile::Draft => "draft",
        RenderProfile::Preview => "preview",
        RenderProfile::Production | RenderProfile::HighQuality => "production",
    };

    let child = quiet("node")
        .arg("--experimental-strip-types")
        .arg(&script)
        .arg("--spec")
        .arg(&tmp_spec)
        .arg("--out")
        .arg(output)
        .arg("--profile")
        .arg(prof)
        .arg("--concurrency")
        .arg("1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("spawn node artistique renderer: {e}"))?;

    // A failed drawing is an error: a plain colour card must never pass for the film.
    let result = tokio::select! {
        res = child.wait_with_output() => {
            let out = res.map_err(|e| format!("wait artistique renderer: {e}"))?;
            if out.status.success() && output.exists() {
                Ok(true)
            } else {
                let said = String::from_utf8_lossy(&out.stderr);
                let last: Vec<&str> = said.lines().rev().take(6).collect();
                Err(format!("scene {}: {}", scene.name, last.into_iter().rev().collect::<Vec<_>>().join(" | ")))
            }
        }
        _ = cancel_rx.changed() => Err("cancelled".into()),
    };
    let _ = std::fs::remove_file(&tmp_spec);
    result
}

async fn render_scene_ffmpeg(
    scene: &Scene,
    fps: i64,
    width: i64,
    height: i64,
    profile: RenderProfile,
    output: &Path,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<(), String> {
    let duration_secs = (scene.duration_frames as f64 / fps as f64).max(0.5);
    let bg = template_color(&scene.template_id);
    let lavfi = format!("color=c={bg}:s={width}x{height}:r={fps}:d={duration_secs:.3}");

    let mut child = quiet("ffmpeg")
        .args([
            "-y",
            "-f",
            "lavfi",
            "-i",
            &lavfi,
            "-c:v",
            "libx264",
            "-preset",
            profile.preset(),
            "-crf",
            profile.crf(),
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(output)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn ffmpeg scene render: {e}"))?;

    tokio::select! {
        res = child.wait() => {
            let status = res.map_err(|e| format!("wait ffmpeg: {e}"))?;
            if !status.success() {
                return Err(format!("ffmpeg scene render failed with status: {status}"));
            }
            Ok(())
        }
        _ = cancel_rx.changed() => {
            let _ = child.kill().await;
            Err("cancelled".into())
        }
    }
}

fn resolve_ffmpeg_bin() -> String {
    if let Ok(env_path) = std::env::var("MDE_FFMPEG") {
        let p = Path::new(&env_path);
        if p.is_file() {
            return env_path;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for rel in [
                "outils/ffmpeg/bin/ffmpeg.exe",
                "outils/ffmpeg/bin/ffmpeg",
                "ffmpeg.exe",
                "ffmpeg",
            ] {
                let candidate = dir.join(rel);
                if candidate.is_file() {
                    return candidate.to_string_lossy().into_owned();
                }
            }
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let candidate =
            Path::new(&local).join("Programs/MotionStudio/outils/ffmpeg/bin/ffmpeg.exe");
        if candidate.is_file() {
            return candidate.to_string_lossy().into_owned();
        }
    }
    "ffmpeg".into()
}

async fn concat_segments_ffmpeg(
    segments: &[PathBuf],
    output: &Path,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<(), String> {
    if segments.len() == 1 {
        std::fs::copy(&segments[0], output).map_err(|e| format!("copy single segment: {e}"))?;
        return Ok(());
    }

    let list_path = output.with_extension("concat.txt");
    let mut list_content = String::new();
    for seg in segments {
        let abs = seg
            .canonicalize()
            .unwrap_or_else(|_| seg.clone())
            .to_string_lossy()
            .replace('\\', "/");
        let clean = abs.trim_start_matches("//?/");
        let escaped = clean.replace('\'', "'\\''");
        list_content.push_str(&format!("file '{escaped}'\n"));
    }
    std::fs::write(&list_path, &list_content).map_err(|e| format!("write concat list: {e}"))?;

    let ffmpeg = resolve_ffmpeg_bin();
    let mut child = quiet(&ffmpeg)
        .args(["-y", "-f", "concat", "-safe", "0", "-i"])
        .arg(&list_path)
        .args(["-c", "copy", "-movflags", "+faststart"])
        .arg(output)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn ffmpeg concat: {e}"))?;

    let result = tokio::select! {
        res = child.wait() => {
            let status = res.map_err(|e| format!("wait ffmpeg concat: {e}"))?;
            if !status.success() {
                Err(format!("ffmpeg concat failed with status: {status}"))
            } else {
                Ok(())
            }
        }
        _ = cancel_rx.changed() => {
            let _ = child.kill().await;
            Err("cancelled".into())
        }
    };

    let _ = std::fs::remove_file(&list_path);
    result
}

fn hash_file_sha256(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| format!("open output for sha256: {e}"))?;
    let mut reader = std::io::BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("read output for sha256: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_hash_is_deterministic_and_sensitive() {
        let s = Scene {
            id: "1".into(),
            video_id: "v1".into(),
            order_index: 0,
            name: "Intro".into(),
            template_id: "hero-title".into(),
            duration_frames: 60,
            config_json: r#"{"title":"Motion Studio"}"#.into(),
            content_hash: "x".into(),
            updated_at: "2026-01-01".into(),
        };
        let h1 = compute_scene_hash(&s, 30, 960, 540, RenderProfile::Draft);
        let h2 = compute_scene_hash(&s, 30, 960, 540, RenderProfile::Draft);
        let h3 = compute_scene_hash(&s, 30, 1920, 1080, RenderProfile::Production);
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }
}
