use crate::analytics::metrics::ServiceMetrics;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
}

impl HealthStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Healthy => "HEALTHY",
            Self::Warning => "WARNING",
            Self::Critical => "CRITICAL",
        }
    }
}

#[derive(Debug)]
pub struct Anomaly {
    pub service: String,
    pub status: HealthStatus,
    pub reasons: Vec<String>,
}

pub struct DetectionConfig {
    pub warning_error_rate: f64,
    pub critical_error_rate: f64,
    pub warning_p95_ms: u32,
    pub critical_p95_ms: u32,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            warning_error_rate: 5.0,
            critical_error_rate: 20.0,
            warning_p95_ms: 250,
            critical_p95_ms: 500,
        }
    }
}

pub fn detect_anomalies(metrics: &[ServiceMetrics], config: &DetectionConfig) -> Vec<Anomaly> {
    metrics
        .iter()
        .map(|service| {
            let mut reasons = Vec::new();
            let mut status = HealthStatus::Healthy;

            if service.error_rate >= config.critical_error_rate {
                status = HealthStatus::Critical;

                reasons.push(format!("Critical error rate: {:.2}%", service.error_rate));
            } else if service.error_rate >= config.warning_error_rate {
                status = HealthStatus::Warning;

                reasons.push(format!("Elevated error rate: {:.2}%", service.error_rate));
            }

            if service.p95 >= config.critical_p95_ms {
                status = HealthStatus::Critical;

                reasons.push(format!("Critical P95 latency: {} ms", service.p95));
            } else if service.p95 >= config.warning_p95_ms {
                if status == HealthStatus::Healthy {
                    status = HealthStatus::Warning;
                }

                reasons.push(format!("Elevated P95 latency: {} ms", service.p95));
            }

            Anomaly {
                service: service.service.clone(),
                status,
                reasons,
            }
        })
        .collect()
}
