use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::Path;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Address to listen on (e.g., "127.0.0.1:57057")
    pub listen_addr: SocketAddr,

    /// Database URL (HTTP/HTTPS or file://)
    pub database_url: String,

    /// How often to check for updates (minutes, 0 to disable)
    pub refresh_interval: u64,

    /// Cache directory for downloaded databases
    pub cache_dir: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen_addr: "127.0.0.1:57057".parse().unwrap(),
            database_url: "https://iptoasn.com/data/ip2asn-combined.tsv.gz".to_string(),
            refresh_interval: 60,
            cache_dir: "cache".to_string(),
        }
    }
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let mut config = Self::default();

        // Override with environment variables if present
        if let Ok(addr) = std::env::var("LISTEN_ADDR") {
            config.listen_addr = addr
                .parse()
                .map_err(|_| AppError::InvalidIp(format!("Invalid listen address: {}", addr)))?;
        }

        if let Ok(url) = std::env::var("DATABASE_URL") {
            config.database_url = url;
        }

        if let Ok(interval) = std::env::var("REFRESH_INTERVAL") {
            config.refresh_interval = interval.parse().map_err(|_| {
                AppError::DatabaseParse(format!("Invalid refresh interval: {}", interval))
            })?;
        }

        if let Ok(cache) = std::env::var("CACHE_DIR") {
            config.cache_dir = cache;
        }

        Ok(config)
    }

    /// Load configuration from a TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        toml::from_str(&contents)
            .map_err(|e| AppError::DatabaseParse(format!("Invalid config file: {}", e)))
    }

    /// Load configuration with priority: file -> env -> defaults
    pub fn load() -> Result<Self> {
        // Try to load from config.toml if it exists
        if Path::new("config.toml").exists() {
            tracing::info!("Loading configuration from config.toml");
            let mut config = Self::from_file("config.toml")?;

            // Still allow env vars to override file settings
            config.apply_env_overrides();

            Ok(config)
        } else {
            tracing::info!("No config.toml found, using environment variables and defaults");
            Self::from_env()
        }
    }

    /// Apply environment variable overrides to existing config
    fn apply_env_overrides(&mut self) {
        if let Ok(addr) = std::env::var("LISTEN_ADDR") {
            if let Ok(parsed) = addr.parse() {
                self.listen_addr = parsed;
            }
        }

        if let Ok(url) = std::env::var("DATABASE_URL") {
            self.database_url = url;
        }

        if let Ok(interval) = std::env::var("REFRESH_INTERVAL") {
            if let Ok(parsed) = interval.parse() {
                self.refresh_interval = parsed;
            }
        }

        if let Ok(cache) = std::env::var("CACHE_DIR") {
            self.cache_dir = cache;
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<()> {
        // Ensure cache directory can be created
        std::fs::create_dir_all(&self.cache_dir)?;

        // Validate URL scheme
        if !self.database_url.starts_with("http://")
            && !self.database_url.starts_with("https://")
            && !self.database_url.starts_with("file://")
        {
            return Err(AppError::HttpRequest(format!(
                "Unsupported URL scheme: {}",
                self.database_url
            )));
        }

        Ok(())
    }
}
