//! Screen/camera capture session management, FFmpeg device parsing, media clip import,
//! crash recovery for interrupted takes, and creator onboarding profile persistence.

use ms_core::{new_id, now_utc_iso, CoreError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Raw MKV filename for camera (video + optional mic) capture inside a take directory.
pub const TAKE_CAMERA_FILE: &str = "prise-camera.mkv";
/// Raw MKV filename for screen capture inside a take directory.
pub const TAKE_SCREEN_FILE: &str = "prise-ecran.mkv";
/// Filename used to persist the creator onboarding profile inside the app data directory.
pub const CREATOR_PROFILE_FILE: &str = "creator-profile.json";
/// Filename used to persist cursor samples alongside an interrupted or completed take.
pub const CURSOR_TRACK_FILE: &str = "cursor-track.json";

/// Media kind of an imported clip or project asset.
pub const KIND_VIDEO: &str = "video";
pub const KIND_AUDIO: &str = "audio";
pub const KIND_IMAGE: &str = "image";

/// What sources a capture session records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureKind {
    Camera,
    Screen,
    CameraAndScreen,
    AudioOnly,
}

impl CaptureKind {
    pub fn includes_camera(self) -> bool {
        matches!(self, Self::Camera | Self::CameraAndScreen)
    }

    pub fn includes_screen(self) -> bool {
        matches!(self, Self::Screen | Self::CameraAndScreen)
    }

    pub fn includes_audio(self) -> bool {
        matches!(self, Self::Camera | Self::CameraAndScreen | Self::AudioOnly)
    }
}

/// Hardware device kind reported by FFmpeg or OS enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureDeviceKind {
    Video,
    Audio,
}

/// A selectable camera or microphone device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureDevice {
    pub id: String,
    pub name: String,
    pub kind: CaptureDeviceKind,
}

/// A single normalized cursor position sampled during a screen capture take.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CursorSample {
    /// Elapsed recording time in seconds (excluding pauses).
    pub t_sec: f64,
    /// Horizontal position normalized and clamped in `[0.0, 1.0]`.
    pub x: f32,
    /// Vertical position normalized and clamped in `[0.0, 1.0]`.
    pub y: f32,
}

/// Lifecycle state of a capture session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureState {
    Idle,
    Preparing,
    Recording,
    Paused,
    Finalizing,
    Completed,
    Recovered,
}

/// Summary of an interrupted take recovered from disk after a crash or power loss.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveredTake {
    pub take_dir: PathBuf,
    pub camera_file: Option<PathBuf>,
    pub screen_file: Option<PathBuf>,
    pub cursor_file: Option<PathBuf>,
    pub camera_bytes: u64,
    pub screen_bytes: u64,
}

/// An in-memory capture session with a pause-aware monotonic clock and normalized cursor tracking.
#[derive(Debug, Clone)]
pub struct CaptureSession {
    pub id: String,
    pub kind: CaptureKind,
    pub state: CaptureState,
    pub take_dir: PathBuf,
    pub camera_device: Option<CaptureDevice>,
    pub audio_device: Option<CaptureDevice>,
    pub screen_source: Option<String>,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub cursor: Vec<CursorSample>,
    started_at: Option<Instant>,
    paused_at: Option<Instant>,
    paused_total: Duration,
    frozen_elapsed: Duration,
}

impl CaptureSession {
    /// Create a new idle capture session targeting `take_dir`.
    pub fn new(kind: CaptureKind, take_dir: PathBuf) -> Self {
        Self {
            id: new_id(),
            kind,
            state: CaptureState::Idle,
            take_dir,
            camera_device: None,
            audio_device: None,
            screen_source: None,
            width: 1920,
            height: 1080,
            fps: 30,
            cursor: Vec::new(),
            started_at: None,
            paused_at: None,
            paused_total: Duration::ZERO,
            frozen_elapsed: Duration::ZERO,
        }
    }

    /// Safe path to `prise-camera.mkv` inside the take directory.
    pub fn camera_output_path(&self) -> PathBuf {
        self.take_dir.join(TAKE_CAMERA_FILE)
    }

    /// Safe path to `prise-ecran.mkv` inside the take directory.
    pub fn screen_output_path(&self) -> PathBuf {
        self.take_dir.join(TAKE_SCREEN_FILE)
    }

    /// Safe path to `cursor-track.json` inside the take directory.
    pub fn cursor_output_path(&self) -> PathBuf {
        self.take_dir.join(CURSOR_TRACK_FILE)
    }

