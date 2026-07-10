use domain::entities::ServerEndpoint;
use domain::value_objects::CloudProvider;
use crate::serialization::{aws_ip_range_parser, google_ip_range_parser};

const AWS_URL: &str = "https://ip-ranges.amazonaws.com/ip-ranges.json";
const GOOGLE_CLOUD_URL: &str = "https://www.gstatic.com/ipranges/cloud.json";

pub async fn fetch(provider: CloudProvider) -> Result<Vec<ServerEndpoint>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("client build: {e}"))?;

    match provider {
        CloudProvider::Aws => {
            let body = client.get(AWS_URL)
                .send()
                .await
                .map_err(|e| format!("AWS fetch: {e}"))?
                .text()
                .await
                .map_err(|e| format!("AWS body: {e}"))?;
            aws_ip_range_parser::parse_aws(&body)
        }
        CloudProvider::Google => {
            let body = client.get(GOOGLE_CLOUD_URL)
                .send()
                .await
                .map_err(|e| format!("Google fetch: {e}"))?
                .text()
                .await
                .map_err(|e| format!("Google body: {e}"))?;
            google_ip_range_parser::parse_cloud(&body)
        }
    }
}
