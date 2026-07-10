use domain::repositories::{FirewallRepository, FirewallError};

pub struct ClearFirewallRules<F: FirewallRepository> {
    firewall: F,
}

impl<F: FirewallRepository> ClearFirewallRules<F> {
    pub fn new(firewall: F) -> Self {
        ClearFirewallRules { firewall }
    }

    pub async fn execute(&self) -> Result<(), FirewallError> {
        self.firewall.clear_rules().await
    }
}
