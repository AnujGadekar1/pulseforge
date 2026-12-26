mod analytics;
mod ingestion;
mod models;
mod parser;
mod processing;

use analytics::anomaly::{DetectionConfig, detect_anomalies};
use analytics::metrics::calculate_metrics;
use ingestion::read_logs;
use processing::process_parallel;
use std::thread;
use std::time::Instant;

fn main() {
    let application_start = Instant::now();

    println!();
    println!("==============================================================");
    println!("                  PULSEFORGE v0.2");
    println!("              RUST LOG ANALYTICS ENGINE");
    println!("==============================================================");

    // 1. LOG INGESTION
    println!("\n[1/4] LOG INGESTION");

    let ingestion_start = Instant::now();

    let result = match read_logs("logs/application.log") {
        Ok(result) => result,
        Err(error) => {
            eprintln!("[FATAL] Ingestion failed: {error}");
            std::process::exit(1);
        }
    };

    let events = result.events;
    let rejected = result.rejected;

    println!("Events loaded  : {}", events.len());
    println!("Rejected logs  : {}", rejected);
    println!("Ingestion time : {:?}", ingestion_start.elapsed());

    if events.is_empty() {
        println!("\nNo valid events found. Nothing to analyze.");
        return;
    }

    // Inspect the first event.
    if let Some(first) = events.first() {
        println!("\n[TRACE] First ingested event");
        println!("Timestamp : {}", first.timestamp);
        println!("Service   : {}", first.service);
        println!("Message   : {}", first.message);
    }

    // 2. PARALLEL PROCESSING
    println!("\n[2/4] PARALLEL PROCESSING");

    let available_workers = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let worker_count = available_workers.min(4).min(events.len());

    println!("Available CPUs  : {}", available_workers);
    println!("Workers selected: {}", worker_count);

    let processing_start = Instant::now();

    let reports = process_parallel(&events, worker_count);

    let processing_time = processing_start.elapsed();

    let mut processed = 0usize;
    let mut errors = 0usize;
    let mut slow = 0usize;

    println!("\n---------------- WORKER REPORTS ----------------");

    for report in &reports {
        println!(
            "Worker {:02} | Events: {:05} | Errors: {:04} | Slow: {:04}",
            report.worker_id, report.processed, report.errors, report.slow_requests
        );

        processed += report.processed;
        errors += report.errors;
        slow += report.slow_requests;
    }

    // 3. SERVICE-LEVEL ANALYTICS
    println!("\n[3/4] SERVICE-LEVEL ANALYTICS");

    let analytics_start = Instant::now();

    let service_metrics = calculate_metrics(&events);

    println!(
        "\n{:<18} {:>6} {:>6} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7}",
        "SERVICE", "EVENTS", "ERRORS", "SLOW", "AVG", "P50", "P95", "P99", "MAX"
    );

    println!("{}", "-".repeat(90));

    for service in &service_metrics {
        println!(
            "{:<18} {:>6} {:>6} {:>7} {:>7.1} {:>7} {:>7} {:>7} {:>7}",
            service.service,
            service.total_requests,
            service.errors,
            service.slow_requests,
            service.average_latency,
            service.p50,
            service.p95,
            service.p99,
            service.max_latency
        );
    }

    let analytics_time = analytics_start.elapsed();

    // 4. ANOMALY DETECTION
    println!("\n[4/4] ANOMALY DETECTION");

    let config = DetectionConfig::default();

    let anomalies = detect_anomalies(&service_metrics, &config);

    for anomaly in &anomalies {
        println!("\n[{}] {}", anomaly.status.as_str(), anomaly.service);

        if anomaly.reasons.is_empty() {
            println!("  No threshold violations detected.");
        } else {
            for reason in &anomaly.reasons {
                println!("  -> {}", reason);
            }
        }
    }

    let critical_count = anomalies
        .iter()
        .filter(|a| a.status.as_str() == "CRITICAL")
        .count();

    let warning_count = anomalies
        .iter()
        .filter(|a| a.status.as_str() == "WARNING")
        .count();

    let healthy_count = anomalies
        .iter()
        .filter(|a| a.status.as_str() == "HEALTHY")
        .count();

    // 5. GLOBAL SUMMARY
    let total_time = application_start.elapsed();

    let error_rate = if processed > 0 {
        errors as f64 / processed as f64 * 100.0
    } else {
        0.0
    };

    let latencies: Vec<u32> = events.iter().filter_map(|event| event.latency_ms).collect();

    let average_latency = if latencies.is_empty() {
        0.0
    } else {
        latencies.iter().map(|&v| v as u64).sum::<u64>() as f64 / latencies.len() as f64
    };

    println!("\n==============================================================");
    println!("                    EXECUTION SUMMARY");
    println!("==============================================================");

    println!("Total events processed : {}", processed);
    println!("Rejected records       : {}", rejected);
    println!("Error events           : {}", errors);
    println!("Slow requests          : {}", slow);
    println!("Global error rate      : {:.2}%", error_rate);
    println!("Average latency        : {:.2} ms", average_latency);

    println!("\n---------------- SERVICE HEALTH ----------------");

    println!("Healthy services       : {}", healthy_count);
    println!("Warning services       : {}", warning_count);
    println!("Critical services      : {}", critical_count);

    println!("\n---------------- PERFORMANCE -------------------");

    println!("Worker threads         : {}", reports.len());
    println!("Processing time        : {:?}", processing_time);
    println!("Analytics time         : {:?}", analytics_time);
    println!("Total execution        : {:?}", total_time);

    let throughput = processed as f64 / total_time.as_secs_f64().max(f64::EPSILON);

    println!("Overall throughput     : {:.0} events/sec", throughput);

    println!("\n[PULSEFORGE] Analysis completed successfully.");
    println!("==============================================================\n");
}
