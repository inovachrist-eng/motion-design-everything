//! Windows system, application, and render observability collector.

use ms_core::{now_utc_iso, LiveMetricsSnapshot};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use sysinfo::{Pid, ProcessesToUpdate, System};

pub struct MetricsCollector {
    system: Mutex<System>,
    started_at: Instant,
    pid: Pid,
    api_requests: AtomicU64,
    api_errors: AtomicU64,
    api_latency_us_total: AtomicU64,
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
            started_at: Instant::now(),
            pid,
            api_requests: AtomicU64::new(0),
            api_errors: AtomicU64::new(0),
            api_latency_us_total: AtomicU64::new(0),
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

        LiveMetricsSnapshot {
            timestamp: now_utc_iso(),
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
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collector_reports_memory_and_api_counters() {
        let collector = MetricsCollector::new();
        collector.record_api_request(2500, false);
        collector.record_api_request(7500, true);

        let snap = collector.snapshot();
        assert!(snap.ram_total_mb > 0);
        assert_eq!(snap.api_requests, 2);
        assert_eq!(snap.api_errors, 1);
        assert!((snap.avg_api_latency_ms - 5.0).abs() < 0.01);
    }
}
