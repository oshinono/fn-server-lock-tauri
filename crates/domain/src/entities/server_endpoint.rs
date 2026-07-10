use crate::value_objects::{CloudProvider, IpCidr, PingResult, RegionCode};
use std::net::IpAddr;

#[derive(Debug, Clone)]
pub struct ServerEndpoint {
    pub cidr: IpCidr,
    pub provider: CloudProvider,
    pub region: RegionCode,
    pub ping: Option<PingResult>,
}

impl ServerEndpoint {
    pub fn new(cidr: IpCidr, provider: CloudProvider, region: RegionCode) -> Self {
        Self {
            cidr,
            provider,
            region,
            ping: None,
        }
    }

    pub fn representative_ip(&self) -> IpAddr {
        self.cidr.first_addr()
    }
}
