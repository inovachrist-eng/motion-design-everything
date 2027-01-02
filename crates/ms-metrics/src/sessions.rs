//! Structured per-session folder observability:
//!   `logs/YYYY-MM-DD_HH-MM-SS__RUNNING/` (with `.lock` PID)
//!   -> `logs/YYYY-MM-DD_HH-MM-SS__YYYY-MM-DD_HH-MM-SS/` on clean shutdown (flush + drop before rename)
//!   -> `logs/YYYY-MM-DD_HH-MM-SS__CRASHED/` on next startup if lock is missing or PID is dead.

use crate::profiling::{
    analyze_hotspots, analyze_log_diagnostics, diff_folded, estimate_tokens, filter_folded_scoped,
    filter_log_lines, redact_secrets, render_flamegraph_svg, FoldedDiffReport, FoldedMode,
    FoldedScope, HotspotReport, LogDiagnostics,
};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{Pid, ProcessesToUpdate, System};

pub const LOCK_FILE: &str = ".lock";
pub const SESSION_JSON: &str = "session.json";
pub const LOG_TXT: &str = "log.txt";
pub const FLAMEGRAPH_FOLDED: &str = "flamegraph.folded";
pub const FLAMEGRAPH_SVG: &str = "flamegraph.svg";
pub const DEFAULT_MAX_LOG_BYTES: usize = 512 * 1024;
const MAX_FRAME_SAMPLES: usize = 4096;

/// Computes `(p50, p95, p99)` frame-time percentiles in milliseconds.
///
/// Non-finite (`NaN`, `inf`, `-inf`) and negative values are filtered out before sorting.
/// Returns `None` when no valid samples remain.
///
/// Uses linear interpolation (equivalent to Excel `PERCENTILE.INC` / numpy default):
/// for a sorted slice `s` of length `n`, rank `r = p * (n - 1)`, interpolating linearly
/// between `s[floor(r)]` and `s[ceil(r)]`.
pub fn compute_frame_percentiles(samples_ms: &[f64]) -> Option<(f64, f64, f64)> {
    let mut valid: Vec<f64> = samples_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .collect();
    if valid.is_empty() {
        return None;
    }
    valid.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f64| -> f64 {
        let max_idx = (valid.len() - 1) as f64;
        let rank = (p * max_idx).clamp(0.0, max_idx);
        let lo = rank.floor() as usize;
        let hi = rank.ceil() as usize;
        if lo == hi {
            valid[lo]
        } else {
            let frac = rank - lo as f64;
            valid[lo] + (valid[hi] - valid[lo]) * frac
        }
    };
    Some((pct(0.50), pct(0.95), pct(0.99)))
}

/// Formats a local timestamp safely for Windows/Linux/macOS folder names (no `:` or spaces).
pub fn format_folder_stamp(t: &DateTime<Local>) -> String {
    t.format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// Validates a `session_id` against path traversal, separators, absolute paths, and NUL bytes.
pub fn validate_session_id(session_id: &str) -> Result<&str, String> {
    if session_id.is_empty() || session_id.len() > 128 {
        return Err("invalid session_id length".into());
    }
    if session_id.contains("..")
        || session_id.contains('/')
        || session_id.contains('\\')
        || session_id.contains('\0')
        || session_id.contains(':')
    {
        return Err("invalid session_id: path characters forbidden".into());
    }
    if !session_id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("invalid session_id: unsupported character".into());
    }
    Ok(session_id)
}

/// Resolves a validated `session_id` strictly inside `logs_dir`.
pub fn resolve_session_dir(logs_dir: &Path, session_id: &str) -> Result<PathBuf, String> {
    let valid = validate_session_id(session_id)?;
    let root = logs_dir
        .canonicalize()
        .map_err(|_| "logs directory not found".to_string())?;
    let target = root.join(valid);
    let canon = target
        .canonicalize()
        .map_err(|_| format!("session not found: {valid}"))?;
    if !canon.starts_with(&root) {
        return Err("session path escapes logs directory".into());
    }
    if !canon.is_dir() {
        return Err(format!("session is not a directory: {valid}"));
    }
    Ok(canon)
}

/// Machine-readable session metadata stored in `session.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMeta {
    pub session_id: String,
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_ms: u64,
    pub status: String, // "RUNNING" | "OK" | "CRASHED"
    pub cpu_threads: usize,
    pub ram_total_mb: u64,
    pub ram_available_start_mb: u64,
    pub gpu_backend: Option<String>,
    #[serde(default)]
    pub adapter_name: Option<String>,
    #[serde(default)]
    pub device_type: Option<String>,
    #[serde(default)]
    pub ram_peak_mb: u64,
    #[serde(default)]
    pub ram_available_end_mb: u64,
    #[serde(default)]
    pub redraw_count: u64,
    #[serde(default)]
    pub video_exports_count: u64,
    #[serde(default)]
    pub slow_sql_count: u64,
    #[serde(default)]
    pub frame_p50_ms: Option<f64>,
    #[serde(default)]
    pub frame_p95_ms: Option<f64>,
    #[serde(default)]
    pub frame_p99_ms: Option<f64>,
    #[serde(default)]
    pub frames_measured: u64,
    #[serde(default)]
    pub gpu_vram_peak_mb: Option<f64>,
    pub warn_count: u64,
    pub error_count: u64,
    pub log_bytes: u64,
    pub folded_bytes: u64,
}

