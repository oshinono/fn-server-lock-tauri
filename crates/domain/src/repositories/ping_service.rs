use crate::value_objects::PingResult;
use async_trait::async_trait;
use std::fmt;
use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PingError {
    NetworkError(String),
    Timeout,
}

impl fmt::Display for PingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PingError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            PingError::Timeout => write!(f, "Timeout"),
        }
    }
}

#[async_trait]
pub trait PingService {
    async fn ping(
        &self,
        ip: Ipv4Addr,
        timeout_secs: u64,
    ) -> Result<PingResult, PingError>;
}
