use domain::entities::ServerEndpoint;
use domain::repositories::{IpRangeRepository, FetchError};
use domain::value_objects::CloudProvider;

pub struct FetchIpRanges<R: IpRangeRepository> {
    repo: R,
}

impl<R: IpRangeRepository> FetchIpRanges<R> {
    pub fn new(repo: R) -> Self {
        FetchIpRanges { repo }
    }

    pub async fn execute(&self, provider: CloudProvider) -> Result<Vec<ServerEndpoint>, FetchError> {
        self.repo.fetch_ranges(provider).await
    }

    pub async fn execute_all(&self) -> Result<Vec<ServerEndpoint>, FetchError> {
        let mut all = Vec::new();
        for provider in CloudProvider::all() {
            let endpoints = self.repo.fetch_ranges(provider).await?;
            all.extend(endpoints);
        }
        Ok(all)
    }
}
