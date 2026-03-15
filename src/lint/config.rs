//! Lint configuration.

use serde::{Deserialize, Serialize};

/// Lint-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintConfig {
    /// Enable secret detection.
    #[serde(default = "default_true")]
    pub check_secrets: bool,
    
    /// Enable quote checking.
    #[serde(default = "default_true")]
    pub check_quotes: bool,
    
    /// Enable duplicate detection.
    #[serde(default = "default_true")]
    pub check_duplicates: bool,
    
    /// Enable empty value checking.
    #[serde(default)]
    pub check_empty: bool,
    
    /// Enable type consistency checking.
    #[serde(default = "default_true")]
    pub check_types: bool,
    
    /// Custom secret patterns (added to defaults).
    #[serde(default)]
    pub secret_patterns: Vec<String>,
    
    /// Variables allowed to have empty values.
    #[serde(default)]
    pub allow_empty: Vec<String>,
    
    /// Entropy threshold for secret detection (bits per char).
    #[serde(default = "default_entropy")]
    pub entropy_threshold: f64,
}

fn default_true() -> bool {
    true
}

fn default_entropy() -> f64 {
    3.5
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            check_secrets: true,
            check_quotes: true,
            check_duplicates: true,
            check_empty: false,
            check_types: true,
            secret_patterns: Vec::new(),
            allow_empty: Vec::new(),
            entropy_threshold: 3.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_config() {
        let config = LintConfig::default();
        assert!(config.check_secrets);
        assert!(config.check_quotes);
        assert!(config.check_duplicates);
        assert!(!config.check_empty);
        assert!(config.check_types);
        assert_eq!(config.entropy_threshold, 3.5);
    }
    
    #[test]
    fn test_deserialize() {
        let toml = r#"
            check_secrets = false
            check_empty = true
            entropy_threshold = 4.0
            secret_patterns = ["MY_SECRET", "*_APIKEY"]
            allow_empty = ["OPTIONAL"]
        "#;
        
        let config: LintConfig = toml::from_str(toml).unwrap();
        assert!(!config.check_secrets);
        assert!(config.check_empty);
        assert_eq!(config.entropy_threshold, 4.0);
        assert_eq!(config.secret_patterns, vec!["MY_SECRET", "*_APIKEY"]);
        assert_eq!(config.allow_empty, vec!["OPTIONAL"]);
    }
}