/// Markdown AI Pack response with size and estimated token metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiPack {
    pub session_id: String,
    pub markdown: String,
    pub lines: usize,
    pub bytes: usize,
    pub estimated_tokens: usize,
}

struct InnerWriters {
    log: Option<BufWriter<File>>,
    meta: SessionMeta,
    folded_totals: BTreeMap<String, u64>,
    frame_samples_ms: Vec<f64>,
    frame_next_idx: usize,
    closed: bool,
    dir: PathBuf,
}

fn update_frame_percentiles(g: &mut InnerWriters) {
    if let Some((p50, p95, p99)) = compute_frame_percentiles(&g.frame_samples_ms) {
        g.meta.frame_p50_ms = Some(p50);
        g.meta.frame_p95_ms = Some(p95);
        g.meta.frame_p99_ms = Some(p99);
    }
}

/// Thread-safe handle to the currently active session folder in `logs/`.
pub struct ActiveSession {
    logs_dir: PathBuf,
    open_stamp: String,
    started: Instant,
    inner: Mutex<InnerWriters>,
}

fn is_pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let mut sys = System::new();
    let p = Pid::from_u32(pid);
    sys.refresh_processes(ProcessesToUpdate::Some(&[p]), true);
    sys.process(p).is_some()
}

/// Scans `logs_dir` for stale `*__RUNNING` folders whose `.lock` is absent or references a dead PID,
/// and renames them to `*__CRASHED` while preserving active locks belonging to other instances.
pub fn recover_crashed_sessions(logs_dir: &Path) -> Vec<String> {
    let mut recovered = Vec::new();
    let Ok(entries) = fs::read_dir(logs_dir) else {
        return recovered;
    };
    let my_pid = std::process::id();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(open_part) = name.strip_suffix("__RUNNING") else {
            continue;
        };
        let lock_path = path.join(LOCK_FILE);
        let lock_pid = fs::read_to_string(&lock_path)
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());

        if let Some(pid) = lock_pid {
            if pid == my_pid || is_pid_alive(pid) {
                continue;
            }
        }

        let crashed_name = unique_dir_name(logs_dir, &format!("{open_part}__CRASHED"));
        let crashed_path = logs_dir.join(&crashed_name);
        if fs::rename(&path, &crashed_path).is_ok() {
            let _ = fs::remove_file(crashed_path.join(LOCK_FILE));
            if let Ok(raw) = fs::read_to_string(crashed_path.join(SESSION_JSON)) {
                if let Ok(mut meta) = serde_json::from_str::<SessionMeta>(&raw) {
                    meta.session_id = crashed_name.clone();
                    meta.status = "CRASHED".into();
                    meta.ended_at = Some(Local::now().to_rfc3339());
                    meta.log_bytes = file_len(&crashed_path.join(LOG_TXT));
                    meta.folded_bytes = file_len(&crashed_path.join(FLAMEGRAPH_FOLDED));
                    write_meta(&crashed_path, &meta);
                }
            }
            recovered.push(crashed_name);
        }
    }
    recovered
}

fn unique_dir_name(root: &Path, base: &str) -> String {
    if !root.join(base).exists() {
        return base.to_string();
    }
    for i in 2..=99 {
        let cand = format!("{base}-{i}");
        if !root.join(&cand).exists() {
            return cand;
        }
    }
    format!("{base}-{}", Local::now().timestamp_millis())
}

fn file_len(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

fn write_meta(dir: &Path, meta: &SessionMeta) {
    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let _ = fs::write(dir.join(SESSION_JSON), format!("{json}\n"));
    }
}

