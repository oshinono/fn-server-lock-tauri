use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct PingResult {
    pub reachable: bool,
    pub rtt_ms: Option<f64>,
}

impl PingResult {
    pub fn reachable(rtt: Duration) -> Self {
        Self {
            reachable: true,
            rtt_ms: Some(rtt.as_secs_f64() * 1000.0),
        }
    }

    pub fn unreachable() -> Self {
        Self {
            reachable: false,
            rtt_ms: None,
        }
    }
}
