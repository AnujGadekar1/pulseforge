use pulseforge::models::LogLevel;
use pulseforge::parser::parse_line;

#[test]
fn parses_valid_log() {
    let line = "2026-12-26T09:00:01 INFO auth-service Request completed status=200 latency=45ms";

    let event = parse_line(line).unwrap();

    assert_eq!(event.service, "auth-service");
    assert_eq!(event.level, LogLevel::Info);
    assert_eq!(event.status_code, Some(200));
    assert_eq!(event.latency_ms, Some(45));
}

#[test]
fn detects_invalid_log_level() {
    let line = "2026-12-26T09:00:01 UNKNOWN auth-service Failed";

    assert!(parse_line(line).is_err());
}

#[test]
fn rejects_invalid_http_status() {
    let line = "2026-12-26T09:00:01 INFO auth-service Failed status=999";

    assert!(parse_line(line).is_err());
}

#[test]
fn detects_error_event() {
    let line = "2026-12-26T09:00:01 INFO payment-service Failed status=503 latency=420ms";

    let event = parse_line(line).unwrap();

    assert!(event.is_error());
}
