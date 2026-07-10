use crate::entities::ServerEndpoint;
use crate::value_objects::CloudProvider;

pub trait IpRangeFetcher {
    fn fetch(&self, provider: CloudProvider) -> Result<Vec<ServerEndpoint>, FetchError>;
}

#[derive(Debug)]
pub enum FetchError {
    Network(String),
    Parse(String),
}
