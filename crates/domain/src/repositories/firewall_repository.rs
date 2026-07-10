use crate::value_objects::IpCidr;

pub trait FirewallController {
    fn apply_rules(&self, cidrs: &[IpCidr], app_path: &str) -> Result<(), FirewallError>;
    fn clear_rules(&self) -> Result<(), FirewallError>;
    fn is_active(&self) -> bool;
}

#[derive(Debug)]
pub enum FirewallError {
    Api(String),
    Permission(String),
}
