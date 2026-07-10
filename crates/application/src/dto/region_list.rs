use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionCatalog {
    pub providers: HashMap<String, Vec<String>>,
}
