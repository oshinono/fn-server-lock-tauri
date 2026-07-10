use domain::repositories::IpRangeFetcher;
use domain::value_objects::CloudProvider;
use std::collections::HashMap;

pub fn execute(fetcher: &impl IpRangeFetcher) -> HashMap<String, Vec<String>> {
    let mut catalog = HashMap::new();

    for provider in &[CloudProvider::Aws, CloudProvider::Google] {
        match fetcher.fetch(provider.clone()) {
            Ok(endpoints) => {
                let mut regions: Vec<String> = endpoints
                    .into_iter()
                    .map(|e| e.region.as_str().to_string())
                    .collect();
                regions.sort();
                regions.dedup();
                catalog.insert(provider.name().to_string(), regions);
            }
            Err(e) => {
                tracing::warn!("Failed to fetch {} regions: {:?}", provider.name(), e);
                catalog.insert(provider.name().to_string(), vec![]);
            }
        }
    }

    catalog
}
