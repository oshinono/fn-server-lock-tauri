use async_trait::async_trait;
use domain::repositories::{PingError, PingService};
use domain::value_objects::PingResult;
use std::net::Ipv4Addr;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};
use tokio::sync::OnceCell;

pub struct SurgePingService {
    client: OnceCell<Client>,
}

impl SurgePingService {
    pub fn new() -> Self {
        SurgePingService {
            client: OnceCell::new(),
        }
    }

    async fn get_client(&self) -> Result<&Client, PingError> {
        self.client
            .get_or_try_init(|| async { Client::new(&Config::default()) })
            .await
            .map_err(|e| PingError::NetworkError(format!("Failed to create ping client: {e}")))
    }
}

#[async_trait]
impl PingService for SurgePingService {
    async fn ping(&self, ip: Ipv4Addr, timeout_secs: u64) -> Result<PingResult, PingError> {
        let client = self.get_client().await?;

        let host = std::net::IpAddr::V4(ip);

        use std::time::Duration;

        let mut pinger = client
            .pinger(host, PingIdentifier(0))
            .await;

        match tokio::time::timeout(
            Duration::from_secs(timeout_secs),
            pinger.ping(PingSequence(0), &[0; 32]),
        )
        .await
        {
            Ok(Ok((_packet, dur))) => {
                let rtt = dur.as_secs_f64() * 1000.0;
                Ok(PingResult {
                    ip,
                    rtt_ms: Some(rtt),
                    reachable: true,
                })
            }
            Ok(Err(e)) => {
                tracing::warn!("Ping failed for {}: {:?}", ip, e);
                Ok(PingResult {
                    ip,
                    rtt_ms: None,
                    reachable: false,
                })
            }
            Err(_) => {
                tracing::warn!("Ping timeout for {}", ip);
                Ok(PingResult {
                    ip,
                    rtt_ms: None,
                    reachable: false,
                })
            }
        }
    }
}
