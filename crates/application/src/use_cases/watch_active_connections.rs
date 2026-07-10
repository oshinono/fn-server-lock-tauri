use domain::entities::{ServerEndpoint, ActiveConnection};
use domain::repositories::{ConnectionMonitor, MonitorError};

pub struct WatchActiveConnections<M: ConnectionMonitor> {
    monitor: M,
}

impl<M: ConnectionMonitor> WatchActiveConnections<M> {
    pub fn new(monitor: M) -> Self {
        WatchActiveConnections { monitor }
    }

    pub async fn execute(
        &self,
        process_name: &str,
        ports: &[u16],
        endpoints: &[ServerEndpoint],
    ) -> Result<Vec<ActiveConnection>, MonitorError> {
        let mut conns = self.monitor.get_active_connections(process_name, ports).await?;

        for conn in &mut conns {
            for ep in endpoints {
                if ep.contains(conn.remote_ip) {
                    conn.provider = Some(ep.provider);
                    conn.region = Some(ep.region.to_string());
                    break;
                }
            }
        }

        Ok(conns)
    }
}
