use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct LiveMetricsSnapshot {
    pub elapsed_seconds: f64,
    pub total_requests: u64,
    pub total_errors: u64,
    pub total_ws_frames: u64,
    pub requests_per_second: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub active_buyers: usize,
    pub active_sellers: usize,
    pub active_couriers: usize,
    pub calendar_regime: String,
    pub status_counts: BTreeMap<u16, u64>,
    pub recent_logs: Vec<String>,
}

#[derive(Debug)]
struct InnerMetrics {
    started_at: Instant,
    total_requests: u64,
    total_errors: u64,
    total_ws_frames: u64,
    latencies_ms: Vec<f64>,
    active_buyers: usize,
    active_sellers: usize,
    active_couriers: usize,
    calendar_regime: String,
    status_counts: BTreeMap<u16, u64>,
    recent_logs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct LiveMetrics {
    inner: Arc<Mutex<InnerMetrics>>,
}

impl LiveMetrics {
    pub fn new(buyers: usize, sellers: usize, couriers: usize, calendar_regime: String) -> Self {
        return Self {
            inner: Arc::new(Mutex::new(InnerMetrics {
                started_at: Instant::now(),
                total_requests: 0,
                total_errors: 0,
                total_ws_frames: 0,
                latencies_ms: Vec::with_capacity(4096),
                active_buyers: buyers,
                active_sellers: sellers,
                active_couriers: couriers,
                calendar_regime,
                status_counts: BTreeMap::new(),
                recent_logs: Vec::with_capacity(64),
            })),
        };
    }

    pub fn record_http(&self, status: u16, latency_ms: f64, summary: String) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.total_requests += 1;
            if status >= 400 || status == 0 {
                guard.total_errors += 1;
            }
            *guard.status_counts.entry(status).or_insert(0) += 1;
            if guard.latencies_ms.len() >= 10_000 {
                guard.latencies_ms.remove(0);
            }
            guard.latencies_ms.push(latency_ms);
            push_log(&mut guard.recent_logs, summary);
        }
    }

    pub fn record_ws_frame(&self, latency_ms: f64, summary: String) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.total_ws_frames += 1;
            if guard.latencies_ms.len() >= 10_000 {
                guard.latencies_ms.remove(0);
            }
            guard.latencies_ms.push(latency_ms);
            push_log(&mut guard.recent_logs, summary);
        }
    }

    pub fn record_error(&self, summary: String) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.total_errors += 1;
            push_log(&mut guard.recent_logs, summary);
        }
    }

    pub fn snapshot(&self) -> LiveMetricsSnapshot {
        let guard = match self.inner.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let elapsed = guard.started_at.elapsed().as_secs_f64().max(0.001);
        let mut sorted = guard.latencies_ms.clone();
        sorted.sort_by(|a, b| return a.total_cmp(b));
        return LiveMetricsSnapshot {
            elapsed_seconds: elapsed,
            total_requests: guard.total_requests,
            total_errors: guard.total_errors,
            total_ws_frames: guard.total_ws_frames,
            requests_per_second: (guard.total_requests as f64) / elapsed,
            p50_ms: percentile(&sorted, 0.50),
            p95_ms: percentile(&sorted, 0.95),
            p99_ms: percentile(&sorted, 0.99),
            active_buyers: guard.active_buyers,
            active_sellers: guard.active_sellers,
            active_couriers: guard.active_couriers,
            calendar_regime: guard.calendar_regime.clone(),
            status_counts: guard.status_counts.clone(),
            recent_logs: guard.recent_logs.clone(),
        };
    }
}

fn push_log(logs: &mut Vec<String>, entry: String) {
    if logs.len() >= 32 {
        logs.remove(0);
    }
    logs.push(entry);
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    return sorted[idx.min(sorted.len() - 1)];
}
