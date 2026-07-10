use domain::entities::ServerEndpoint;
use domain::repositories::FetchError;
use domain::value_objects::{CloudProvider, IpCidr, RegionCode};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AwsIpRanges {
    prefixes: Vec<AwsPrefix>,
}

#[derive(Debug, Deserialize)]
struct AwsPrefix {
    ip_prefix: String,
    region: String,
    service: String,
}

pub(super) async fn fetch_aws_ranges(client: &reqwest::Client) -> Result<Vec<ServerEndpoint>, FetchError> {
    let url = "https://ip-ranges.amazonaws.com/ip-ranges.json";

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| FetchError::HttpError(e.to_string()))?;

    let body = resp
        .text()
        .await
        .map_err(|e| FetchError::HttpError(e.to_string()))?;

    let ranges: AwsIpRanges = serde_json::from_str(&body)
        .map_err(|e| FetchError::ParseError(e.to_string()))?;

    let mut endpoints = Vec::new();

    for p in ranges.prefixes {
        if p.service != "EC2" && p.service != "GLOBALACCELERATOR" {
            continue;
        }

        let cidr = match p.ip_prefix.parse::<IpCidr>() {
            Ok(c) => c,
            Err(_) => continue,
        };

        let region = RegionCode::new(p.region);

        endpoints.push(ServerEndpoint::new(cidr, CloudProvider::Aws, region));
    }

    Ok(endpoints)
}
