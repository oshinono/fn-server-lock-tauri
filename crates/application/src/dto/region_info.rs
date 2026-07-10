use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionInfo {
    pub code: String,
    pub provider: String,
    pub cidr_count: usize,
    pub ping_ms: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionList {
    pub regions: Vec<RegionInfo>,
    pub fetched_at: String,
}
