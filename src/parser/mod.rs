use crate::models::{LogEvent, LogLevel};

pub fn parse_line(line: &str) -> Result<LogEvent, String> {
    let mut parts = line.splitn(4, ' ');

    let timestamp = parts.next().ok_or("Missing timestamp")?;

    let level_text = parts.next().ok_or("Missing log level")?;

    let service = parts.next().ok_or("Missing service")?;

    let content = parts.next().ok_or("Missing message")?;

    if timestamp.is_empty() || service.is_empty() {
        return Err("Timestamp and service cannot be empty".into());
    }

    let level =
        LogLevel::from_str(level_text).ok_or_else(|| format!("Unknown log level: {level_text}"))?;

    let mut status_code = None;
    let mut latency_ms = None;
    let mut message_parts = Vec::new();

    for token in content.split_whitespace() {
        if let Some(value) = token.strip_prefix("status=") {
            if status_code.is_some() {
                return Err("Duplicate status field".into());
            }

            let parsed = value
                .parse::<u16>()
                .map_err(|_| "Invalid HTTP status code")?;

            if !(100..=599).contains(&parsed) {
                return Err("HTTP status must be between 100 and 599".into());
            }

            status_code = Some(parsed);
        } else if let Some(value) = token.strip_prefix("latency=") {
            if latency_ms.is_some() {
                return Err("Duplicate latency field".into());
            }

            let value = value.strip_suffix("ms").ok_or("Latency must end with ms")?;

            latency_ms = Some(value.parse::<u32>().map_err(|_| "Invalid latency value")?);
        } else {
            message_parts.push(token);
        }
    }

    if message_parts.is_empty() {
        return Err("Missing log message".into());
    }

    Ok(LogEvent::new(
        timestamp.to_string(),
        level,
        service.to_string(),
        message_parts.join(" "),
        status_code,
        latency_ms,
    ))
}
