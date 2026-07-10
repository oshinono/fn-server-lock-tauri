use domain::entities::ServerEndpoint;
use domain::repositories::FetchError;
use domain::value_objects::{CloudProvider, IpCidr, RegionCode};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct GoogleIpRanges {
    prefixes: Vec<GooglePrefix>,
}

#[derive(Debug, Deserialize)]
struct GooglePrefix {
    #[serde(rename = "ipv4Prefix")]
    ipv4_prefix: Option<String>,
    scope: Option<String>,
    service: Option<String>,
}

pub(super) async fn fetch_google_ranges(client: &reqwest::Client) -> Result<Vec<ServerEndpoint>, FetchError> {
    let url = "https://www.gstatic.com/ipranges/cloud.json";

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| FetchError::HttpError(e.to_string()))?;

    let body = resp
        .text()
        .await
        .map_err(|e| FetchError::HttpError(e.to_string()))?;

    let ranges: GoogleIpRanges = serde_json::from_str(&body)
        .map_err(|e| FetchError::ParseError(e.to_string()))?;

    let mut endpoints = Vec::new();

    for p in ranges.prefixes {
        let ip_prefix = match p.ipv4_prefix {
            Some(v) => v,
            None => continue,
        };

        if p.service.map_or(false, |s| s != "compute") {
            continue;
        }

        let cidr = match ip_prefix.parse::<IpCidr>() {
            Ok(c) => c,
            Err(_) => continue,
        };

        let region = RegionCode::new(p.scope.unwrap_or_else(|| "unknown".to_string()));

        endpoints.push(ServerEndpoint::new(cidr, CloudProvider::Google, region));
    }

    Ok(endpoints)
}
