use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl LogLevel {
    pub fn from_str(value: &str) -> Option<Self> {
        match value.to_ascii_uppercase().as_str() {
            "TRACE" => Some(Self::Trace),
            "DEBUG" => Some(Self::Debug),
            "INFO" => Some(Self::Info),
            "WARN" | "WARNING" => Some(Self::Warn),
            "ERROR" => Some(Self::Error),
            "FATAL" => Some(Self::Fatal),
            _ => None,
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone)]
pub struct LogEvent {
    pub timestamp: String,
    pub level: LogLevel,
    pub service: String,
    pub message: String,
    pub status_code: Option<u16>,
    pub latency_ms: Option<u32>,
}

impl LogEvent {
    pub fn new(
        timestamp: String,
        level: LogLevel,
        service: String,
        message: String,
        status_code: Option<u16>,
        latency_ms: Option<u32>,
    ) -> Self {
        Self {
            timestamp,
            level,
            service,
            message,
            status_code,
            latency_ms,
        }
    }

    pub fn is_error(&self) -> bool {
        matches!(self.level, LogLevel::Error | LogLevel::Fatal)
            || self
                .status_code
                .is_some_and(|status| (500..600).contains(&status))
    }

    pub fn is_slow(&self, threshold_ms: u32) -> bool {
        self.latency_ms
            .is_some_and(|latency| latency > threshold_ms)
    }
}
