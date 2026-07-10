use domain::entities::ServerEndpoint;
use domain::repositories::{PingService, PingError};
use domain::value_objects::PingResult;
use domain::services::PingRankingService;

pub struct PingAllServers<P: PingService> {
    pinger: P,
    ranking: PingRankingService,
}

impl<P: PingService> PingAllServers<P> {
    pub fn new(pinger: P) -> Self {
        PingAllServers {
            pinger,
            ranking: PingRankingService,
        }
    }

    pub async fn execute(
        &self,
        endpoints: Vec<ServerEndpoint>,
        timeout_secs: u64,
    ) -> Result<Vec<(ServerEndpoint, Vec<PingResult>)>, PingError> {
        let mut results = Vec::new();

        for ep in &endpoints {
            let repr_ips = ep.repr_ips();
            for ip in repr_ips {
                match self.pinger.ping(ip, timeout_secs).await {
                    Ok(r) => results.push(r),
                    Err(e) => {
                        tracing::warn!("Ping failed for {}: {:?}", ip, e);
                    }
                }
            }
        }

        Ok(self.ranking.rank_by_rtt(endpoints, results))
    }
}
