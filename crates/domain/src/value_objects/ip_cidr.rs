use std::fmt;
use std::net::Ipv4Addr;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IpCidr {
    network: Ipv4Addr,
    prefix_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CidrError {
    InvalidFormat(String),
    InvalidPrefix(u8),
}

impl FromStr for IpCidr {
    type Err = CidrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() != 2 {
            return Err(CidrError::InvalidFormat(s.to_string()));
        }

        let network: Ipv4Addr = parts[0]
            .parse()
            .map_err(|_| CidrError::InvalidFormat(s.to_string()))?;

        let prefix_len: u8 = parts[1]
            .parse()
            .map_err(|_| CidrError::InvalidFormat(s.to_string()))?;

        if prefix_len > 32 {
            return Err(CidrError::InvalidPrefix(prefix_len));
        }

        let masked = u32_to_ip(ip_to_u32(network) & prefix_mask(prefix_len));
        Ok(IpCidr {
            network: masked,
            prefix_len,
        })
    }
}

impl IpCidr {
    pub fn new(network: Ipv4Addr, prefix_len: u8) -> Result<Self, CidrError> {
        if prefix_len > 32 {
            return Err(CidrError::InvalidPrefix(prefix_len));
        }
        let masked = u32_to_ip(ip_to_u32(network) & prefix_mask(prefix_len));
        Ok(IpCidr {
            network: masked,
            prefix_len,
        })
    }

    pub fn network(&self) -> Ipv4Addr {
        self.network
    }

    pub fn prefix_len(&self) -> u8 {
        self.prefix_len
    }

    pub fn contains(&self, ip: Ipv4Addr) -> bool {
        let ip_u32 = ip_to_u32(ip);
        let net_u32 = ip_to_u32(self.network);
        let mask = prefix_mask(self.prefix_len);
        (ip_u32 & mask) == net_u32
    }

    pub fn first_addr(&self) -> Ipv4Addr {
        self.network
    }

    pub fn last_addr(&self) -> Ipv4Addr {
        let net = ip_to_u32(self.network);
        let host_bits = 32u32.wrapping_sub(self.prefix_len as u32);
        u32_to_ip(net | (if host_bits >= 32 { 0 } else { (1u64 << host_bits) as u32 - 1 }))
    }

    pub fn sample_ips(&self, count: usize) -> Vec<Ipv4Addr> {
        let total = self.host_count();
        if total == 0 {
            return vec![self.network];
        }
        let step = (total / count as u32).max(1);
        (0..count)
            .map(|i| {
                let offset = (i as u32 * step).min(total - 1);
                u32_to_ip(ip_to_u32(self.network) + offset)
            })
            .collect()
    }

    fn host_count(&self) -> u32 {
        if self.prefix_len >= 31 {
            return 1;
        }
        let host_bits = 32 - self.prefix_len;
        (1u32 << host_bits) - 2
    }
}

fn ip_to_u32(ip: Ipv4Addr) -> u32 {
    u32::from(ip)
}

fn u32_to_ip(val: u32) -> Ipv4Addr {
    Ipv4Addr::from(val)
}

fn prefix_mask(len: u8) -> u32 {
    if len == 0 {
        return 0;
    }
    (!0u32) << (32u32.saturating_sub(len as u32))
}

impl fmt::Display for IpCidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.network, self.prefix_len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid() {
        let cidr: IpCidr = "10.0.0.0/24".parse().unwrap();
        assert_eq!(cidr.network(), Ipv4Addr::new(10, 0, 0, 0));
        assert_eq!(cidr.prefix_len(), 24);
    }

    #[test]
    fn test_parse_without_prefix() {
        let result: Result<IpCidr, _> = "10.0.0.0".parse();
        assert!(result.is_err());
    }

    #[test]
    fn test_contains() {
        let cidr: IpCidr = "192.168.1.0/24".parse().unwrap();
        assert!(cidr.contains(Ipv4Addr::new(192, 168, 1, 50)));
        assert!(!cidr.contains(Ipv4Addr::new(192, 168, 2, 50)));
    }

    #[test]
    fn test_first_last_addr() {
        let cidr: IpCidr = "10.0.0.0/24".parse().unwrap();
        assert_eq!(cidr.first_addr(), Ipv4Addr::new(10, 0, 0, 0));
        assert_eq!(cidr.last_addr(), Ipv4Addr::new(10, 0, 0, 255));
    }

    #[test]
    fn test_display() {
        let cidr: IpCidr = "172.16.0.0/16".parse().unwrap();
        assert_eq!(cidr.to_string(), "172.16.0.0/16");
    }
}