    /// Transition session to `Preparing` and ensure the take directory exists on disk.
    pub fn prepare(&mut self) -> Result<(), CoreError> {
        if !matches!(
            self.state,
            CaptureState::Idle | CaptureState::Completed | CaptureState::Recovered
        ) {
            return Err(CoreError::Validation(format!(
                "cannot prepare capture from state {:?}",
                self.state
            )));
        }
        std::fs::create_dir_all(&self.take_dir)
            .map_err(|e| CoreError::Internal(format!("create take dir: {e}")))?;
        self.cursor.clear();
        self.started_at = None;
        self.paused_at = None;
        self.paused_total = Duration::ZERO;
        self.frozen_elapsed = Duration::ZERO;
        self.state = CaptureState::Preparing;
        Ok(())
    }

    /// Start the monotonic clock and enter `Recording`.
    pub fn start(&mut self) -> Result<(), CoreError> {
        if self.state != CaptureState::Preparing && self.state != CaptureState::Idle {
            return Err(CoreError::Validation(format!(
                "cannot start capture from state {:?}",
                self.state
            )));
        }
        if self.state == CaptureState::Idle {
            std::fs::create_dir_all(&self.take_dir)
                .map_err(|e| CoreError::Internal(format!("create take dir: {e}")))?;
        }
        self.started_at = Some(Instant::now());
        self.paused_at = None;
        self.paused_total = Duration::ZERO;
        self.frozen_elapsed = Duration::ZERO;
        self.state = CaptureState::Recording;
        Ok(())
    }

    /// Pause recording without losing accumulated active time.
    pub fn pause(&mut self) -> bool {
        if self.state != CaptureState::Recording {
            return false;
        }
        self.paused_at = Some(Instant::now());
        self.state = CaptureState::Paused;
        true
    }

    /// Resume recording; the paused duration is excluded from `elapsed_sec()`.
    pub fn resume(&mut self) -> bool {
        if self.state != CaptureState::Paused {
            return false;
        }
        if let Some(p) = self.paused_at.take() {
            self.paused_total += p.elapsed();
        }
        self.state = CaptureState::Recording;
        true
    }

    /// Toggle between `Recording` and `Paused`. Returns `true` if now paused.
    pub fn toggle_pause(&mut self) -> bool {
        match self.state {
            CaptureState::Recording => {
                self.pause();
                true
            }
            CaptureState::Paused => {
                self.resume();
                false
            }
            _ => false,
        }
    }

    /// Enter `Finalizing` and freeze the active duration.
    pub fn begin_finalize(&mut self) -> Result<(), CoreError> {
        if !matches!(self.state, CaptureState::Recording | CaptureState::Paused) {
            return Err(CoreError::Validation(format!(
                "cannot finalize capture from state {:?}",
                self.state
            )));
        }
        if let Some(p) = self.paused_at.take() {
            self.paused_total += p.elapsed();
        }
        if let Some(start) = self.started_at {
            self.frozen_elapsed = start.elapsed().saturating_sub(self.paused_total);
        }
        self.state = CaptureState::Finalizing;
        Ok(())
    }

    /// Mark the session as `Completed` and persist cursor samples if any were recorded.
    pub fn complete(&mut self) -> Result<(), CoreError> {
        if self.state == CaptureState::Recording || self.state == CaptureState::Paused {
            self.begin_finalize()?;
        }
        if self.state != CaptureState::Finalizing {
            return Err(CoreError::Validation(format!(
                "cannot complete capture from state {:?}",
                self.state
            )));
        }
        if !self.cursor.is_empty() {
            self.save_cursor_track()?;
        }
        self.state = CaptureState::Completed;
        Ok(())
    }

    /// Active recording duration in seconds, strictly excluding paused intervals.
    pub fn elapsed_sec(&self) -> f64 {
        match self.state {
            CaptureState::Idle | CaptureState::Preparing => 0.0,
            CaptureState::Recording => self
                .started_at
                .map(|s| s.elapsed().saturating_sub(self.paused_total).as_secs_f64())
                .unwrap_or(0.0),
            CaptureState::Paused => match (self.started_at, self.paused_at) {
                (Some(s), Some(p)) => p
                    .saturating_duration_since(s)
                    .saturating_sub(self.paused_total)
                    .as_secs_f64(),
                _ => self.frozen_elapsed.as_secs_f64(),
            },
            CaptureState::Finalizing | CaptureState::Completed | CaptureState::Recovered => {
                self.frozen_elapsed.as_secs_f64()
            }
        }
    }

