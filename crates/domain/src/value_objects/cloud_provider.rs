use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CloudProvider {
    Aws,
    Google,
}

impl CloudProvider {
    pub fn all() -> Vec<CloudProvider> {
        vec![CloudProvider::Aws, CloudProvider::Google]
    }
}

impl fmt::Display for CloudProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CloudProvider::Aws => write!(f, "AWS"),
            CloudProvider::Google => write!(f, "Google"),
        }
    }
}
