use std::net::IpAddr;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IpCidr {
    address: IpAddr,
    prefix_len: u8,
}

impl IpCidr {
    pub fn new(address: IpAddr, prefix_len: u8) -> Self {
        Self { address, prefix_len }
    }

    pub fn address(&self) -> &IpAddr {
        &self.address
    }

    pub fn prefix_len(&self) -> u8 {
        self.prefix_len
    }

    pub fn contains(&self, other: &IpAddr) -> bool {
        match (self.address, other) {
            (IpAddr::V4(base), IpAddr::V4(ip)) => {
                let base_bits = u32::from(base);
                let ip_bits = u32::from(*ip);
                let mask = if self.prefix_len == 0 {
                    0
                } else {
                    !0u32 << (32 - self.prefix_len)
                };
                (base_bits & mask) == (ip_bits & mask)
            }
            (IpAddr::V6(base), IpAddr::V6(ip)) => {
                let base_bits = u128::from(base);
                let ip_bits = u128::from(*ip);
                let mask = if self.prefix_len == 0 {
                    0
                } else {
                    !0u128 << (128 - self.prefix_len)
                };
                (base_bits & mask) == (ip_bits & mask)
            }
            _ => false,
        }
    }

    pub fn first_addr(&self) -> IpAddr {
        let bits = match self.address {
            IpAddr::V4(a) => u32::from(a),
            IpAddr::V6(a) => u128::from(a) as u32,
        };
        IpAddr::V4(std::net::Ipv4Addr::from(bits))
    }
}

impl std::fmt::Display for IpCidr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.address, self.prefix_len)
    }
}

#[derive(Debug)]
pub enum CidrParseError {
    InvalidFormat,
    MissingSlash,
    InvalidIp,
    InvalidPrefix,
}

impl std::fmt::Display for CidrParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CidrParseError::InvalidFormat => write!(f, "invalid CIDR format"),
            CidrParseError::MissingSlash => write!(f, "missing '/' in CIDR"),
            CidrParseError::InvalidIp => write!(f, "invalid IP address"),
            CidrParseError::InvalidPrefix => write!(f, "invalid prefix length"),
        }
    }
}

impl FromStr for IpCidr {
    type Err = CidrParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let (ip_str, prefix_str) = s
            .split_once('/')
            .ok_or(CidrParseError::MissingSlash)?;
        let address: IpAddr = ip_str.parse().map_err(|_| CidrParseError::InvalidIp)?;
        let prefix_len: u8 = prefix_str.parse().map_err(|_| CidrParseError::InvalidPrefix)?;
        Ok(Self { address, prefix_len })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn test_cidr_contains_v4() {
        let cidr: IpCidr = "10.0.0.0/8".parse().unwrap();
        assert!(cidr.contains(&IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1))));
        assert!(cidr.contains(&IpAddr::V4(Ipv4Addr::new(10, 255, 255, 255))));
        assert!(!cidr.contains(&IpAddr::V4(Ipv4Addr::new(11, 0, 0, 1))));
    }

    #[test]
    fn test_cidr_parse_error() {
        assert!("not-a-cidr".parse::<IpCidr>().is_err());
        assert!("1.2.3.4".parse::<IpCidr>().is_err());
        assert!("1.2.3.4/33".parse::<IpCidr>().is_err());
    }

    #[test]
    fn test_cidr_display() {
        let cidr: IpCidr = "192.168.1.0/24".parse().unwrap();
        assert_eq!(cidr.to_string(), "192.168.1.0/24");
    }
}