impl ActiveSession {
    /// Opens a new `logs/<open>__RUNNING/` folder, writes `.lock` with the current PID,
    /// recovers stale crashed sessions, and creates initial `session.json`, `log.txt`, and `flamegraph.folded`.
    pub fn open(
        logs_dir: &Path,
        app_version: &str,
        gpu_backend: Option<String>,
    ) -> io::Result<Arc<Self>> {
        fs::create_dir_all(logs_dir)?;
        let _ = recover_crashed_sessions(logs_dir);

        let now = Local::now();
        let open_stamp = format_folder_stamp(&now);
        let dir_name = unique_dir_name(logs_dir, &format!("{open_stamp}__RUNNING"));
        let dir = logs_dir.join(&dir_name);
        fs::create_dir_all(&dir)?;

        fs::write(dir.join(LOCK_FILE), format!("{}\n", std::process::id()))?;
        let log_file = File::options()
            .create(true)
            .append(true)
            .open(dir.join(LOG_TXT))?;
        let _ = File::create(dir.join(FLAMEGRAPH_FOLDED))?;

        let mut sys = System::new();
        sys.refresh_memory();
        let ram_total_mb = sys.total_memory() / (1024 * 1024);
        let ram_available_start_mb = sys.available_memory() / (1024 * 1024);
        let cpu_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let meta = SessionMeta {
            session_id: dir_name,
            app_version: app_version.to_string(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            started_at: now.to_rfc3339(),
            ended_at: None,
            duration_ms: 0,
            status: "RUNNING".into(),
            cpu_threads,
            ram_total_mb,
            ram_available_start_mb,
            gpu_backend,
            adapter_name: None,
            device_type: None,
            ram_peak_mb: ram_total_mb.saturating_sub(ram_available_start_mb),
            ram_available_end_mb: ram_available_start_mb,
            redraw_count: 0,
            video_exports_count: 0,
            slow_sql_count: 0,
            frame_p50_ms: None,
            frame_p95_ms: None,
            frame_p99_ms: None,
            frames_measured: 0,
            gpu_vram_peak_mb: None,
            warn_count: 0,
            error_count: 0,
            log_bytes: 0,
            folded_bytes: 0,
        };
        write_meta(&dir, &meta);

        Ok(Arc::new(Self {
            logs_dir: logs_dir.to_path_buf(),
            open_stamp,
            started: Instant::now(),
            inner: Mutex::new(InnerWriters {
                log: Some(BufWriter::new(log_file)),
                meta,
                folded_totals: BTreeMap::new(),
                frame_samples_ms: Vec::new(),
                frame_next_idx: 0,
                closed: false,
                dir,
            }),
        }))
    }

    /// Appends one structured line to `log.txt` and updates `warn_count`/`error_count`.
    pub fn write_log(&self, level: &str, target: &str, message: &str) {
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if g.closed {
            return;
        }
        match level {
            "WARN" => g.meta.warn_count += 1,
            "ERROR" => g.meta.error_count += 1,
            _ => {}
        }
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        if let Some(ref mut w) = g.log {
            let line = format!("{ts} [{level}] {target}: {message}\n");
            let _ = w.write_all(line.as_bytes());
            g.meta.log_bytes += line.len() as u64;
        }
    }

    /// Records one folded-stack sample duration in microseconds (aggregated in memory, flushed on flush/close).
    pub fn record_span(&self, stack: &str, micros: u64) {
        if micros == 0 || stack.is_empty() {
            return;
        }
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if g.closed {
            return;
        }
        *g.folded_totals.entry(stack.to_string()).or_insert(0) += micros;
    }

    /// Stores the active GPU backend, adapter name, and device type once the window selects an adapter.
    pub fn set_gpu_info(
        &self,
        backend: impl Into<String>,
        adapter_name: Option<String>,
        device_type: Option<String>,
    ) {
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if g.closed {
            return;
        }
        g.meta.gpu_backend = Some(backend.into());
        g.meta.adapter_name = adapter_name;
        g.meta.device_type = device_type;
        write_meta(&g.dir, &g.meta);
    }

    /// Increments the frame redraw counter.
    pub fn inc_redraw(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if !g.closed {
                g.meta.redraw_count += 1;
            }
        }
    }

    /// Increments the completed video export counter.
    pub fn inc_video_export(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if !g.closed {
                g.meta.video_exports_count += 1;
            }
        }
    }

    /// Increments the slow SQL statement counter.
    pub fn inc_slow_sql(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if !g.closed {
                g.meta.slow_sql_count += 1;
            }
        }
    }

    /// Records one measured frame duration in milliseconds into a bounded ring buffer
    /// and increments `frames_measured`. Non-finite and negative values are ignored.
    pub fn record_frame_ms(&self, duration_ms: f64) {
        if !duration_ms.is_finite() || duration_ms < 0.0 {
            return;
        }
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if g.closed {
            return;
        }
        g.meta.frames_measured += 1;
        if g.frame_samples_ms.len() < MAX_FRAME_SAMPLES {
            g.frame_samples_ms.push(duration_ms);
        } else {
            let idx = g.frame_next_idx;
            g.frame_samples_ms[idx] = duration_ms;
            g.frame_next_idx = (idx + 1) % MAX_FRAME_SAMPLES;
        }
    }

    /// Updates peak GPU VRAM usage in megabytes when finite, non-negative, and greater than the previous peak.
    pub fn record_gpu_vram_mb(&self, vram_mb: f64) {
        if !vram_mb.is_finite() || vram_mb < 0.0 {
            return;
        }
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if g.closed {
            return;
        }
        g.meta.gpu_vram_peak_mb = Some(
            g.meta
                .gpu_vram_peak_mb
                .map_or(vram_mb, |prev| prev.max(vram_mb)),
        );
    }

    /// Refreshes host RAM peak and current free RAM metrics.
    pub fn sample_ram(&self) {
        let mut sys = System::new();
        sys.refresh_memory();
        let avail_mb = sys.available_memory() / (1024 * 1024);
        let used_mb = sys.used_memory() / (1024 * 1024);
        if let Ok(mut g) = self.inner.lock() {
            if !g.closed {
                g.meta.ram_peak_mb = g.meta.ram_peak_mb.max(used_mb);
                g.meta.ram_available_end_mb = avail_mb;
            }
        }
    }

    /// Flushes `log.txt` and `flamegraph.folded` without closing the session.
    pub fn flush(&self) {
        let Ok(mut g) = self.inner.lock() else {
            return;
        };
        if g.closed {
            return;
        }
        if let Some(ref mut w) = g.log {
            let _ = w.flush();
        }
        update_frame_percentiles(&mut g);
        g.meta.duration_ms = self.started.elapsed().as_millis() as u64;
        g.meta.folded_bytes = flush_folded_file(&g.dir, &g.folded_totals);
        write_meta(&g.dir, &g.meta);
    }

    /// Explicitly flushes and DROPS all open writers before renaming `logs/<open>__RUNNING`
    /// to `logs/<open>__<close>` (required on Windows to release file locks).
    pub fn close(&self) -> io::Result<PathBuf> {
        self.sample_ram();
        let (old_dir, final_name, mut meta) = {
            let mut g = self
                .inner
                .lock()
                .map_err(|_| io::Error::other("session mutex poisoned"))?;
            if g.closed {
                return Ok(g.dir.clone());
            }
            g.closed = true;
            if let Some(mut w) = g.log.take() {
                let _ = w.flush();
                drop(w);
            }
            let folded_bytes = flush_folded_file(&g.dir, &g.folded_totals);
            let now = Local::now();
            let close_stamp = format_folder_stamp(&now);
            let final_name = unique_dir_name(
                &self.logs_dir,
                &format!("{}__{close_stamp}", self.open_stamp),
            );
            update_frame_percentiles(&mut g);
            g.meta.ended_at = Some(now.to_rfc3339());
            g.meta.duration_ms = self.started.elapsed().as_millis() as u64;
            g.meta.status = "OK".into();
            g.meta.log_bytes = file_len(&g.dir.join(LOG_TXT));
            g.meta.folded_bytes = folded_bytes;
            write_meta(&g.dir, &g.meta);
            (g.dir.clone(), final_name, g.meta.clone())
        };

        let _ = fs::remove_file(old_dir.join(LOCK_FILE));
        let new_dir = self.logs_dir.join(&final_name);
        fs::rename(&old_dir, &new_dir)?;
        meta.session_id = final_name;
        write_meta(&new_dir, &meta);
        if let Ok(mut g) = self.inner.lock() {
            g.dir = new_dir.clone();
            g.meta = meta;
        }
        Ok(new_dir)
    }

    pub fn dir(&self) -> PathBuf {
        self.inner
            .lock()
            .map(|g| g.dir.clone())
            .unwrap_or_else(|_| self.logs_dir.clone())
    }
}

