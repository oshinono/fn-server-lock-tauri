use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FortnitePort {
    pub port: u16,
    pub description: String,
}

impl FortnitePort {
    pub fn new(port: u16, description: impl Into<String>) -> Self {
        FortnitePort {
            port,
            description: description.into(),
        }
    }
}

impl fmt::Display for FortnitePort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.port, self.description)
    }
}
