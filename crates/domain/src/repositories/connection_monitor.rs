use crate::entities::ActiveConnection;

pub type ConnectionCallback = Box<dyn Fn(ActiveConnection) + Send>;

pub trait ConnectionMonitor {
    fn start(&self, callback: ConnectionCallback) -> Result<(), MonitorError>;
    fn stop(&self) -> Result<(), MonitorError>;
}

#[derive(Debug)]
pub enum MonitorError {
    Api(String),
    Permission(String),
}
