use infrastructure::network::ip_range_fetcher_impl::HttpIpRangeFetcher;
use infrastructure::network::ping_executor_impl::TcpPingExecutor;

#[cfg(windows)]
type FirewallImpl = infrastructure::network::wfp_firewall_repository::WfpFirewall;
#[cfg(not(windows))]
type FirewallImpl = infrastructure::network::wfp_firewall_repository::StubFirewall;

pub struct AppState {
    pub fetcher: HttpIpRangeFetcher,
    pub firewall: FirewallImpl,
    pub pinger: TcpPingExecutor,
}

impl AppState {
    #[cfg(windows)]
    pub fn new() -> Self {
        Self {
            fetcher: HttpIpRangeFetcher,
            firewall: infrastructure::network::wfp_firewall_repository::WfpFirewall::new(),
            pinger: TcpPingExecutor,
        }
    }

    #[cfg(not(windows))]
    pub fn new() -> Self {
        Self {
            fetcher: HttpIpRangeFetcher,
            firewall: infrastructure::network::wfp_firewall_repository::StubFirewall,
            pinger: TcpPingExecutor,
        }
    }
}
