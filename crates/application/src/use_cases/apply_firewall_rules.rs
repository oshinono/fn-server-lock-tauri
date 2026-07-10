use domain::entities::ServerEndpoint;
use domain::repositories::{FirewallRepository, FirewallError};
use domain::value_objects::IpCidr;
use domain::services::RegionFilterPolicy;

pub struct ApplyFirewallRules<F: FirewallRepository> {
    firewall: F,
    policy: RegionFilterPolicy,
}

impl<F: FirewallRepository> ApplyFirewallRules<F> {
    pub fn new(firewall: F, policy: RegionFilterPolicy) -> Self {
        ApplyFirewallRules { firewall, policy }
    }

    pub async fn execute(
        &self,
        endpoints: Vec<ServerEndpoint>,
        selected_regions: &[String],
    ) -> Result<(), FirewallError> {
        let region_codes: Vec<_> = selected_regions
            .iter()
            .map(|r| domain::value_objects::RegionCode::new(r.clone()))
            .collect();

        let allow_list = self.policy.build_allow_list(endpoints, &region_codes);
        let allow_cidrs: Vec<IpCidr> = allow_list.into_iter().map(|e| e.cidr).collect();

        self.firewall.apply_rules(&allow_cidrs, true).await
    }
}
