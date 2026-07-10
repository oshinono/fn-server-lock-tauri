use async_trait::async_trait;
use domain::repositories::{FirewallError, FirewallRepository};
use domain::value_objects::IpCidr;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
mod platform {
    use super::*;
    use std::process::Command;

    pub struct WfpFirewall {
        active: AtomicBool,
    }

    impl WfpFirewall {
        pub fn new() -> Self {
            WfpFirewall {
                active: AtomicBool::new(false),
            }
        }
    }

    #[async_trait]
    impl FirewallRepository for WfpFirewall {
        async fn apply_rules(&self, allow_cidrs: &[IpCidr], _block_other: bool) -> Result<(), FirewallError> {
            let rule_name = "Routify Region Lock";

            // Delete existing rules first
            let _ = Command::new("netsh")
                .args(["advfirewall", "firewall", "delete", "rule", &format!("name={}", rule_name)])
                .output();

            for cidr in allow_cidrs {
                let cidr_str = cidr.to_string();
                let output = Command::new("netsh")
                    .args([
                        "advfirewall", "firewall", "add", "rule",
                        &format!("name={}", rule_name),
                        &format!("dir=out"),
                        &format!("remoteip={}", cidr_str),
                        &format!("protocol=udp"),
                        "action=allow",
                        "enable=yes",
                    ])
                    .output()
                    .map_err(|e| FirewallError::RuleCreationFailed(format!("netsh error: {}", e)))?;

                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(FirewallError::RuleCreationFailed(format!(
                        "netsh failed for {}: {}", cidr_str, stderr
                    )));
                }
            }

            self.active.store(true, Ordering::SeqCst);
            tracing::info!("Applied {} netsh allow rules", allow_cidrs.len());
            Ok(())
        }

        async fn clear_rules(&self) -> Result<(), FirewallError> {
            let output = Command::new("netsh")
                .args(["advfirewall", "firewall", "delete", "rule", "name=Routify Region Lock"])
                .output()
                .map_err(|e| FirewallError::RuleCleanupFailed(format!("netsh error: {}", e)))?;

            self.active.store(false, Ordering::SeqCst);
            tracing::info!("Cleared Routify firewall rules");
            Ok(())
        }

        async fn is_active(&self) -> Result<bool, FirewallError> {
            Ok(self.active.load(Ordering::SeqCst))
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub struct WfpFirewall {
        active: AtomicBool,
    }

    impl WfpFirewall {
        pub fn new() -> Self {
            WfpFirewall {
                active: AtomicBool::new(false),
            }
        }
    }

    #[async_trait]
    impl FirewallRepository for WfpFirewall {
        async fn apply_rules(&self, _cidrs: &[IpCidr], _block: bool) -> Result<(), FirewallError> {
            tracing::info!("Firewall stub (non-Windows)");
            Ok(())
        }
        async fn clear_rules(&self) -> Result<(), FirewallError> {
            tracing::info!("Firewall clear stub");
            Ok(())
        }
        async fn is_active(&self) -> Result<bool, FirewallError> {
            Ok(false)
        }
    }
}

pub use platform::WfpFirewall;
