use domain::repositories::ConnectionMonitor;
use infrastructure::connection_monitor::WindowsConnectionMonitor;
use serde::Serialize;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};

use crate::AppState;

pub const FORTNITE_PORTS: &[u16] = &[
    5796, 5797, 5798, 5799, 50000, 50001, 50002, 50003, 50004, 50005, 50006, 50007, 50008, 50009,
    50010,
];
pub const PROCESS_NAME: &str = "FortniteClient-Win64-Shipping";

#[derive(Debug, Clone, Serialize)]
pub struct ActiveConnectionEvent {
    pub remote_ip: String,
    pub remote_port: u16,
    pub local_port: u16,
    pub provider: Option<String>,
    pub region: Option<String>,
}

#[tauri::command]
pub async fn start_monitoring(
    state: State<'_, AppState>,
    app_handle: AppHandle,
) -> Result<(), String> {
    if state.monitoring_active.load(Ordering::SeqCst) {
        return Err("Monitoring already active".into());
    }

    state.monitoring_active.store(true, Ordering::SeqCst);
    let active_flag = Arc::clone(&state.monitoring_active);
    let monitor = WindowsConnectionMonitor::new();

    tokio::spawn(async move {
        while active_flag.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_secs(2)).await;

            let conns = match monitor
                .get_active_connections(PROCESS_NAME, FORTNITE_PORTS)
                .await
            {
                Ok(c) => c,
                Err(e) => {
                    tracing::warn!("Monitor error: {:?}", e);
                    continue;
                }
            };

            let events: Vec<ActiveConnectionEvent> = conns
                .into_iter()
                .map(|c| ActiveConnectionEvent {
                    remote_ip: c.remote_ip.to_string(),
                    remote_port: c.remote_port,
                    local_port: c.local_port,
                    provider: c.provider.map(|p| p.to_string()),
                    region: c.region.clone(),
                })
                .collect();

            let _ = app_handle.emit("active-connections", &events);
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn stop_monitoring(state: State<'_, AppState>) -> Result<(), String> {
    state.monitoring_active.store(false, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub async fn get_active_connections(
    state: State<'_, AppState>,
) -> Result<Vec<ActiveConnectionEvent>, String> {
    let conns = state
        .connection_monitor
        .get_active_connections(PROCESS_NAME, FORTNITE_PORTS)
        .await
        .map_err(|e| e.to_string())?;

    Ok(conns
        .into_iter()
        .map(|c| ActiveConnectionEvent {
            remote_ip: c.remote_ip.to_string(),
            remote_port: c.remote_port,
            local_port: c.local_port,
            provider: c.provider.map(|p| p.to_string()),
            region: c.region.clone(),
        })
        .collect())
}
