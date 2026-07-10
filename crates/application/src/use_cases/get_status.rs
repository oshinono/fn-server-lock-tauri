use domain::repositories::FirewallController;

pub fn execute(firewall: &impl FirewallController) -> bool {
    firewall.is_active()
}
