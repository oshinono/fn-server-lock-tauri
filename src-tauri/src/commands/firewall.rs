use crate::AppState;
use domain::repositories::FirewallRepository;
use domain::services::RegionFilterPolicy;
use domain::value_objects::RegionCode;
use tauri::State;

#[tauri::command]
pub async fn apply_firewall_rules(
    state: State<'_, AppState>,
    selected_regions: Vec<String>,
) -> Result<(), String> {
    let cached = state.cached_endpoints.lock().await;
    let endpoints = cached
        .as_ref()
        .ok_or_else(|| "No cached endpoints. Call fetch_ip_ranges first.".to_string())?
        .clone();
    drop(cached);

    let policy = RegionFilterPolicy::new(RegionCode::new("eu-north-1"));

    let region_codes: Vec<RegionCode> = selected_regions
        .into_iter()
        .map(|r| RegionCode::new(r))
        .collect();

    let allow_list = policy.build_allow_list(endpoints, &region_codes);
    let allow_cidrs: Vec<_> = allow_list.into_iter().map(|e| e.cidr).collect();

    state
        .firewall_repo
        .apply_rules(&allow_cidrs, true)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn clear_firewall_rules(state: State<'_, AppState>) -> Result<(), String> {
    state
        .firewall_repo
        .clear_rules()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_firewall_status(state: State<'_, AppState>) -> Result<bool, String> {
    state
        .firewall_repo
        .is_active()
        .await
        .map_err(|e| e.to_string())
}
