pub mod ip_range_fetcher_impl;
pub mod ping_executor_impl;
pub mod reqwest_ip_range_fetcher;
pub mod surge_ping_service;

#[cfg(windows)]
pub mod wfp_firewall_repository;
#[cfg(windows)]
pub mod wfp_connection_monitor;

#[cfg(not(windows))]
pub mod wfp_firewall_repository {
    use domain::repositories::FirewallController;
    use domain::value_objects::IpCidr;

    pub struct StubFirewall;

    impl FirewallController for StubFirewall {
        fn apply_rules(&self, _cidrs: &[IpCidr], _app_path: &str) -> Result<(), domain::repositories::FirewallError> {
            Ok(())
        }

        fn clear_rules(&self) -> Result<(), domain::repositories::FirewallError> {
            Ok(())
        }

        fn is_active(&self) -> bool { false }
    }
}

#[cfg(not(windows))]
pub mod wfp_connection_monitor {
    use domain::repositories::{ConnectionCallback, ConnectionMonitor, MonitorError};

    pub struct StubMonitor;

    impl ConnectionMonitor for StubMonitor {
        fn start(&self, _callback: ConnectionCallback) -> Result<(), MonitorError> {
            Ok(())
        }

        fn stop(&self) -> Result<(), MonitorError> {
            Ok(())
        }
    }
}
