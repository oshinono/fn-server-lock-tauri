use domain::entities::ServerEndpoint;
use domain::value_objects::{CloudProvider, IpCidr, RegionCode};
use serde::Deserialize;

#[derive(Deserialize)]
struct AwsIpRanges {
    prefixes: Vec<AwsPrefix>,
}

#[derive(Deserialize)]
struct AwsPrefix {
    ip_prefix: Option<String>,
    region: String,
    service: String,
}

pub fn parse_aws(data: &str) -> Result<Vec<ServerEndpoint>, String> {
    let ranges: AwsIpRanges = serde_json::from_str(data).map_err(|e| e.to_string())?;
    let mut endpoints = Vec::new();

    for p in ranges.prefixes {
        if p.service != "EC2" && p.service != "GLOBAL" {
            continue;
        }
        let Some(ip_str) = p.ip_prefix else { continue };
        let cidr: IpCidr = ip_str.parse().map_err(|_| format!("invalid CIDR: {ip_str}"))?;
        endpoints.push(ServerEndpoint::new(
            cidr,
            CloudProvider::Aws,
            RegionCode::new(p.region),
        ));
    }

    Ok(endpoints)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_aws_basic() {
        let data = r#"{
            "prefixes": [
                {"ip_prefix": "1.2.3.0/24", "region": "eu-north-1", "service": "EC2"},
                {"ip_prefix": "4.5.6.0/24", "region": "us-east-1", "service": "EC2"},
                {"ip_prefix": "7.8.9.0/24", "region": "eu-north-1", "service": "S3"}
            ]
        }"#;
        let result = parse_aws(data).unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].region.as_str(), "eu-north-1");
        assert_eq!(result[1].region.as_str(), "us-east-1");
    }
}
