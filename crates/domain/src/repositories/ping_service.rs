use crate::value_objects::PingResult;
use std::net::IpAddr;

pub trait PingExecutor {
    fn ping(&self, address: &IpAddr) -> Result<PingResult, PingError>;
}

#[derive(Debug)]
pub enum PingError {
    Timeout,
    Io(String),
}
