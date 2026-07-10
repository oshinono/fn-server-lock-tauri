use crate::entities::ServerEndpoint;
use crate::value_objects::CloudProvider;
use async_trait::async_trait;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    HttpError(String),
    ParseError(String),
    CacheError(String),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::HttpError(msg) => write!(f, "HTTP error: {}", msg),
            FetchError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            FetchError::CacheError(msg) => write!(f, "Cache error: {}", msg),
        }
    }
}

#[async_trait]
pub trait IpRangeRepository {
    async fn fetch_ranges(
        &self,
        provider: CloudProvider,
    ) -> Result<Vec<ServerEndpoint>, FetchError>;
}