fn flush_folded_file(dir: &Path, totals: &BTreeMap<String, u64>) -> u64 {
    let mut entries: Vec<(&String, &u64)> = totals.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let mut out = String::new();
    for (k, v) in entries {
        out.push_str(k);
        out.push(' ');
        out.push_str(&v.to_string());
        out.push('\n');
    }
    let path = dir.join(FLAMEGRAPH_FOLDED);
    let _ = fs::write(&path, out.as_bytes());
    out.len() as u64
}

/// Lists all valid session folders under `logs_dir`, newest first.
pub fn list_sessions(logs_dir: &Path) -> Vec<SessionMeta> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(logs_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if validate_session_id(&name).is_err() {
            continue;
        }
        if let Ok(meta) = read_session_meta(logs_dir, &name) {
            out.push(meta);
        }
    }
    out.sort_by(|a, b| b.session_id.cmp(&a.session_id));
    out
}

/// Reads `session.json` for one validated session.
pub fn read_session_meta(logs_dir: &Path, session_id: &str) -> Result<SessionMeta, String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let raw = fs::read_to_string(dir.join(SESSION_JSON))
        .map_err(|_| format!("missing session.json in {session_id}"))?;
    let mut meta: SessionMeta = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid session.json in {session_id}: {e}"))?;
    meta.log_bytes = file_len(&dir.join(LOG_TXT));
    meta.folded_bytes = file_len(&dir.join(FLAMEGRAPH_FOLDED));
    Ok(meta)
}

/// Reads and optionally filters `log.txt` for one validated session.
pub fn read_session_log(
    logs_dir: &Path,
    session_id: &str,
    errors_only: bool,
    max_bytes: usize,
) -> Result<String, String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let raw = fs::read_to_string(dir.join(LOG_TXT)).unwrap_or_default();
    Ok(filter_log_lines(&raw, errors_only, 5, max_bytes))
}

/// Reads, aggregates, and filters `flamegraph.folded` for one validated session and scope.
pub fn read_session_folded_scoped(
    logs_dir: &Path,
    session_id: &str,
    mode: FoldedMode,
    scope: FoldedScope,
) -> Result<(String, u64, usize), String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let raw = fs::read_to_string(dir.join(FLAMEGRAPH_FOLDED)).unwrap_or_default();
    let (entries, total, text) = filter_folded_scoped(&raw, mode, scope);
    Ok((text, total, entries.len()))
}

/// Reads, aggregates, and filters `flamegraph.folded` for one validated session.
pub fn read_session_folded(
    logs_dir: &Path,
    session_id: &str,
    mode: FoldedMode,
) -> Result<(String, u64, usize), String> {
    read_session_folded_scoped(logs_dir, session_id, mode, FoldedScope::All)
}

/// Returns cached `flamegraph.svg` or generates and caches it lazily on demand.
pub fn get_or_generate_svg(logs_dir: &Path, session_id: &str) -> Result<String, String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let svg_path = dir.join(FLAMEGRAPH_SVG);
    if svg_path.is_file() {
        if let Ok(existing) = fs::read_to_string(&svg_path) {
            return Ok(existing);
        }
    }
    let folded = fs::read_to_string(dir.join(FLAMEGRAPH_FOLDED)).unwrap_or_default();
    let svg = render_flamegraph_svg(&folded, session_id);
    let _ = fs::write(&svg_path, &svg);
    Ok(svg)
}

