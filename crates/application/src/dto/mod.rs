use domain::value_objects::PingResult;
use domain::entities::ServerEndpoint;

#[derive(Debug, Clone)]
pub struct ServerInfo {
    pub cidr: String,
    pub provider: String,
    pub region: String,
    pub rtt_ms: Option<f64>,
    pub reachable: bool,
}

impl ServerInfo {
    pub fn from_endpoint(ep: &ServerEndpoint, ping: Option<&PingResult>) -> Self {
        ServerInfo {
            cidr: ep.cidr.to_string(),
            provider: ep.provider.to_string(),
            region: ep.region.to_string(),
            rtt_ms: ping.and_then(|p| if p.reachable { p.rtt_ms } else { None }),
            reachable: ping.map_or(false, |p| p.reachable),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ActiveConnectionInfo {
    pub remote_ip: String,
    pub remote_port: u16,
    pub local_port: u16,
    pub provider: Option<String>,
    pub region: Option<String>,
}
