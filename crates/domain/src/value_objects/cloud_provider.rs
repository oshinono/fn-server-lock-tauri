#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CloudProvider {
    Aws,
    Google,
}

impl CloudProvider {
    pub fn name(&self) -> &str {
        match self {
            CloudProvider::Aws => "AWS",
            CloudProvider::Google => "Google Cloud",
        }
    }
}
