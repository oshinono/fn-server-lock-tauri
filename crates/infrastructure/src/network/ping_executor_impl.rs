use domain::repositories::{PingError, PingExecutor};
use domain::value_objects::PingResult;
use std::net::IpAddr;

pub struct TcpPingExecutor;

impl PingExecutor for TcpPingExecutor {
    fn ping(&self, address: &IpAddr) -> Result<PingResult, PingError> {
        let addr = *address;
        let rt = tokio::runtime::Handle::current();
        Ok(rt.block_on(super::surge_ping_service::ping_address(&addr)))
    }
}
