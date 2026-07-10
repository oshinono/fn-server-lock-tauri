use crate::value_objects::CloudProvider;
use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveConnection {
    pub remote_ip: Ipv4Addr,
    pub remote_port: u16,
    pub local_port: u16,
    pub provider: Option<CloudProvider>,
    pub region: Option<String>,
    pub rtt_ms: Option<f64>,
}

impl ActiveConnection {
    pub fn new(remote_ip: Ipv4Addr, remote_port: u16, local_port: u16) -> Self {
        ActiveConnection {
            remote_ip,
            remote_port,
            local_port,
            provider: None,
            region: None,
            rtt_ms: None,
        }
    }
}
