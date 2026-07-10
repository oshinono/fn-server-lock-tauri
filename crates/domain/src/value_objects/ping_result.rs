use std::fmt;
use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq)]
pub struct PingResult {
    pub ip: Ipv4Addr,
    pub reachable: bool,
    pub rtt_ms: Option<f64>,
}

impl PingResult {
    pub fn new(ip: Ipv4Addr, reachable: bool, rtt_ms: Option<f64>) -> Self {
        PingResult { ip, reachable, rtt_ms }
    }

    pub fn unreachable(ip: Ipv4Addr) -> Self {
        PingResult {
            ip,
            reachable: false,
            rtt_ms: None,
        }
    }
}

impl fmt::Display for PingResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.reachable {
            write!(
                f,
                "{} reachable ({} ms)",
                self.ip,
                self.rtt_ms.map_or(0.0, |v| v)
            )
        } else {
            write!(f, "{} unreachable", self.ip)
        }
    }
}
