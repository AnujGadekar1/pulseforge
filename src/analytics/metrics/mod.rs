use crate::models::LogEvent;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ServiceMetrics {
    pub service: String,
    pub total_requests: usize,
    pub errors: usize,
    pub slow_requests: usize,
    pub average_latency: f64,
    pub p50: u32,
    pub p95: u32,
    pub p99: u32,
    pub max_latency: u32,
    pub error_rate: f64,
}

#[derive(Default)]
struct ServiceAccumulator {
    total: usize,
    errors: usize,
    slow: usize,
    total_latency: u64,
    latencies: Vec<u32>,
}

fn percentile(values: &[u32], percentile: usize) -> u32 {
    if values.is_empty() {
        return 0;
    }

    let mut sorted = values.to_vec();
    sorted.sort_unstable();

    // Nearest-rank percentile definition.
    let index = (sorted.len() * percentile).div_ceil(100) - 1;

    sorted[index]
}

pub fn calculate_metrics(events: &[LogEvent]) -> Vec<ServiceMetrics> {
    let mut services: BTreeMap<String, ServiceAccumulator> = BTreeMap::new();

    for event in events {
        let entry = services.entry(event.service.clone()).or_default();

        entry.total += 1;

        if event.is_error() {
            entry.errors += 1;
        }

        if event.is_slow(250) {
            entry.slow += 1;
        }

        if let Some(latency) = event.latency_ms {
            entry.total_latency += latency as u64;
            entry.latencies.push(latency);
        }
    }

    services
        .into_iter()
        .map(|(service, accumulator)| {
            let latency_count = accumulator.latencies.len();

            let average = if latency_count > 0 {
                accumulator.total_latency as f64 / latency_count as f64
            } else {
                0.0
            };

            let max_latency = accumulator.latencies.iter().copied().max().unwrap_or(0);

            let error_rate = if accumulator.total > 0 {
                accumulator.errors as f64 / accumulator.total as f64 * 100.0
            } else {
                0.0
            };

            ServiceMetrics {
                service,
                total_requests: accumulator.total,
                errors: accumulator.errors,
                slow_requests: accumulator.slow,
                average_latency: average,
                p50: percentile(&accumulator.latencies, 50),
                p95: percentile(&accumulator.latencies, 95),
                p99: percentile(&accumulator.latencies, 99),
                max_latency,
                error_rate,
            }
        })
        .collect()
}
