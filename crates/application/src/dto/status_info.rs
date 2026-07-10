use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusInfo {
    pub firewall_active: bool,
    pub allowed_region: Option<String>,
    pub blocked_connections: u64,
}