    /// Record a normalized cursor sample while actively recording.
    /// Coordinates are clamped to `[0.0, 1.0]`. Samples while paused or idle are ignored.
    pub fn record_cursor(&mut self, x: f32, y: f32) -> bool {
        if self.state != CaptureState::Recording {
            return false;
        }
        let clamp_coord = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let t_sec = (self.elapsed_sec() * 100.0).round() / 100.0;
        let sample = CursorSample {
            t_sec,
            x: (clamp_coord(x) * 10_000.0).round() / 10_000.0,
            y: (clamp_coord(y) * 10_000.0).round() / 10_000.0,
        };
        self.cursor.push(sample);
        true
    }

    /// Write the cursor track JSON atomically into the take directory.
    pub fn save_cursor_track(&self) -> Result<PathBuf, CoreError> {
        let dest = self.cursor_output_path();
        write_json_atomic(&dest, &self.cursor)?;
        Ok(dest)
    }

    /// Build platform-appropriate FFmpeg arguments for capturing this session.
    pub fn ffmpeg_capture_args(&self, target_os: &str) -> Vec<String> {
        ffmpeg_capture_args(
            target_os,
            self.kind,
            self.camera_device.as_ref().map(|d| d.id.as_str()),
            self.audio_device.as_ref().map(|d| d.id.as_str()),
            self.screen_source.as_deref(),
            self.width,
            self.height,
            self.fps,
            &self.take_dir,
        )
    }
}

/// Generate real FFmpeg CLI capture arguments tailored for the given OS (`windows`, `macos`, `linux`).
#[allow(clippy::too_many_arguments)]
pub fn ffmpeg_capture_args(
    target_os: &str,
    kind: CaptureKind,
    camera_device: Option<&str>,
    audio_device: Option<&str>,
    screen_source: Option<&str>,
    width: u32,
    height: u32,
    fps: u32,
    take_dir: &Path,
) -> Vec<String> {
    let os = target_os.to_ascii_lowercase();
    let fps_s = fps.clamp(1, 120).to_string();
    let size_s = format!("{}x{}", width.max(16), height.max(16));
    let mut args = vec!["-y".to_string(), "-hide_banner".to_string()];

    let cam_out = take_dir.join(TAKE_CAMERA_FILE);
    let scr_out = take_dir.join(TAKE_SCREEN_FILE);

    if kind.includes_screen() {
        match os.as_str() {
            "windows" => {
                args.extend([
                    "-f".into(),
                    "gdigrab".into(),
                    "-framerate".into(),
                    fps_s.clone(),
                    "-video_size".into(),
                    size_s.clone(),
                    "-i".into(),
                    screen_source.unwrap_or("desktop").into(),
                ]);
            }
            "macos" => {
                args.extend([
                    "-f".into(),
                    "avfoundation".into(),
                    "-framerate".into(),
                    fps_s.clone(),
                    "-i".into(),
                    screen_source.unwrap_or("1:none").into(),
                ]);
            }
            _ => {
                args.extend([
                    "-f".into(),
                    "x11grab".into(),
                    "-framerate".into(),
                    fps_s.clone(),
                    "-video_size".into(),
                    size_s.clone(),
                    "-i".into(),
                    screen_source.unwrap_or(":0.0").into(),
                ]);
            }
        }
    }

    if kind.includes_camera() || kind.includes_audio() {
        match os.as_str() {
            "windows" => {
                let spec = match (
                    kind.includes_camera().then_some(camera_device).flatten(),
                    kind.includes_audio().then_some(audio_device).flatten(),
                ) {
                    (Some(v), Some(a)) => format!("video={v}:audio={a}"),
                    (Some(v), None) => format!("video={v}"),
                    (None, Some(a)) => format!("audio={a}"),
                    (None, None) if kind.includes_camera() => "video=default".into(),
                    (None, None) => "audio=default".into(),
                };
                args.extend(["-f".into(), "dshow".into()]);
                if kind.includes_camera() {
                    args.extend([
                        "-framerate".into(),
                        fps_s.clone(),
                        "-video_size".into(),
                        size_s,
                    ]);
                }
                args.extend(["-i".into(), spec]);
            }
            "macos" => {
                let v = if kind.includes_camera() {
                    camera_device.unwrap_or("0")
                } else {
                    "none"
                };
                let a = if kind.includes_audio() {
                    audio_device.unwrap_or("0")
                } else {
                    "none"
                };
                args.extend(["-f".into(), "avfoundation".into()]);
                if kind.includes_camera() {
                    args.extend(["-framerate".into(), fps_s.clone()]);
                }
                args.extend(["-i".into(), format!("{v}:{a}")]);
            }
            _ => {
                if kind.includes_camera() {
                    args.extend([
                        "-f".into(),
                        "v4l2".into(),
                        "-framerate".into(),
                        fps_s.clone(),
                        "-video_size".into(),
                        size_s,
                        "-i".into(),
                        camera_device.unwrap_or("/dev/video0").into(),
                    ]);
                }
                if kind.includes_audio() {
                    args.extend([
                        "-f".into(),
                        "pulse".into(),
                        "-i".into(),
                        audio_device.unwrap_or("default").into(),
                    ]);
                }
            }
        }
    }

    // Outputs: separate Matroska files so a crash never loses either stream.
    let mut input_idx = 0usize;
    if kind.includes_screen() {
        args.extend([
            "-map".into(),
            format!("{input_idx}:v"),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "ultrafast".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            scr_out.to_string_lossy().into_owned(),
        ]);
        input_idx += 1;
    }

    if kind.includes_camera() || kind.includes_audio() {
        args.extend(["-map".into(), input_idx.to_string()]);
        if os == "linux" && kind.includes_camera() && kind.includes_audio() {
            args.extend(["-map".into(), (input_idx + 1).to_string()]);
        }
        if kind.includes_camera() {
            args.extend([
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "ultrafast".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
            ]);
        }
        if kind.includes_audio() {
            args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]);
        }
        args.push(cam_out.to_string_lossy().into_owned());
    }

    args
}

