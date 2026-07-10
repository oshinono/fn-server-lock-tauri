#![cfg(windows)]

use domain::repositories::{ConnectionCallback, ConnectionMonitor, MonitorError};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct WfpMonitor {
    running: Arc<AtomicBool>,
}

impl WfpMonitor {
    pub fn new() -> Self {
        Self { running: Arc::new(AtomicBool::new(false)) }
    }
}

impl ConnectionMonitor for WfpMonitor {
    fn start(&self, _callback: ConnectionCallback) -> Result<(), MonitorError> {
        let running = self.running.clone();
        running.store(true, Ordering::SeqCst);

        std::thread::spawn(move || {
            while running.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });

        Ok(())
    }

    fn stop(&self) -> Result<(), MonitorError> {
        self.running.store(false, Ordering::SeqCst);
        Ok(())
    }
}
