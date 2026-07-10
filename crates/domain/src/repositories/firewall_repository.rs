use crate::value_objects::IpCidr;
use async_trait::async_trait;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirewallError {
    PermissionDenied(String),
    RuleCreationFailed(String),
    RuleCleanupFailed(String),
}

impl fmt::Display for FirewallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FirewallError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
            FirewallError::RuleCreationFailed(msg) => write!(f, "Rule creation failed: {}", msg),
            FirewallError::RuleCleanupFailed(msg) => write!(f, "Rule cleanup failed: {}", msg),
        }
    }
}

#[async_trait]
pub trait FirewallRepository {
    async fn apply_rules(
        &self,
        allow_cidrs: &[IpCidr],
        block_other: bool,
    ) -> Result<(), FirewallError>;

    async fn clear_rules(&self) -> Result<(), FirewallError>;

    async fn is_active(&self) -> Result<bool, FirewallError>;
}
