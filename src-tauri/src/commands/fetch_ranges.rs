use crate::AppState;
use domain::repositories::IpRangeRepository;
use domain::value_objects::CloudProvider;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct ServerEndpointResponse {
    pub cidr: String,
    pub provider: String,
    pub region: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegionResponse {
    pub code: String,
    pub provider: String,
    pub count: usize,
}

#[tauri::command]
pub async fn fetch_ip_ranges(
    state: State<'_, AppState>,
) -> Result<Vec<ServerEndpointResponse>, String> {
    let mut all = Vec::new();
    for provider in CloudProvider::all() {
        let endpoints = state
            .ip_range_repo
            .fetch_ranges(provider)
            .await
            .map_err(|e| e.to_string())?;
        all.extend(endpoints);
    }

    let mut cached = state.cached_endpoints.lock().await;
    *cached = Some(all.clone());

    let resp: Vec<ServerEndpointResponse> = all
        .into_iter()
        .map(|ep| ServerEndpointResponse {
            cidr: ep.cidr.to_string(),
            provider: ep.provider.to_string(),
            region: ep.region.to_string(),
        })
        .collect();

    Ok(resp)
}

#[tauri::command]
pub async fn fetch_available_regions(
    state: State<'_, AppState>,
) -> Result<Vec<RegionResponse>, String> {
    let cached = state.cached_endpoints.lock().await;
    let endpoints = cached
        .as_ref()
        .ok_or_else(|| "No cached endpoints. Call fetch_ip_ranges first.".to_string())?
        .clone();

    let mut region_map: std::collections::BTreeMap<String, RegionResponse> =
        std::collections::BTreeMap::new();

    for ep in &endpoints {
        let key = format!("{}-{}", ep.region, ep.provider);
        region_map
            .entry(key)
            .and_modify(|r| r.count += 1)
            .or_insert(RegionResponse {
                code: ep.region.to_string(),
                provider: ep.provider.to_string(),
                count: 1,
            });
    }

    Ok(region_map.into_values().collect())
}
