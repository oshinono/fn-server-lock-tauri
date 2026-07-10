use crate::entities::ServerEndpoint;
use crate::value_objects::PingResult;
use std::net::Ipv4Addr;

#[derive(Debug, Clone)]
pub struct PingRankingService;

impl PingRankingService {
    pub fn rank_by_rtt(
        &self,
        endpoints: Vec<ServerEndpoint>,
        results: Vec<PingResult>,
    ) -> Vec<(ServerEndpoint, Vec<PingResult>)> {
        let result_map: std::collections::HashMap<Ipv4Addr, PingResult> = results
            .into_iter()
            .map(|r| (r.ip, r))
            .collect();

        let mut ranked: Vec<(ServerEndpoint, Vec<PingResult>)> = endpoints
            .into_iter()
            .map(|ep| {
                let ips = ep.repr_ips();
                let pings: Vec<PingResult> = ips
                    .iter()
                    .filter_map(|ip| result_map.get(ip).cloned())
                    .collect();
                (ep, pings)
            })
            .collect();

        ranked.sort_by(|a, b| {
            let avg_a = Self::avg_rtt(&a.1);
            let avg_b = Self::avg_rtt(&b.1);
            avg_a
                .partial_cmp(&avg_b)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        ranked
    }

    fn avg_rtt(results: &[PingResult]) -> f64 {
        let reachable: Vec<f64> = results
            .iter()
            .filter(|r| r.reachable)
            .filter_map(|r| r.rtt_ms)
            .collect();
        if reachable.is_empty() {
            return f64::MAX;
        }
        reachable.iter().sum::<f64>() / reachable.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_objects::{CloudProvider, RegionCode};

    #[test]
    fn test_rank_by_rtt() {
        let service = PingRankingService;
        let endpoints = vec![
            ServerEndpoint::new(
                "10.0.0.0/24".parse().unwrap(),
                CloudProvider::Aws,
                RegionCode::new("eu-north-1"),
            ),
            ServerEndpoint::new(
                "10.0.1.0/24".parse().unwrap(),
                CloudProvider::Aws,
                RegionCode::new("us-east-1"),
            ),
        ];

        let results = vec![
            PingResult::new("10.0.0.1".parse().unwrap(), true, Some(10.0)),
            PingResult::new("10.0.1.1".parse().unwrap(), true, Some(50.0)),
        ];

        let ranked = service.rank_by_rtt(endpoints, results);
        assert_eq!(ranked.len(), 2);
        assert!(ranked[0].0.region.as_str() == "eu-north-1");
        assert!(ranked[1].0.region.as_str() == "us-east-1");
    }
}
