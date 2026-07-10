use domain::value_objects::PingResult;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

const DEFAULT_PING_PORT: u16 = 443;
const PING_TIMEOUT: Duration = Duration::from_secs(3);

pub async fn ping_address(addr: &IpAddr) -> PingResult {
    ping_port(addr, DEFAULT_PING_PORT).await
}

pub async fn ping_port(addr: &IpAddr, port: u16) -> PingResult {
    let socket_addr = SocketAddr::new(*addr, port);
    let start = std::time::Instant::now();

    match timeout(PING_TIMEOUT, TcpStream::connect(socket_addr)).await {
        Ok(Ok(_)) => PingResult::reachable(start.elapsed()),
        _ => PingResult::unreachable(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[tokio::test]
    async fn test_ping_unreachable_ip() {
        let ip = IpAddr::V4(Ipv4Addr::new(10, 255, 255, 1));
        let result = ping_address(&ip).await;
        assert!(!result.reachable);
    }
}