/// Parse device listings emitted by `ffmpeg -list_devices true -f dshow|avfoundation -i dummy`.
pub fn parse_ffmpeg_devices(output: &str) -> Vec<CaptureDevice> {
    let mut devices = Vec::new();
    let mut section: Option<CaptureDeviceKind> = None;

    for raw in output.lines() {
        let line = raw.trim();
        let lower = line.to_ascii_lowercase();

        // avfoundation headers
        if lower.contains("avfoundation video devices") {
            section = Some(CaptureDeviceKind::Video);
            continue;
        }
        if lower.contains("avfoundation audio devices") {
            section = Some(CaptureDeviceKind::Audio);
            continue;
        }
        // dshow legacy headers
        if lower.contains("directshow video devices") {
            section = Some(CaptureDeviceKind::Video);
            continue;
        }
        if lower.contains("directshow audio devices") {
            section = Some(CaptureDeviceKind::Audio);
            continue;
        }
        if lower.contains("alternative name") {
            continue;
        }

        // Modern dshow lines: `[dshow @ ...] "Logitech BRIO" (video)` or `(audio)`
        if let Some(first_q) = line.find('"') {
            if let Some(end_rel) = line[first_q + 1..].find('"') {
                let name = line[first_q + 1..first_q + 1 + end_rel].trim();
                let tail = line[first_q + 1 + end_rel + 1..].to_ascii_lowercase();
                let kind = if tail.contains("(video)") {
                    Some(CaptureDeviceKind::Video)
                } else if tail.contains("(audio)") {
                    Some(CaptureDeviceKind::Audio)
                } else {
                    section
                };
                if let Some(kind) = kind {
                    if !name.is_empty() && !tail.contains("(none)") {
                        devices.push(CaptureDevice {
                            id: name.to_string(),
                            name: name.to_string(),
                            kind,
                        });
                    }
                }
                continue;
            }
        }

        // avfoundation lines: `[AVFoundation indev @ ...] [0] FaceTime HD Camera`
        if let Some(kind) = section {
            if let Some(idx) = parse_bracket_device(line) {
                devices.push(CaptureDevice {
                    id: idx.0,
                    name: idx.1,
                    kind,
                });
            }
        }
    }

    devices
}

fn parse_bracket_device(line: &str) -> Option<(String, String)> {
    // Skip the leading `[AVFoundation ...]` tag and find `[<index>] <name>`.
    let after_prefix = line.split_once(']')?.1;
    let open = after_prefix.find('[')?;
    let rest = &after_prefix[open + 1..];
    let close = rest.find(']')?;
    let id = rest[..close].trim();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let name = rest[close + 1..].trim();
    if name.is_empty() {
        return None;
    }
    Some((id.to_string(), name.to_string()))
}

