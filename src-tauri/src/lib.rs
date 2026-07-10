mod state;

use application::use_cases;
use state::AppState;

#[tauri::command]
fn get_regions(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let fetcher = &state.fetcher;
    let catalog = use_cases::fetch_cidrs::execute(fetcher);

    let mut all: Vec<String> = catalog
        .into_values()
        .flatten()
        .collect();
    all.sort();
    all.dedup();
    Ok(all)
}

#[tauri::command]
fn apply_region_lock(state: tauri::State<'_, AppState>, region: String) -> Result<(), String> {
    use_cases::apply_rules::execute(&state.fetcher, &state.firewall, &region)
}

#[tauri::command]
fn clear_region_lock(state: tauri::State<'_, AppState>) -> Result<(), String> {
    use_cases::clear_rules::execute(&state.firewall)
}

#[tauri::command]
fn get_status(state: tauri::State<'_, AppState>) -> bool {
    use_cases::get_status::execute(&state.firewall)
}

#[tauri::command]
fn ping_regions(
    state: tauri::State<'_, AppState>,
    regions: Vec<String>,
) -> Vec<(String, f64)> {
    use_cases::ping_regions::execute(&state.fetcher, &state.pinger, &regions)
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter("fortnite_region_lock=debug")
        .init();

    let app_state = AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            get_regions,
            apply_region_lock,
            clear_region_lock,
            get_status,
            ping_regions,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
