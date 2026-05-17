use std::path::PathBuf;

/// Global application configuration
pub struct AppConfig {
    pub app_name: &'static str,
    pub version: &'static str,
    pub release_date: &'static str,
    pub data_dir: PathBuf,
}

impl AppConfig {
    pub fn load() -> Self {
        let data_dir = std::env::var("ZUOYOU_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("./data"));

        Self {
            app_name: "ZuoYou",
            version: env!("CARGO_PKG_VERSION"),
            release_date: option_env!("VERGEN_RELEASE_DATE").unwrap_or("unknown"),
            data_dir,
        }
    }

    /// Resolve a path relative to the data directory
    pub fn data_path(&self, filename: &str) -> PathBuf {
        self.data_dir.join(filename)
    }
}
