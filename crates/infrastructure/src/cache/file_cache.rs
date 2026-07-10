use std::path::PathBuf;
use std::time::{Duration, SystemTime};

pub struct FileCache {
    dir: PathBuf,
    ttl: Duration,
}

impl FileCache {
    pub fn new(dir: PathBuf, ttl: Duration) -> Self {
        Self { dir, ttl }
    }

    pub fn app_cache_dir() -> PathBuf {
        let base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("FortniteRegionLock").join("cache")
    }

    pub fn read(&self, key: &str) -> Option<String> {
        let path = self.dir.join(format!("{key}.json"));
        let metadata = path.metadata().ok()?;
        let modified = metadata.modified().ok()?;
        if SystemTime::now().duration_since(modified).ok()? > self.ttl {
            let _ = std::fs::remove_file(&path);
            return None;
        }
        std::fs::read_to_string(&path).ok()
    }

    pub fn write(&self, key: &str, data: &str) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.dir.join(format!("{key}.json"));
        std::fs::write(&path, data).map_err(|e| e.to_string())
    }
}