/// Computes the folded-stack diff between `base_id` (A) and `target_id` (B).
pub fn diff_sessions(
    logs_dir: &Path,
    base_id: &str,
    target_id: &str,
    limit: usize,
) -> Result<FoldedDiffReport, String> {
    let base_dir = resolve_session_dir(logs_dir, base_id)?;
    let target_dir = resolve_session_dir(logs_dir, target_id)?;
    let base_raw = fs::read_to_string(base_dir.join(FLAMEGRAPH_FOLDED)).unwrap_or_default();
    let target_raw = fs::read_to_string(target_dir.join(FLAMEGRAPH_FOLDED)).unwrap_or_default();
    Ok(diff_folded(&base_raw, &target_raw, limit))
}

/// Reads `flamegraph.folded` and computes per-function hotspots and subsystem costs for a scope.
pub fn read_session_hotspots(
    logs_dir: &Path,
    session_id: &str,
    scope: FoldedScope,
) -> Result<HotspotReport, String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let raw = fs::read_to_string(dir.join(FLAMEGRAPH_FOLDED)).unwrap_or_default();
    Ok(analyze_hotspots(&raw, scope))
}

/// Reads `log.txt` and extracts grouped redacted signatures, slowest ops, and resource hints.
pub fn read_session_diagnostics(
    logs_dir: &Path,
    session_id: &str,
) -> Result<LogDiagnostics, String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let raw = fs::read_to_string(dir.join(LOG_TXT)).unwrap_or_default();
    Ok(analyze_log_diagnostics(&raw))
}

/// Builds a ready-to-paste, secret-redacted Markdown AI Pack combining `session.json`,
/// hotspot analysis, subsystem breakdown, log diagnostics, filtered `log.txt`,
/// filtered `flamegraph.folded`, and an optional diff section.
pub fn build_ai_pack_scoped(
    logs_dir: &Path,
    session_id: &str,
    mode: FoldedMode,
    scope: FoldedScope,
    errors_only: bool,
    compare_with: Option<&str>,
) -> Result<AiPack, String> {
    let dir = resolve_session_dir(logs_dir, session_id)?;
    let meta = read_session_meta(logs_dir, session_id)?;
    let full_log = fs::read_to_string(dir.join(LOG_TXT)).unwrap_or_default();
    let full_folded = fs::read_to_string(dir.join(FLAMEGRAPH_FOLDED)).unwrap_or_default();
    let raw_log = filter_log_lines(&full_log, errors_only, 5, DEFAULT_MAX_LOG_BYTES);
    let safe_log = redact_secrets(&raw_log);
    let (filtered_entries, total_us, folded_txt) = filter_folded_scoped(&full_folded, mode, scope);
    let count = filtered_entries.len();
    let hotspots = analyze_hotspots(&full_folded, scope);
    let diagnostics = analyze_log_diagnostics(&full_log);

    let mut md = format!(
        "# MDE Session Pack — `{}`\n\n\
- **Status:** {}\n\
- **Version:** {} ({} / {})\n\
- **Duration:** {} ms\n\
- **CPU / RAM:** {} threads, {} MB total ({} MB free at start, {} MB peak, {} MB free at end)\n\
- **GPU:** {} (adapter: {}, type: {})\n\
- **Activity:** redraws={}, video_exports={}, slow_sql={}\n\
- **WARN / ERROR:** {} / {}\n\
- **Sizes:** log={} bytes, folded={} bytes ({} total ms across {} filtered stacks, scope=`{}`)\n",
        meta.session_id,
        meta.status,
        meta.app_version,
        meta.os,
        meta.arch,
        meta.duration_ms,
        meta.cpu_threads,
        meta.ram_total_mb,
        meta.ram_available_start_mb,
        meta.ram_peak_mb,
        meta.ram_available_end_mb,
        meta.gpu_backend.as_deref().unwrap_or("N/A"),
        meta.adapter_name.as_deref().unwrap_or("N/A"),
        meta.device_type.as_deref().unwrap_or("N/A"),
        meta.redraw_count,
        meta.video_exports_count,
        meta.slow_sql_count,
        meta.warn_count,
        meta.error_count,
        meta.log_bytes,
        meta.folded_bytes,
        total_us as f64 / 1000.0,
        count,
        scope.as_str(),
    );
    if let (Some(p50), Some(p95), Some(p99)) =
        (meta.frame_p50_ms, meta.frame_p95_ms, meta.frame_p99_ms)
    {
        md.push_str(&format!(
            "- **Frame times ({} measured):** P50={p50:.1} ms, P95={p95:.1} ms, P99={p99:.1} ms\n",
            meta.frames_measured
        ));
    }
    if let Some(vram) = meta.gpu_vram_peak_mb {
        md.push_str(&format!("- **GPU VRAM peak:** {vram:.0} MB\n"));
    }
    md.push('\n');

    if !hotspots.top_by_self.is_empty() {
        md.push_str("## Top Resource-Hungry Functions (Self & Inclusive)\n\n");
        md.push_str(
            "| Function | Subsystem | Severity | Self ms (%) | Inclusive ms (%) | Stacks |\n",
        );
        md.push_str("| --- | --- | --- | ---: | ---: | ---: |\n");
        for h in hotspots.top_by_self.iter().take(12) {
            md.push_str(&format!(
                "| `{}` | `{}` | {} | {:.2} ({:.1}%) | {:.2} ({:.1}%) | {} |\n",
                h.name,
                h.category,
                h.severity,
                h.self_us as f64 / 1000.0,
                h.self_pct,
                h.inclusive_us as f64 / 1000.0,
                h.inclusive_pct,
                h.stack_count
            ));
        }
        md.push('\n');
    }

    if !hotspots.subsystems.is_empty() {
        md.push_str("## Subsystem Resource Breakdown\n\n");
        md.push_str("| Subsystem | Self ms | Share | Functions |\n");
        md.push_str("| --- | ---: | ---: | ---: |\n");
        for sub in &hotspots.subsystems {
            md.push_str(&format!(
                "| `{}` | {:.2} | {:.1}% | {} |\n",
                sub.category,
                sub.self_us as f64 / 1000.0,
                sub.self_pct,
                sub.function_count
            ));
        }
        md.push('\n');
    }

    if diagnostics.total_lines > 0 {
        md.push_str("## Log Diagnostics\n\n");
        md.push_str(&format!(
            "- **Lines:** {} | **INFO:** {} | **WARN:** {} | **ERROR:** {} | **PANIC:** {} | **Slow ops (>=50 ms):** {}\n",
            diagnostics.total_lines,
            diagnostics.info_count,
            diagnostics.warn_count,
            diagnostics.error_count,
            diagnostics.panic_count,
            diagnostics.slow_op_count
        ));
        if !diagnostics.top_signatures.is_empty() {
            md.push_str("\n### Top Errors & Warnings\n\n");
            for sig in diagnostics.top_signatures.iter().take(10) {
                md.push_str(&format!(
                    "- **{}** (x{}): `{}`\n",
                    sig.level, sig.count, sig.message
                ));
            }
        }
        if !diagnostics.slowest_ops.is_empty() {
            md.push_str("\n### Slowest Operations\n\n");
            for op in diagnostics.slowest_ops.iter().take(10) {
                md.push_str(&format!(
                    "- **{:.1} ms** (L{}): `{}`\n",
                    op.duration_ms, op.line_number, op.summary
                ));
            }
        }
        if !diagnostics.resource_highlights.is_empty() {
            md.push_str("\n### Resource Highlights\n\n");
            for line in diagnostics.resource_highlights.iter().take(8) {
                md.push_str(&format!("- `{line}`\n"));
            }
        }
        md.push('\n');
    }

    md.push_str(&format!(
        "## Logs ({})\n\n```text\n{}\n```\n\n",
        if errors_only {
            "WARN/ERROR ±5 lines"
        } else {
            "full"
        },
        safe_log.trim_end()
    ));

    md.push_str(&format!(
        "## Flame Graph Folded (`{}`, scope=`{}`)\n\n```text\n{}\n```\n",
        mode.as_str(),
        scope.as_str(),
        folded_txt.trim_end()
    ));

    if let Some(base_id) = compare_with.filter(|s| !s.trim().is_empty()) {
        if let Ok(diff) = diff_sessions(logs_dir, base_id, session_id, 25) {
            md.push_str(&format!(
                "\n## Diff vs `{}`\n\n```text\n{}\n```\n",
                base_id,
                diff.text.trim_end()
            ));
        }
    }

    let lines = md.lines().count();
    let bytes = md.len();
    let estimated_tokens = estimate_tokens(&md);
    Ok(AiPack {
        session_id: meta.session_id,
        markdown: md,
        lines,
        bytes,
        estimated_tokens,
    })
}