/// Inspect a take directory for non-empty raw MKV files left behind by an interrupted session.
pub fn recover_interrupted_take(take_dir: &Path) -> Option<RecoveredTake> {
    if !take_dir.is_dir() {
        return None;
    }
    let non_empty = |p: &Path| -> Option<u64> {
        let len = std::fs::metadata(p).ok()?.len();
        (len > 0).then_some(len)
    };

    let cam_path = take_dir.join(TAKE_CAMERA_FILE);
    let scr_path = take_dir.join(TAKE_SCREEN_FILE);
    let cur_path = take_dir.join(CURSOR_TRACK_FILE);

    let camera_bytes = non_empty(&cam_path).unwrap_or(0);
    let screen_bytes = non_empty(&scr_path).unwrap_or(0);
    if camera_bytes == 0 && screen_bytes == 0 {
        return None;
    }

    Some(RecoveredTake {
        take_dir: take_dir.to_path_buf(),
        camera_file: (camera_bytes > 0).then_some(cam_path),
        screen_file: (screen_bytes > 0).then_some(scr_path),
        cursor_file: non_empty(&cur_path).map(|_| cur_path),
        camera_bytes,
        screen_bytes,
    })
}

/// Metadata for an imported or discovered media clip inside a project's `medias/` folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub kind: String,
    pub filename: String,
    pub rel_path: String,
    pub path: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
    pub has_video: bool,
    pub has_audio: bool,
    pub source_kind: String,
    pub created_at: String,
}

/// Detect media kind (`video`, `audio`, `image`) from a file extension.
pub fn detect_media_kind(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "mov" | "mkv" | "webm" | "m4v" | "avi" | "mts" => Some(KIND_VIDEO),
        "mp3" | "wav" | "m4a" | "aac" | "ogg" | "flac" | "opus" => Some(KIND_AUDIO),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => Some(KIND_IMAGE),
        _ => None,
    }
}

/// Compute lowercase hexadecimal SHA-256 of a file using streaming reads.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Copy an external clip into `<project_dir>/medias/` using [`crate::library::bring`],
/// compute its SHA-256, detect its media kind, and return a [`MediaItem`].
pub fn import_clip_into_project(
    project_dir: &Path,
    source_path: &Path,
) -> Result<MediaItem, CoreError> {
    if !source_path.is_file() {
        return Err(CoreError::Validation(format!(
            "source file does not exist: {}",
            source_path.display()
        )));
    }
    let kind = detect_media_kind(source_path).ok_or_else(|| {
        CoreError::Validation(format!(
            "unsupported media extension: {}",
            source_path.display()
        ))
    })?;

    let copied = crate::library::bring(project_dir, source_path)
        .map_err(|e| CoreError::Internal(format!("copy clip into project: {e}")))?;
    let sha256 = sha256_file(&copied)
        .map_err(|e| CoreError::Internal(format!("hash imported clip: {e}")))?;
    let size_bytes = std::fs::metadata(&copied)
        .map_err(|e| CoreError::Internal(format!("stat imported clip: {e}")))?
        .len();
    let filename = copied
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let rel_path = copied
        .strip_prefix(project_dir)
        .unwrap_or(&copied)
        .to_string_lossy()
        .replace('\\', "/");

    Ok(MediaItem {
        id: new_id(),
        kind: kind.to_string(),
        filename,
        rel_path,
        path: copied,
        sha256,
        size_bytes,
        has_video: kind == KIND_VIDEO,
        has_audio: matches!(kind, KIND_VIDEO | KIND_AUDIO),
        source_kind: "import".to_string(),
        created_at: now_utc_iso(),
    })
}

/// Scan `<project_dir>/medias/` for supported video, audio, and image clips.
pub fn scan_project_media(project_dir: &Path) -> Vec<MediaItem> {
    let media_dir = project_dir.join("medias");
    if !media_dir.is_dir() {
        return Vec::new();
    }
    let mut items = Vec::new();
    collect_media(&media_dir, project_dir, &mut items);
    items.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    items
}

