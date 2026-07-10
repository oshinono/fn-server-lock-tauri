use crate::entities::ServerEndpoint;

pub struct PingRankingService;

impl PingRankingService {
    pub fn sort_by_rtt(servers: &mut [ServerEndpoint]) {
        servers.sort_by(|a, b| {
            let a_rtt = a.ping.as_ref().and_then(|p| p.rtt_ms).unwrap_or(f64::MAX);
            let b_rtt = b.ping.as_ref().and_then(|p| p.rtt_ms).unwrap_or(f64::MAX);
            a_rtt.partial_cmp(&b_rtt).unwrap_or(std::cmp::Ordering::Equal)
        });
    }
}
