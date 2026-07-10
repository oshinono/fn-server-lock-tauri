use crate::AppState;
use domain::repositories::PingService;
use serde::Serialize;
use std::net::Ipv4Addr;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct PingResultResponse {
    pub ip: String,
    pub reachable: bool,
    pub rtt_ms: Option<f64>,
}

#[tauri::command]
pub async fn ping_endpoint(
    state: State<'_, AppState>,
    ip: String,
) -> Result<PingResultResponse, String> {
    let addr: Ipv4Addr = ip.parse().map_err(|e| format!("Invalid IP: {}", e))?;
    let result = state
        .ping_service
        .ping(addr, 5)
        .await
        .map_err(|e| e.to_string())?;

    Ok(PingResultResponse {
        ip: result.ip.to_string(),
        reachable: result.reachable,
        rtt_ms: result.rtt_ms,
    })
}
