use crate::value_objects::{CloudProvider, RegionCode};
use std::net::IpAddr;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ActiveConnection {
    pub remote_ip: IpAddr,
    pub provider: Option<CloudProvider>,
    pub region: Option<RegionCode>,
    pub rtt: Option<Duration>,
}
