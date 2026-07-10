use crate::value_objects::{CloudProvider, IpCidr, RegionCode};
use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq)]
pub struct ServerEndpoint {
    pub cidr: IpCidr,
    pub provider: CloudProvider,
    pub region: RegionCode,
}

impl ServerEndpoint {
    pub fn new(cidr: IpCidr, provider: CloudProvider, region: RegionCode) -> Self {
        ServerEndpoint { cidr, provider, region }
    }

    pub fn contains(&self, ip: Ipv4Addr) -> bool {
        self.cidr.contains(ip)
    }

    pub fn repr_ips(&self) -> Vec<Ipv4Addr> {
        self.cidr.sample_ips(3)
    }
}
