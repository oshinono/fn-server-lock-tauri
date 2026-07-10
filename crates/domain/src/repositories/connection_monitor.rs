use crate::entities::ActiveConnection;
use async_trait::async_trait;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MonitorError {
    PermissionDenied(String),
    QueryFailed(String),
}

impl fmt::Display for MonitorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MonitorError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
            MonitorError::QueryFailed(msg) => write!(f, "Query failed: {}", msg),
        }
    }
}

#[async_trait]
pub trait ConnectionMonitor {
    async fn get_active_connections(
        &self,
        process_name: &str,
        ports: &[u16],
    ) -> Result<Vec<ActiveConnection>, MonitorError>;
}
