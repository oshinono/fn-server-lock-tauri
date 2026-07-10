mod commands;

use domain::entities::ServerEndpoint;
use infrastructure::connection_monitor::WindowsConnectionMonitor;
use infrastructure::firewall::WfpFirewall;
use infrastructure::ip_ranges::HttpIpRangeRepository;
use infrastructure::ping::SurgePingService;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub ip_range_repo: HttpIpRangeRepository,
    pub firewall_repo: WfpFirewall,
    pub ping_service: SurgePingService,
    pub connection_monitor: WindowsConnectionMonitor,
    pub monitoring_active: Arc<AtomicBool>,
    pub cached_endpoints: Mutex<Option<Vec<ServerEndpoint>>>,
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            ip_range_repo: HttpIpRangeRepository::new(),
            firewall_repo: WfpFirewall::new(),
            ping_service: SurgePingService::new(),
            connection_monitor: WindowsConnectionMonitor::new(),
            monitoring_active: Arc::new(AtomicBool::new(false)),
            cached_endpoints: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::fetch_ip_ranges,
            commands::fetch_available_regions,
            commands::apply_firewall_rules,
            commands::clear_firewall_rules,
            commands::get_firewall_status,
            commands::ping_endpoint,
            commands::start_monitoring,
            commands::stop_monitoring,
            commands::get_active_connections,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
