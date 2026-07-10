use domain::entities::ServerEndpoint;
use domain::repositories::{FetchError, IpRangeFetcher};
use domain::value_objects::CloudProvider;

pub struct HttpIpRangeFetcher;

impl IpRangeFetcher for HttpIpRangeFetcher {
    fn fetch(&self, provider: CloudProvider) -> Result<Vec<ServerEndpoint>, FetchError> {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(super::reqwest_ip_range_fetcher::fetch(provider))
            .map_err(|e| FetchError::Network(e))
    }
}
