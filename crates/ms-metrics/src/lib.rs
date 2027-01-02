//! Windows system, application, and render observability collector + comparative optimization assistant.

pub mod profiling;
pub mod session;
pub mod sessions;
pub mod vram;

pub use profiling::{
    analyze_hotspots, analyze_log_diagnostics, classify_subsystem, diff_folded, estimate_tokens,
    filter_folded, filter_folded_scoped, filter_log_lines, parse_and_aggregate_folded,
    redact_secrets, render_flamegraph_svg, FoldedDiffEntry, FoldedDiffReport, FoldedEntry,
    FoldedMode, FoldedScope, FunctionHotspot, HotspotReport, LogDiagnostics, LogSignature,
    SlowOpEntry, SubsystemCost,
};
pub use session::Session;
pub use sessions::{
    build_ai_pack, build_ai_pack_scoped, compute_frame_percentiles, diff_sessions,
    format_folder_stamp, get_or_generate_svg, list_sessions, read_session_diagnostics,
    read_session_folded, read_session_folded_scoped, read_session_hotspots, read_session_log,
    read_session_meta, recover_crashed_sessions, resolve_session_dir, validate_session_id,
    ActiveSession, AiPack, SessionMeta,
};
pub use vram::{parse_nvidia_smi_used_mb, probe_used_vram_mb};

use ms_core::{
    new_id, now_utc_iso, LiveMetricsSnapshot, MetricHistoryPoint, OptimizationRecommendation,
    RenderArtifact, RenderComparisonReport,
};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use sysinfo::{Pid, ProcessesToUpdate, System};

const MAX_HISTORY_POINTS: usize = 300;

