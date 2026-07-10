use domain::repositories::FirewallController;

pub fn execute(firewall: &impl FirewallController) -> Result<(), String> {
    firewall
        .clear_rules()
        .map_err(|e| format!("Clear rules error: {e:?}"))
}
