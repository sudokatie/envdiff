//! Global configuration.

use crate::lint::config::LintConfig;
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

/// Configuration errors.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Cannot read config file: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Invalid config format: {0}")]
    ParseError(#[from] toml::de::Error),
}

/// Global configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Lint configuration.
    #[serde(default)]
    pub lint: LintConfig,
}

impl Config {
    /// Load config from a TOML file.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
    
    /// Load config from default locations.
    /// 
    /// Tries in order:
    /// 1. .envdiff.toml in current directory
    /// 2. Default config
    pub fn load_default() -> Self {
        if let Ok(config) = Self::load(".envdiff.toml") {
            return config;
        }
        
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;
    
    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.lint.check_secrets);
        assert!(config.lint.check_duplicates);
    }
    
    #[test]
    fn test_load_config() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("config.toml");
        
        fs::write(&path, r#"
[lint]
check_secrets = false
entropy_threshold = 4.0
"#).unwrap();
        
        let config = Config::load(&path).unwrap();
        assert!(!config.lint.check_secrets);
        assert_eq!(config.lint.entropy_threshold, 4.0);
    }
    
    #[test]
    fn test_load_missing_file() {
        let result = Config::load("/nonexistent/config.toml");
        assert!(result.is_err());
    }
    
    #[test]
    fn test_load_default_fallback() {
        // Should return default when no config file exists
        let config = Config::load_default();
        assert!(config.lint.check_secrets);
    }
}