/// Builds a Markdown AI Pack including all folded-stack scopes.
pub fn build_ai_pack(
    logs_dir: &Path,
    session_id: &str,
    mode: FoldedMode,
    errors_only: bool,
    compare_with: Option<&str>,
) -> Result<AiPack, String> {
    build_ai_pack_scoped(
        logs_dir,
        session_id,
        mode,
        FoldedScope::All,
        errors_only,
        compare_with,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiling::filter_folded;

    fn temp_logs_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ms_metrics_sessions_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn windows_safe_folder_stamp_has_no_colons_or_spaces() {
        let stamp = format_folder_stamp(&Local::now());
        assert!(!stamp.contains(':'));
        assert!(!stamp.contains(' '));
        assert_eq!(stamp.len(), 19);
    }

    #[test]
    fn lifecycle_running_to_ok_and_crashed_recovery() {
        let root = temp_logs_dir("lifecycle");

        // Active session with dead PID lock -> must be recovered to __CRASHED
        let dead = root.join("2026-01-01_10-00-00__RUNNING");
        fs::create_dir_all(&dead).unwrap();
        fs::write(dead.join(LOCK_FILE), "999999\n").unwrap();
        fs::write(
            dead.join(SESSION_JSON),
            serde_json::to_string(&SessionMeta {
                session_id: "2026-01-01_10-00-00__RUNNING".into(),
                app_version: "0.7.6".into(),
                os: "windows".into(),
                arch: "x86_64".into(),
                started_at: "2026-01-01T10:00:00Z".into(),
                ended_at: None,
                duration_ms: 0,
                status: "RUNNING".into(),
                cpu_threads: 4,
                ram_total_mb: 8192,
                ram_available_start_mb: 2048,
                gpu_backend: None,
                adapter_name: None,
                device_type: None,
                ram_peak_mb: 0,
                ram_available_end_mb: 0,
                redraw_count: 0,
                video_exports_count: 0,
                slow_sql_count: 0,
                frame_p50_ms: None,
                frame_p95_ms: None,
                frame_p99_ms: None,
                frames_measured: 0,
                gpu_vram_peak_mb: None,
                warn_count: 0,
                error_count: 0,
                log_bytes: 0,
                folded_bytes: 0,
            })
            .unwrap(),
        )
        .unwrap();

        // Active session with current live PID lock -> must NOT be renamed
        let live = root.join("2026-01-02_10-00-00__RUNNING");
        fs::create_dir_all(&live).unwrap();
        fs::write(live.join(LOCK_FILE), format!("{}\n", std::process::id())).unwrap();

        let rec = recover_crashed_sessions(&root);
        assert_eq!(rec, vec!["2026-01-01_10-00-00__CRASHED"]);
        assert!(root.join("2026-01-01_10-00-00__CRASHED").is_dir());
        assert!(live.is_dir());

        // Open -> write -> close cleanly
        let s = ActiveSession::open(&root, "0.7.6", Some("Dx12".into())).unwrap();
        s.write_log("INFO", "ms_app", "started");
        s.write_log(
            "WARN",
            "ms_api",
            "slow request Authorization: Bearer secret123",
        );
        s.record_span("root;compile_mdsl", 12000);
        s.record_span("root;render_3d", 88000);
        let closed_dir = s.close().unwrap();
        assert!(!closed_dir.join(LOCK_FILE).exists());
        assert!(!closed_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with("__RUNNING"));

        let id = closed_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let meta = read_session_meta(&root, &id).unwrap();
        assert_eq!(meta.status, "OK");
        assert_eq!(meta.warn_count, 1);

        let pack = build_ai_pack(&root, &id, FoldedMode::Top401Pct, true, None).unwrap();
        assert!(pack.markdown.contains("[REDACTED]"));
        assert!(!pack.markdown.contains("secret123"));
        assert!(pack
            .markdown
            .contains("## Top Resource-Hungry Functions (Self & Inclusive)"));
        assert!(pack.markdown.contains("## Subsystem Resource Breakdown"));
        assert!(pack.markdown.contains("## Log Diagnostics"));
        assert!(pack.estimated_tokens > 0);

        let hs = read_session_hotspots(&root, &id, FoldedScope::All).unwrap();
        assert_eq!(hs.total_us, 100_000);
        assert_eq!(hs.top_by_self[0].name, "render_3d");

        let diag = read_session_diagnostics(&root, &id).unwrap();
        assert_eq!(diag.warn_count, 1);
        assert_eq!(diag.info_count, 1);
        assert!(!diag.top_signatures[0].message.contains("secret123"));

        let svg = get_or_generate_svg(&root, &id).unwrap();
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("#1 Hotspot: render_3d"));
        assert!(closed_dir.join(FLAMEGRAPH_SVG).is_file());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn path_traversal_rejected() {
        assert!(validate_session_id("../secret").is_err());
        assert!(validate_session_id("a/b").is_err());
        assert!(validate_session_id("a\\b").is_err());
        assert!(validate_session_id("C:\\Windows").is_err());
        assert!(validate_session_id("").is_err());
        assert!(validate_session_id("2026-12-31_11-38-05__2026-12-31_12-14-22").is_ok());
    }

    #[test]
    fn folded_aggregate_filter_and_diff() {
        let base = "root;a 100\nroot;a 50\nroot;b 50\nroot;tiny 1\n";
        let (entries, total, _) = filter_folded(base, FoldedMode::Top401Pct);
        assert_eq!(total, 201);
        assert_eq!(entries[0].stack, "root;a");
        assert_eq!(entries[0].value, 150);
        assert!(entries.iter().all(|e| e.stack != "root;tiny"));

        let target = "root;a 250\nroot;b 20\n";
        let diff = diff_folded(base, target, 10);
        assert_eq!(diff.regressions[0].stack, "root;a");
        assert_eq!(diff.regressions[0].delta, 100);
        assert_eq!(diff.gains[0].stack, "root;b");
        assert_eq!(diff.gains[0].delta, -30);
    }

    #[test]
    fn secret_redaction_masks_tokens_and_passwords() {
        let raw = "Authorization: Bearer eyJhbGciOiJIUzI1NiJ9\napi_key=sk-1234567890abcdef\npassword=supersecret\nCookie: sid=xyz\n";
        let clean = redact_secrets(raw);
        assert!(!clean.contains("eyJhbGciOiJIUzI1NiJ9"));
        assert!(!clean.contains("sk-1234567890abcdef"));
        assert!(!clean.contains("supersecret"));
        assert!(!clean.contains("sid=xyz"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn folded_scope_separates_app_and_system_stacks() {
        let raw = "\
winit::event_loop;winit::window::title 500
egui::context;eframe::run 200
ms_runtime::serve;ms_app::frame_ui;ms_films::render 300
sqlx::query;slow_select 100
";
        let (app, app_total, _) = filter_folded_scoped(raw, FoldedMode::Full, FoldedScope::App);
        assert_eq!(app_total, 400);
        assert_eq!(app.len(), 2);
        assert!(app.iter().all(|e| !e.stack.starts_with("winit::")));

        let (sys, sys_total, _) = filter_folded_scoped(raw, FoldedMode::Full, FoldedScope::System);
        assert_eq!(sys_total, 700);
        assert_eq!(sys.len(), 2);

        let (_, all_total, _) = filter_folded_scoped(raw, FoldedMode::Full, FoldedScope::All);
        assert_eq!(all_total, 1100);
    }

    #[test]
    fn session_meta_deserializes_legacy_json_without_new_fields() {
        let legacy = r#"{
            "session_id": "2026-12-31_14-47-07__2026-12-31_16-30-17",
            "app_version": "0.7.6",
            "os": "windows",
            "arch": "x86_64",
            "started_at": "2026-12-31T14:47:07Z",
            "ended_at": "2026-12-31T16:30:17Z",
            "duration_ms": 1000,
            "status": "OK",
            "cpu_threads": 4,
            "ram_total_mb": 8118,
            "ram_available_start_mb": 2831,
            "gpu_backend": null,
            "warn_count": 1,
            "error_count": 0,
            "log_bytes": 100,
            "folded_bytes": 200
        }"#;
        let meta: SessionMeta = serde_json::from_str(legacy).unwrap();
        assert_eq!(meta.app_version, "0.7.6");
        assert!(meta.adapter_name.is_none());
        assert_eq!(meta.ram_peak_mb, 0);
        assert_eq!(meta.redraw_count, 0);
        assert_eq!(meta.video_exports_count, 0);
        assert_eq!(meta.slow_sql_count, 0);
        assert!(meta.frame_p50_ms.is_none());
        assert!(meta.frame_p95_ms.is_none());
        assert!(meta.frame_p99_ms.is_none());
        assert_eq!(meta.frames_measured, 0);
        assert!(meta.gpu_vram_peak_mb.is_none());
    }

    #[test]
    fn compute_frame_percentiles_handles_edge_cases_and_distributions() {
        assert_eq!(compute_frame_percentiles(&[]), None);
        assert_eq!(
            compute_frame_percentiles(&[f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.5]),
            None
        );
        assert_eq!(compute_frame_percentiles(&[16.6]), Some((16.6, 16.6, 16.6)));

        let unsorted = [40.0, f64::NAN, 10.0, -3.0, 30.0, f64::INFINITY, 20.0];
        let (p50, p95, p99) = compute_frame_percentiles(&unsorted).unwrap();
        assert!((p50 - 25.0).abs() < 1e-9);
        assert!((p95 - 38.5).abs() < 1e-9);
        assert!((p99 - 39.7).abs() < 1e-9);

        let dist: Vec<f64> = (1..=100).map(|i| i as f64).collect();
        let (p50, p95, p99) = compute_frame_percentiles(&dist).unwrap();
        assert!((p50 - 50.5).abs() < 1e-9);
        assert!((p95 - 95.05).abs() < 1e-9);
        assert!((p99 - 99.01).abs() < 1e-9);
        assert!(p50 <= p95 && p95 <= p99);
    }

    #[test]
    fn active_session_records_frame_percentiles_and_vram_peak() {
        let root = temp_logs_dir("percentiles");
        let s = ActiveSession::open(&root, "0.7.7", Some("Dx12".into())).unwrap();
        s.record_frame_ms(f64::NAN);
        s.record_frame_ms(-2.0);
        for v in [10.0, 20.0, 30.0, 40.0] {
            s.record_frame_ms(v);
        }
        s.record_gpu_vram_mb(f64::INFINITY);
        s.record_gpu_vram_mb(-10.0);
        s.record_gpu_vram_mb(512.0);
        s.record_gpu_vram_mb(256.0);
        s.flush();

        let running_id = s.dir().file_name().unwrap().to_string_lossy().into_owned();
        let live_meta = read_session_meta(&root, &running_id).unwrap();
        assert_eq!(live_meta.frames_measured, 4);
        assert!((live_meta.frame_p50_ms.unwrap() - 25.0).abs() < 1e-9);
        assert_eq!(live_meta.gpu_vram_peak_mb, Some(512.0));

        let closed_dir = s.close().unwrap();
        let closed_id = closed_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let meta = read_session_meta(&root, &closed_id).unwrap();
        assert_eq!(meta.frames_measured, 4);
        assert!((meta.frame_p95_ms.unwrap() - 38.5).abs() < 1e-9);
        assert!((meta.frame_p99_ms.unwrap() - 39.7).abs() < 1e-9);
        assert_eq!(meta.gpu_vram_peak_mb, Some(512.0));

        let pack = build_ai_pack(&root, &closed_id, FoldedMode::Top401Pct, true, None).unwrap();
        assert!(pack.markdown.contains("Frame times (4 measured)"));
        assert!(pack.markdown.contains("P50=25.0 ms"));
        assert!(pack.markdown.contains("GPU VRAM peak:** 512 MB"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn active_session_frame_ring_buffer_caps_samples() {
        let root = temp_logs_dir("ring_cap");
        let s = ActiveSession::open(&root, "0.7.7", None).unwrap();
        let total = MAX_FRAME_SAMPLES + 12;
        for i in 0..total {
            s.record_frame_ms(i as f64);
        }
        s.flush();
        let len = s.inner.lock().unwrap().frame_samples_ms.len();
        assert_eq!(len, MAX_FRAME_SAMPLES);
        let id = s.dir().file_name().unwrap().to_string_lossy().into_owned();
        let meta = read_session_meta(&root, &id).unwrap();
        assert_eq!(meta.frames_measured, total as u64);
        let _ = s.close();
        let _ = fs::remove_dir_all(&root);
    }
}