fn collect_media(dir: &Path, project_dir: &Path, out: &mut Vec<MediaItem>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_media(&path, project_dir, out);
            continue;
        }
        let Some(kind) = detect_media_kind(&path) else {
            continue;
        };
        let Ok(meta) = path.metadata() else {
            continue;
        };
        let Ok(sha256) = sha256_file(&path) else {
            continue;
        };
        let filename = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let rel_path = path
            .strip_prefix(project_dir)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        out.push(MediaItem {
            id: crate::library::id_of(&path),
            kind: kind.to_string(),
            filename,
            rel_path,
            path,
            sha256,
            size_bytes: meta.len(),
            has_video: kind == KIND_VIDEO,
            has_audio: matches!(kind, KIND_VIDEO | KIND_AUDIO),
            source_kind: "scan".to_string(),
            created_at: now_utc_iso(),
        });
    }
}

/// Creator onboarding profile (adapted from `aqui-studio/src/ui/bienvenue.js`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatorProfile {
    pub name: String,
    pub handle: String,
    pub topics: Vec<String>,
    pub activity: String,
    pub default_style: String,
    pub onboarded: bool,
}

impl CreatorProfile {
    /// Load `creator-profile.json` from `data_dir`. Returns `Default` if missing or unreadable.
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(CREATOR_PROFILE_FILE);
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Persist `creator-profile.json` atomically inside `data_dir`.
    pub fn save(&self, data_dir: &Path) -> Result<PathBuf, CoreError> {
        let path = data_dir.join(CREATOR_PROFILE_FILE);
        write_json_atomic(&path, self)?;
        Ok(path)
    }

    /// Normalized handle starting with `@` when non-empty.
    pub fn formatted_handle(&self) -> String {
        let trimmed = self.handle.trim().trim_start_matches('@');
        if trimmed.is_empty() {
            String::new()
        } else {
            format!("@{trimmed}")
        }
    }
}

