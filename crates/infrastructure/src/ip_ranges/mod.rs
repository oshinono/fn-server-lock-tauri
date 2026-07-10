mod aws;
mod google;

use domain::entities::ServerEndpoint;
use async_trait::async_trait;
use domain::repositories::{FetchError, IpRangeRepository};
use domain::value_objects::CloudProvider;

#[derive(Default)]
pub struct HttpIpRangeRepository {
    client: reqwest::Client,
}

impl HttpIpRangeRepository {
    pub fn new() -> Self {
        HttpIpRangeRepository {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .user_agent("routify/0.1")
                .build()
                .unwrap_or_default(),
        }
    }
}

#[async_trait]
impl IpRangeRepository for HttpIpRangeRepository {
    async fn fetch_ranges(&self, provider: CloudProvider) -> Result<Vec<ServerEndpoint>, FetchError> {
        match provider {
            CloudProvider::Aws => aws::fetch_aws_ranges(&self.client).await,
            CloudProvider::Google => google::fetch_google_ranges(&self.client).await,
        }
    }
}
