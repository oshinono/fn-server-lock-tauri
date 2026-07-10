use crate::entities::ServerEndpoint;
use crate::value_objects::RegionCode;

#[derive(Debug, Clone)]
pub struct RegionFilterPolicy {
    default_region: RegionCode,
}

impl RegionFilterPolicy {
    pub fn new(default_region: RegionCode) -> Self {
        RegionFilterPolicy { default_region }
    }

    pub fn default_region(&self) -> &RegionCode {
        &self.default_region
    }

    pub fn filter_by_region(
        &self,
        endpoints: Vec<ServerEndpoint>,
        region: &RegionCode,
    ) -> Vec<ServerEndpoint> {
        endpoints
            .into_iter()
            .filter(|e| e.region == *region)
            .collect()
    }

    pub fn build_allow_list(
        &self,
        all_endpoints: Vec<ServerEndpoint>,
        preferred_regions: &[RegionCode],
    ) -> Vec<ServerEndpoint> {
        let mut allowed: Vec<ServerEndpoint> = Vec::new();
        for region in preferred_regions {
            let matching: Vec<ServerEndpoint> = all_endpoints
                .iter()
                .filter(|e| e.region == *region)
                .cloned()
                .collect();
            allowed.extend(matching);
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_objects::CloudProvider;

    fn make_endpoint(cidr_str: &str, region: &str) -> ServerEndpoint {
        ServerEndpoint::new(
            cidr_str.parse().unwrap(),
            CloudProvider::Aws,
            RegionCode::new(region),
        )
    }

    #[test]
    fn test_filter_by_region() {
        let policy = RegionFilterPolicy::new(RegionCode::new("eu-north-1"));
        let endpoints = vec![
            make_endpoint("1.1.1.0/24", "eu-north-1"),
            make_endpoint("2.2.2.0/24", "us-east-1"),
        ];
        let filtered = policy.filter_by_region(endpoints, &RegionCode::new("eu-north-1"));
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].cidr.to_string(), "1.1.1.0/24");
    }

    #[test]
    fn test_build_allow_list_multiple_regions() {
        let policy = RegionFilterPolicy::new(RegionCode::new("eu-north-1"));
        let endpoints = vec![
            make_endpoint("1.1.1.0/24", "eu-north-1"),
            make_endpoint("2.2.2.0/24", "eu-west-1"),
            make_endpoint("3.3.3.0/24", "us-east-1"),
        ];
        let allowed = policy.build_allow_list(
            endpoints,
            &[
                RegionCode::new("eu-north-1"),
                RegionCode::new("eu-west-1"),
            ],
        );
        assert_eq!(allowed.len(), 2);
    }
}
