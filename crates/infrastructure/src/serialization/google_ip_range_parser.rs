use domain::entities::ServerEndpoint;
use domain::value_objects::{CloudProvider, IpCidr, RegionCode};
use serde::Deserialize;

#[derive(Deserialize)]
struct GoogleCloudJson {
    prefixes: Vec<GooglePrefix>,
}

#[derive(Deserialize)]
struct GooglePrefix {
    ipv4_prefix: Option<String>,
    scope: Option<String>,
    #[allow(dead_code)]
    service: Option<String>,
}

pub fn parse_cloud(data: &str) -> Result<Vec<ServerEndpoint>, String> {
    let ranges: GoogleCloudJson = serde_json::from_str(data).map_err(|e| e.to_string())?;
    let mut endpoints = Vec::new();

    for p in ranges.prefixes {
        let Some(ip_str) = p.ipv4_prefix else { continue };
        let cidr: IpCidr = ip_str.parse().map_err(|_| format!("invalid CIDR: {ip_str}"))?;
        let region = p
            .scope
            .unwrap_or_else(|| "global".into());
        endpoints.push(ServerEndpoint::new(
            cidr,
            CloudProvider::Google,
            RegionCode::new(region),
        ));
    }

    Ok(endpoints)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_google_basic() {
        let data = r#"{
            "prefixes": [
                {"ipv4_prefix": "10.0.0.0/24", "scope": "europe-north1", "service": "Compute Engine"},
                {"ipv4_prefix": "10.1.0.0/24", "scope": "us-central1", "service": "Compute Engine"}
            ]
        }"#;
        let result = parse_cloud(data).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].region.as_str(), "europe-north1");
        assert_eq!(result[1].region.as_str(), "us-central1");
    }
}