pub struct MetricsCollector {
    system: Mutex<System>,
    history: Mutex<VecDeque<MetricHistoryPoint>>,
    started_at: Instant,
    pid: Pid,
    api_requests: AtomicU64,
    api_errors: AtomicU64,
    api_latency_us_total: AtomicU64,
    diary: OnceLock<Arc<Session>>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let mut system = System::new();
        system.refresh_memory();
        system.refresh_cpu_usage();
        let pid = Pid::from_u32(std::process::id());
        system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);

        Self {
            system: Mutex::new(system),
            history: Mutex::new(VecDeque::with_capacity(MAX_HISTORY_POINTS)),
            started_at: Instant::now(),
            pid,
            api_requests: AtomicU64::new(0),
            api_errors: AtomicU64::new(0),
            api_latency_us_total: AtomicU64::new(0),
            diary: OnceLock::new(),
        }
    }

    pub fn record_api_request(&self, latency_us: u64, is_error: bool) {
        self.api_requests.fetch_add(1, Ordering::Relaxed);
        self.api_latency_us_total
            .fetch_add(latency_us, Ordering::Relaxed);
        if is_error {
            self.api_errors.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// From now on, what each address costs goes in this journal.
    pub fn tell(&self, diary: Arc<Session>) {
        let _ = self.diary.set(diary);
    }

    /// Requests, those refused or in error, and their mean time in milliseconds.
    pub fn calls(&self) -> (u64, u64, f64) {
        let n = self.api_requests.load(Ordering::Relaxed);
        let us = self.api_latency_us_total.load(Ordering::Relaxed);
        let mean = us as f64 / n.max(1) as f64 / 1000.0;
        (n, self.api_errors.load(Ordering::Relaxed), mean)
    }

    /// `address` is the pattern of the route: what the person asked for is never in it.
    pub fn record_address(&self, address: &str, ms: f64, status: u16) {
        if let Some(s) = self.diary.get() {
            let refused = status >= 400;
            s.call("DEMANDES AU PROGRAMME", address, ms, refused);
            // « One error » says nothing: the number of the refusal says what to repair.
            if refused {
                s.call("REFUS", &format!("{status} {address}"), ms, true);
            }
        }
    }

    pub fn snapshot(&self) -> LiveMetricsSnapshot {
        let mut sys = self.system.lock().expect("metrics mutex poisoned");
        sys.refresh_memory();
        sys.refresh_cpu_usage();
        sys.refresh_processes(ProcessesToUpdate::Some(&[self.pid]), true);

        let ram_total_mb = sys.total_memory() / (1024 * 1024);
        let ram_used_mb = sys.used_memory() / (1024 * 1024);
        let ram_available_mb = sys.available_memory() / (1024 * 1024);
        let cpu_global_pct = sys.global_cpu_usage();

        let (process_ram_mb, process_cpu_pct) = sys
            .process(self.pid)
            .map(|p| (p.memory() / (1024 * 1024), p.cpu_usage()))
            .unwrap_or((0, 0.0));

        let active_processes = sys.processes().len();

        let api_requests = self.api_requests.load(Ordering::Relaxed);
        let api_errors = self.api_errors.load(Ordering::Relaxed);
        let total_us = self.api_latency_us_total.load(Ordering::Relaxed);
        let avg_api_latency_ms = if api_requests > 0 {
            (total_us as f64 / api_requests as f64) / 1000.0
        } else {
            0.0
        };

        let ts = now_utc_iso();
        if let Ok(mut buf) = self.history.lock() {
            if buf.len() >= MAX_HISTORY_POINTS {
                buf.pop_front();
            }
            buf.push_back(MetricHistoryPoint {
                ts: ts.clone(),
                cpu_pct: cpu_global_pct,
                ram_mb: ram_used_mb,
                process_ram_mb,
                api_latency_ms: avg_api_latency_ms,
            });
        }

        LiveMetricsSnapshot {
            timestamp: ts,
            uptime_secs: self.started_at.elapsed().as_secs(),
            cpu_global_pct,
            ram_total_mb,
            ram_used_mb,
            ram_available_mb,
            process_ram_mb,
            process_cpu_pct,
            active_processes,
            api_requests,
            api_errors,
            avg_api_latency_ms,
        }
    }

    pub fn history(&self, limit: usize) -> Vec<MetricHistoryPoint> {
        let cap = limit.clamp(1, MAX_HISTORY_POINTS);
        let Ok(buf) = self.history.lock() else {
            return Vec::new();
        };
        let skip = buf.len().saturating_sub(cap);
        buf.iter().skip(skip).cloned().collect()
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

fn pct_delta(base: i64, candidate: i64) -> f64 {
    if base <= 0 {
        return 0.0;
    }
    ((candidate - base) as f64 / base as f64) * 100.0
}

pub fn compare_renders(
    baseline: &RenderArtifact,
    candidate: &RenderArtifact,
) -> RenderComparisonReport {
    let duration_delta_ms = candidate.duration_ms - baseline.duration_ms;
    let duration_delta_pct = pct_delta(baseline.duration_ms, candidate.duration_ms);
    let size_delta_bytes = candidate.size_bytes - baseline.size_bytes;
    let size_delta_pct = pct_delta(baseline.size_bytes, candidate.size_bytes);
    let ram_delta_mb = candidate.peak_ram_mb - baseline.peak_ram_mb;
    let ram_delta_pct = pct_delta(baseline.peak_ram_mb, candidate.peak_ram_mb);

    let regression_detected =
        duration_delta_pct > 20.0 || ram_delta_pct > 20.0 || size_delta_pct > 30.0;

    let summary = if regression_detected {
        format!(
            "Régression détectée : durée {:+.1} %, RAM {:+.1} %, taille {:+.1} %",
            duration_delta_pct, ram_delta_pct, size_delta_pct
        )
    } else {
        format!(
            "Performance stable ou améliorée : durée {:+.1} %, RAM {:+.1} %, taille {:+.1} %",
            duration_delta_pct, ram_delta_pct, size_delta_pct
        )
    };

    RenderComparisonReport {
        baseline_render_id: baseline.id.clone(),
        candidate_render_id: candidate.id.clone(),
        duration_delta_ms,
        duration_delta_pct,
        size_delta_bytes,
        size_delta_pct,
        ram_delta_mb,
        ram_delta_pct,
        regression_detected,
        summary,
    }
}

pub fn generate_recommendations(
    project_id: &str,
    video_id: &str,
    report: &RenderComparisonReport,
) -> Vec<OptimizationRecommendation> {
    let mut recs = Vec::new();
    let now = now_utc_iso();

    if report.duration_delta_pct > 20.0 {
        recs.push(OptimizationRecommendation {
            id: new_id(),
            project_id: project_id.to_string(),
            video_id: video_id.to_string(),
            severity: "high".into(),
            problem: format!(
                "Temps de rendu en hausse de {:.1} % (+{} ms)",
                report.duration_delta_pct, report.duration_delta_ms
            ),
            evidence_json: serde_json::json!({
                "baseline_render_id": report.baseline_render_id,
                "candidate_render_id": report.candidate_render_id,
                "duration_delta_ms": report.duration_delta_ms,
                "duration_delta_pct": report.duration_delta_pct,
            })
            .to_string(),
            probable_cause: "Invalidation du cache de scènes SHA-256 ou profil de rendu plus lourd"
                .into(),
            proposed_solution:
                "Vérifier la stabilité des props de scènes et utiliser le profil draft pour les itérations"
                    .into(),
            estimated_gain: "Réduction de 30 % à 80 % du temps de rendu via cache hit".into(),
            regression_risk: "Faible (aucun changement visuel sur les scènes inchangées)".into(),
            status: "open".into(),
            created_at: now.clone(),
        });
    }

    if report.ram_delta_pct > 20.0 {
        recs.push(OptimizationRecommendation {
            id: new_id(),
            project_id: project_id.to_string(),
            video_id: video_id.to_string(),
            severity: "high".into(),
            problem: format!(
                "Pic mémoire en hausse de {:.1} % (+{} Mo)",
                report.ram_delta_pct, report.ram_delta_mb
            ),
            evidence_json: serde_json::json!({
                "ram_delta_mb": report.ram_delta_mb,
                "ram_delta_pct": report.ram_delta_pct,
            })
            .to_string(),
            probable_cause: "Assets lourds rechargés plusieurs fois ou concurrence Chromium trop élevée"
                .into(),
            proposed_solution:
                "Centraliser le chargement des assets par hash SHA-256 et réduire la concurrence du worker"
                    .into(),
            estimated_gain: "Réduction de 20 % à 35 % de la RAM pic".into(),
            regression_risk: "Faible".into(),
            status: "open".into(),
            created_at: now.clone(),
        });
    }

    if report.size_delta_pct > 30.0 {
        recs.push(OptimizationRecommendation {
            id: new_id(),
            project_id: project_id.to_string(),
            video_id: video_id.to_string(),
            severity: "medium".into(),
            problem: format!(
                "Taille du MP4 en hausse de {:.1} % (+{} octets)",
                report.size_delta_pct, report.size_delta_bytes
            ),
            evidence_json: serde_json::json!({
                "size_delta_bytes": report.size_delta_bytes,
                "size_delta_pct": report.size_delta_pct,
            })
            .to_string(),
            probable_cause: "CRF trop bas ou scènes supplémentaires non compressées".into(),
            proposed_solution: "Ajuster le profil CRF (23 en preview, 18 en production)".into(),
            estimated_gain: "Réduction de 25 % à 40 % du poids fichier".into(),
            regression_risk: "Faible à modéré (vérifier la netteté des textes)".into(),
            status: "open".into(),
            created_at: now,
        });
    }

    recs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collector_records_ring_buffer_and_api_counters() {
        let collector = MetricsCollector::new();
        collector.record_api_request(2500, false);
        collector.record_api_request(7500, true);

        let snap = collector.snapshot();
        assert!(snap.ram_total_mb > 0);
        assert_eq!(snap.api_requests, 2);
        assert_eq!(snap.api_errors, 1);
        assert!((snap.avg_api_latency_ms - 5.0).abs() < 0.01);
        assert_eq!(collector.history(10).len(), 1);
    }

    #[test]
    fn detects_measurable_regression_and_generates_recommendations() {
        let base = RenderArtifact {
            id: "r1".into(),
            job_id: "j1".into(),
            version_id: "v1".into(),
            profile: "draft".into(),
            output_path: "v1.mp4".into(),
            size_bytes: 10_000,
            duration_ms: 2_000,
            avg_fps: 30.0,
            peak_ram_mb: 80,
            sha256: "aaa".into(),
            created_at: "2026-01-01".into(),
        };
        let cand = RenderArtifact {
            id: "r2".into(),
            job_id: "j2".into(),
            version_id: "v2".into(),
            profile: "draft".into(),
            output_path: "v2.mp4".into(),
            size_bytes: 10_500,
            duration_ms: 3_200,
            avg_fps: 20.0,
            peak_ram_mb: 112,
            sha256: "bbb".into(),
            created_at: "2026-01-02".into(),
        };

        let report = compare_renders(&base, &cand);
        assert!(report.regression_detected);
        assert!((report.duration_delta_pct - 60.0).abs() < 0.1);
        assert!((report.ram_delta_pct - 40.0).abs() < 0.1);

        let recs = generate_recommendations("p1", "vid1", &report);
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].severity, "high");
    }
}
