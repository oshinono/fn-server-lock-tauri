use domain::repositories::{FirewallController, IpRangeFetcher};
use domain::services::RegionFilterPolicy;
use domain::value_objects::CloudProvider;

pub fn execute(
    fetcher: &impl IpRangeFetcher,
    firewall: &impl FirewallController,
    region: &str,
) -> Result<(), String> {
    let mut all_servers = Vec::new();

    for provider in &[CloudProvider::Aws, CloudProvider::Google] {
        match fetcher.fetch(provider.clone()) {
            Ok(servers) => all_servers.extend(servers),
            Err(e) => tracing::warn!("Fetch {}: {:?}", provider.name(), e),
        }
    }

    let policy = RegionFilterPolicy::new(vec![region.to_string()]);
    let filtered = policy.filter(all_servers);

    let cidrs: Vec<_> = filtered.into_iter().map(|s| s.cidr).collect();

    if cidrs.is_empty() {
        return Err(format!("No CIDRs found for region '{region}'"));
    }

    tracing::info!("Applying {} CIDR rules for region {}", cidrs.len(), region);
    firewall
        .apply_rules(&cidrs, "")
        .map_err(|e| format!("Firewall error: {e:?}"))
}
