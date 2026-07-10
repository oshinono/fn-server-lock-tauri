use domain::entities::ServerEndpoint;
use domain::repositories::{IpRangeFetcher, PingExecutor};
use domain::services::PingRankingService;
use domain::value_objects::CloudProvider;

pub fn execute(
    fetcher: &impl IpRangeFetcher,
    pinger: &impl PingExecutor,
    region_codes: &[String],
) -> Vec<(String, f64)> {
    let mut all_servers = Vec::new();

    for provider in &[CloudProvider::Aws, CloudProvider::Google] {
        if let Ok(servers) = fetcher.fetch(provider.clone()) {
            all_servers.extend(servers);
        }
    }

    let mut results: Vec<(String, f64)> = Vec::new();

    for code in region_codes {
        let servers: Vec<ServerEndpoint> = all_servers
            .iter()
            .filter(|s| s.region.as_str() == code.as_str())
            .cloned()
            .collect();

        if servers.is_empty() {
            continue;
        }

        let mut pinged: Vec<_> = servers
            .into_iter()
            .map(|mut s| {
                let ip = s.representative_ip();
                let result = pinger.ping(&ip);
                s.ping = result.ok();
                s
            })
            .collect();

        PingRankingService::sort_by_rtt(&mut pinged);

        if let Some(best) = pinged.first() {
            if let Some(rtt) = best.ping.as_ref().and_then(|p| p.rtt_ms) {
                results.push((code.to_string(), rtt));
            }
        }
    }

    results.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    results
}
