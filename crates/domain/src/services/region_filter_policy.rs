use crate::entities::ServerEndpoint;
use crate::value_objects::CloudProvider;

pub struct RegionFilterPolicy {
    allowed_providers: Vec<CloudProvider>,
    allowed_regions: Vec<String>,
}

impl RegionFilterPolicy {
    pub fn new(allowed_regions: Vec<String>) -> Self {
        Self {
            allowed_providers: vec![CloudProvider::Aws, CloudProvider::Google],
            allowed_regions,
        }
    }

    pub fn filter(&self, servers: Vec<ServerEndpoint>) -> Vec<ServerEndpoint> {
        servers
            .into_iter()
            .filter(|s| self.allowed_providers.contains(&s.provider))
            .filter(|s| self.allowed_regions.contains(&s.region.as_str().to_string()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_objects::RegionCode;

    fn make_server(region: &str) -> ServerEndpoint {
        ServerEndpoint::new(
            "1.2.3.0/24".parse().unwrap(),
            CloudProvider::Aws,
            RegionCode::new(region),
        )
    }

    #[test]
    fn test_filter_keeps_selected_regions() {
        let policy = RegionFilterPolicy::new(vec!["eu-north-1".into()]);
        let servers = vec![
            make_server("eu-north-1"),
            make_server("us-east-1"),
            make_server("eu-north-1"),
        ];
        let result = policy.filter(servers);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|s| s.region.as_str() == "eu-north-1"));
    }
}
