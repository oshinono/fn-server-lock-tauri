use std::fs::OpenOptions;
use std::path::PathBuf;

pub fn init() {
    tracing_subscriber::fmt()
        .with_env_filter("fortnite_region_lock=debug,infrastructure=debug")
        .with_target(true)
        .init();
}

pub fn init_with_file(log_dir: PathBuf) {
    std::fs::create_dir_all(&log_dir).ok();
    let log_file = log_dir.join("session.log");

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .expect("failed to open log file");

    tracing_subscriber::fmt()
        .with_env_filter("fortnite_region_lock=debug")
        .with_writer(move || file.try_clone().unwrap())
        .with_ansi(false)
        .init();
}
