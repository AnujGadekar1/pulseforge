use crate::models::LogEvent;
use crate::parser::parse_line;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct IngestionResult {
    pub events: Vec<LogEvent>,
    pub rejected: usize,
}

pub fn read_logs(path: &str) -> Result<IngestionResult, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open {path}: {e}"))?;

    let reader = BufReader::new(file);

    let mut events = Vec::new();
    let mut rejected = 0;

    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| format!("Failed reading line {}: {e}", index + 1))?;

        if line.trim().is_empty() {
            continue;
        }

        match parse_line(&line) {
            Ok(event) => events.push(event),
            Err(error) => {
                rejected += 1;
                eprintln!("[PARSER] Rejected line {}: {}", index + 1, error);
            }
        }
    }

    Ok(IngestionResult { events, rejected })
}
