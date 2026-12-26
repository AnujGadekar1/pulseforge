use crate::models::LogEvent;
use std::sync::mpsc;
use std::thread;

#[derive(Debug)]
pub struct WorkerReport {
    pub worker_id: usize,
    pub processed: usize,
    pub errors: usize,
    pub slow_requests: usize,
    pub total_latency: u64,
    pub max_latency: u32,
}

impl WorkerReport {
    fn new(worker_id: usize) -> Self {
        Self {
            worker_id,
            processed: 0,
            errors: 0,
            slow_requests: 0,
            total_latency: 0,
            max_latency: 0,
        }
    }
}

fn process_chunk(worker_id: usize, events: &[LogEvent]) -> WorkerReport {
    let mut report = WorkerReport::new(worker_id);

    for event in events {
        report.processed += 1;

        if event.is_error() {
            report.errors += 1;
        }

        if event.is_slow(250) {
            report.slow_requests += 1;
        }

        if let Some(latency) = event.latency_ms {
            report.total_latency += latency as u64;
            report.max_latency = report.max_latency.max(latency);
        }
    }

    report
}

pub fn process_parallel(events: &[LogEvent], worker_count: usize) -> Vec<WorkerReport> {
    if events.is_empty() || worker_count == 0 {
        return Vec::new();
    }

    let actual_workers = worker_count.min(events.len());
    let chunk_size = events.len().div_ceil(actual_workers);

    thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();

        for (index, chunk) in events.chunks(chunk_size).enumerate() {
            let sender = tx.clone();

            scope.spawn(move || {
                let report = process_chunk(index + 1, chunk);
                let _ = sender.send(report);
            });
        }

        drop(tx);

        let mut reports: Vec<WorkerReport> = rx.into_iter().collect();

        // Channel arrival order is nondeterministic.
        reports.sort_by_key(|report| report.worker_id);

        reports
    })
}