fn write_json_atomic<T: Serialize>(dest: &Path, value: &T) -> Result<(), CoreError> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| CoreError::Internal(format!("create parent dir: {e}")))?;
    }
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|e| CoreError::Internal(format!("serialize json: {e}")))?;
    let tmp = dest.with_extension(format!("tmp-{}", new_id()));
    std::fs::write(&tmp, bytes)
        .map_err(|e| CoreError::Internal(format!("write temp file: {e}")))?;
    if dest.exists() {
        let _ = std::fs::remove_file(dest);
    }
    std::fs::rename(&tmp, dest)
        .map_err(|e| CoreError::Internal(format!("rename temp file: {e}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("ms-capture-{tag}-{}", new_id()))
    }

    #[test]
    fn clock_excludes_pause_and_clamps_cursor() {
        let dir = temp_dir("clock");
        let mut session = CaptureSession::new(CaptureKind::CameraAndScreen, dir.clone());
        assert_eq!(session.state, CaptureState::Idle);
        assert_eq!(session.elapsed_sec(), 0.0);

        session.prepare().unwrap();
        assert_eq!(session.state, CaptureState::Preparing);
        session.start().unwrap();
        assert_eq!(session.state, CaptureState::Recording);

        std::thread::sleep(Duration::from_millis(60));
        assert!(session.record_cursor(-0.5, 1.8));
        assert!(session.record_cursor(f32::NAN, 0.42));
        let last = session.cursor.last().unwrap();
        assert_eq!(last.x, 0.0);
        assert_eq!(last.y, 0.42);
        assert_eq!(session.cursor[0].x, 0.0);
        assert_eq!(session.cursor[0].y, 1.0);

        let before_pause = session.elapsed_sec();
        assert!(session.pause());
        assert_eq!(session.state, CaptureState::Paused);
        // Cursor samples during pause are ignored.
        assert!(!session.record_cursor(0.5, 0.5));
        std::thread::sleep(Duration::from_millis(80));
        let during_pause = session.elapsed_sec();
        assert!(
            (during_pause - before_pause).abs() < 0.03,
            "elapsed changed while paused: {before_pause} vs {during_pause}"
        );

        assert!(session.resume());
        std::thread::sleep(Duration::from_millis(40));
        let after_resume = session.elapsed_sec();
        assert!(after_resume >= before_pause);
        assert!(
            after_resume - before_pause < 0.12,
            "paused time should be excluded: delta={}",
            after_resume - before_pause
        );

        session.complete().unwrap();
        assert_eq!(session.state, CaptureState::Completed);
        assert!(session.cursor_output_path().is_file());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn ffmpeg_args_per_os_and_safe_paths() {
        let dir = Path::new("C:/takes/t1");
        let win = ffmpeg_capture_args(
            "windows",
            CaptureKind::CameraAndScreen,
            Some("Integrated Camera"),
            Some("Microphone"),
            Some("desktop"),
            1920,
            1080,
            30,
            dir,
        );
        assert!(win.contains(&"gdigrab".to_string()));
        assert!(win.contains(&"dshow".to_string()));
        assert!(win.iter().any(|a| a.ends_with(TAKE_CAMERA_FILE)));
        assert!(win.iter().any(|a| a.ends_with(TAKE_SCREEN_FILE)));

        let mac = ffmpeg_capture_args(
            "macos",
            CaptureKind::Camera,
            Some("0"),
            Some("1"),
            None,
            1280,
            720,
            30,
            dir,
        );
        assert!(mac.contains(&"avfoundation".to_string()));
        assert!(mac.contains(&"0:1".to_string()));

        let lin = ffmpeg_capture_args(
            "linux",
            CaptureKind::Screen,
            None,
            None,
            Some(":0.0"),
            1920,
            1080,
            60,
            dir,
        );
        assert!(lin.contains(&"x11grab".to_string()));
        assert!(lin.contains(&":0.0".to_string()));
    }

    #[test]
    fn parse_dshow_and_avfoundation_devices() {
        let dshow = r#"
[dshow @ 000001] "Logitech BRIO" (video)
[dshow @ 000001]   Alternative name "@device_pnp_..."
[dshow @ 000001] "Blue Yeti" (audio)
[dshow @ 000001]   Alternative name "@device_cm_..."
"#;
        let devs = parse_ffmpeg_devices(dshow);
        assert_eq!(devs.len(), 2);
        assert_eq!(devs[0].name, "Logitech BRIO");
        assert_eq!(devs[0].kind, CaptureDeviceKind::Video);
        assert_eq!(devs[1].name, "Blue Yeti");
        assert_eq!(devs[1].kind, CaptureDeviceKind::Audio);

        let avf = r#"
[AVFoundation indev @ 0x7f] AVFoundation video devices:
[AVFoundation indev @ 0x7f] [0] FaceTime HD Camera
[AVFoundation indev @ 0x7f] AVFoundation audio devices:
[AVFoundation indev @ 0x7f] [1] MacBook Pro Microphone
"#;
        let devs = parse_ffmpeg_devices(avf);
        assert_eq!(devs.len(), 2);
        assert_eq!(devs[0].id, "0");
        assert_eq!(devs[0].kind, CaptureDeviceKind::Video);
        assert_eq!(devs[1].id, "1");
        assert_eq!(devs[1].kind, CaptureDeviceKind::Audio);
    }

    #[test]
    fn recover_interrupted_take_detects_non_empty_files() {
        let dir = temp_dir("recover");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(recover_interrupted_take(&dir).is_none());

        std::fs::write(dir.join(TAKE_CAMERA_FILE), b"mkv-bytes").unwrap();
        std::fs::write(dir.join(TAKE_SCREEN_FILE), b"").unwrap();
        let rec = recover_interrupted_take(&dir).unwrap();
        assert_eq!(rec.camera_bytes, 9);
        assert!(rec.camera_file.is_some());
        assert!(rec.screen_file.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn import_clip_and_scan_project_media() {
        let root = temp_dir("import");
        let project = root.join("film");
        let src = root.join("Ma Prise.MP4");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(&src, b"fake-video-payload-123").unwrap();

        let item = import_clip_into_project(&project, &src).unwrap();
        assert_eq!(item.kind, KIND_VIDEO);
        assert!(item.has_video && item.has_audio);
        assert!(item.rel_path.starts_with("medias/"));
        assert_eq!(item.sha256.len(), 64);

        let scanned = scan_project_media(&project);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].sha256, item.sha256);

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn creator_profile_roundtrip_atomic() {
        let dir = temp_dir("profile");
        let profile = CreatorProfile {
            name: "Awa".into(),
            handle: "awa.studio".into(),
            topics: vec!["Tech".into(), "Design".into()],
            activity: "Motion designer".into(),
            default_style: "noir".into(),
            onboarded: true,
        };
        assert_eq!(profile.formatted_handle(), "@awa.studio");
        profile.save(&dir).unwrap();

        let loaded = CreatorProfile::load(&dir);
        assert_eq!(loaded, profile);
        let _ = std::fs::remove_dir_all(dir);
    }
}
