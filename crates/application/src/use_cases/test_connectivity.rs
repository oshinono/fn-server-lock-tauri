use domain::entities::ServerEndpoint;
use domain::repositories::{PingService, PingError};
use domain::value_objects::PingResult;

pub struct TestConnectivity<P: PingService> {
    pinger: P,
}

impl<P: PingService> TestConnectivity<P> {
    pub fn new(pinger: P) -> Self {
        TestConnectivity { pinger }
    }

    pub async fn execute(
        &self,
        endpoints: &[ServerEndpoint],
    ) -> Result<Vec<PingResult>, PingError> {
        let mut results = Vec::new();

        for ep in endpoints {
            let repr_ips = ep.repr_ips();
            for ip in repr_ips {
                match self.pinger.ping(ip, 5).await {
                    Ok(r) => results.push(r),
                    Err(e) => {
                        tracing::warn!("Connectivity test failed for {}: {:?}", ip, e);
                    }
                }
            }
        }

        Ok(results)
    }
}
