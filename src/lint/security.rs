//! Security checks for secrets and credentials.

use crate::config::Config;
use crate::parser::EnvVar;
use super::rules::{LintIssue, LintLevel, LintRule};
use std::collections::HashMap;

/// Default patterns for secret variable names.
const SECRET_PATTERNS: &[&str] = &[
    "_KEY",
    "_SECRET",
    "_TOKEN",
    "_PASSWORD",
    "_CREDENTIAL",
    "API_KEY",
    "SECRET_KEY",
    "AUTH_TOKEN",
    "ACCESS_TOKEN",
    "PRIVATE_KEY",
];

/// Check a variable for potential secrets.
pub fn check_secrets(var: &EnvVar, config: &Config) -> Option<LintIssue> {
    // Check for private keys
    if var.value.contains("-----BEGIN") {
        return Some(LintIssue {
            line: var.line,
            level: LintLevel::Error,
            rule: LintRule::PrivateKey,
            message: "Value contains private key".to_string(),
            var_name: Some(var.name.clone()),
        });
    }
    
    // Check for AWS credentials
    if is_aws_credential(&var.value) {
        return Some(LintIssue {
            line: var.line,
            level: LintLevel::Error,
            rule: LintRule::AwsCreds,
            message: "Value looks like AWS access key".to_string(),
            var_name: Some(var.name.clone()),
        });
    }
    
    // Check for GCP credentials
    if var.value.contains(r#""type": "service_account""#) || 
       var.value.contains(r#""type":"service_account""#) {
        return Some(LintIssue {
            line: var.line,
            level: LintLevel::Error,
            rule: LintRule::GcpCreds,
            message: "Value contains GCP service account credentials".to_string(),
            var_name: Some(var.name.clone()),
        });
    }
    
    // Check for Azure credentials
    if is_azure_connection_string(&var.value) {
        return Some(LintIssue {
            line: var.line,
            level: LintLevel::Error,
            rule: LintRule::AzureCreds,
            message: "Value looks like Azure connection string".to_string(),
            var_name: Some(var.name.clone()),
        });
    }
    
    // Check for high-entropy values in secret-named variables
    if is_secret_name(&var.name, config) && is_high_entropy(&var.value, config) {
        return Some(LintIssue {
            line: var.line,
            level: LintLevel::Warning,
            rule: LintRule::HardcodedSecret,
            message: format!("{} looks like a real secret (high entropy)", var.name),
            var_name: Some(var.name.clone()),
        });
    }
    
    // Check DATABASE_URL for embedded password
    if var.name == "DATABASE_URL" && has_password_in_url(&var.value) {
        return Some(LintIssue {
            line: var.line,
            level: LintLevel::Warning,
            rule: LintRule::HardcodedSecret,
            message: "DATABASE_URL contains embedded password".to_string(),
            var_name: Some(var.name.clone()),
        });
    }
    
    None
}

/// Check if variable name matches secret patterns.
fn is_secret_name(name: &str, config: &Config) -> bool {
    let name_upper = name.to_uppercase();
    
    // Check default patterns
    for pattern in SECRET_PATTERNS {
        if name_upper.contains(pattern) {
            return true;
        }
    }
    
    // Check custom patterns
    for pattern in &config.lint.secret_patterns {
        if pattern.contains('*') {
            // Simple glob matching
            let pattern = pattern.to_uppercase();
            if pattern.starts_with('*') && pattern.ends_with('*') {
                let middle = &pattern[1..pattern.len()-1];
                if name_upper.contains(middle) {
                    return true;
                }
            } else if let Some(suffix) = pattern.strip_prefix('*') {
                if name_upper.ends_with(suffix) {
                    return true;
                }
            } else if pattern.ends_with('*') {
                let prefix = &pattern[..pattern.len()-1];
                if name_upper.starts_with(prefix) {
                    return true;
                }
            }
        } else if name_upper == pattern.to_uppercase() {
            return true;
        }
    }
    
    false
}

/// Check if value has high entropy (likely a real secret).
fn is_high_entropy(value: &str, config: &Config) -> bool {
    // Skip short values
    if value.len() < 16 {
        return false;
    }
    
    let entropy = calculate_entropy(value);
    entropy > config.lint.entropy_threshold
}

/// Calculate Shannon entropy of a string (bits per character).
pub fn calculate_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    
    let mut freq: HashMap<char, usize> = HashMap::new();
    for c in s.chars() {
        *freq.entry(c).or_insert(0) += 1;
    }
    
    let len = s.len() as f64;
    let mut entropy = 0.0;
    
    for count in freq.values() {
        let p = *count as f64 / len;
        if p > 0.0 {
            entropy -= p * p.log2();
        }
    }
    
    entropy
}

/// Check for AWS access key pattern.
fn is_aws_credential(value: &str) -> bool {
    // AWS access key IDs start with AKIA (20 chars total)
    // Also check for AIDA, AROA, ASIA
    let prefixes = ["AKIA", "AIDA", "AROA", "ASIA"];
    
    for prefix in prefixes {
        if value.starts_with(prefix) && value.len() == 20 {
            // Check rest is alphanumeric
            if value[4..].chars().all(|c| c.is_ascii_alphanumeric()) {
                return true;
            }
        }
    }
    
    false
}

/// Check for Azure connection string pattern.
fn is_azure_connection_string(value: &str) -> bool {
    // Azure connection strings contain AccountKey= or SharedAccessSignature=
    value.contains("AccountKey=") || 
    value.contains("SharedAccessSignature=") ||
    value.contains("DefaultEndpointsProtocol=")
}

/// Check if URL contains embedded password.
fn has_password_in_url(value: &str) -> bool {
    // Pattern: protocol://user:password@host
    // Check for :*@ pattern after ://
    if let Some(proto_end) = value.find("://") {
        let after_proto = &value[proto_end + 3..];
        if let Some(at_pos) = after_proto.find('@') {
            let user_pass = &after_proto[..at_pos];
            // If there's a colon, there's likely a password
            if user_pass.contains(':') && !user_pass.is_empty() {
                // Make sure it's not just a port
                let parts: Vec<&str> = user_pass.split(':').collect();
                if parts.len() >= 2 && !parts[1].is_empty() && !parts[1].chars().all(|c| c.is_ascii_digit()) {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_entropy_calculation() {
        // Low entropy (repetitive)
        assert!(calculate_entropy("aaaaaaaaaaaaaaaa") < 1.0);
        
        // Medium entropy
        let medium = calculate_entropy("abcdefgh");
        assert!(medium > 2.0 && medium < 4.0);
        
        // High entropy (random-looking)
        assert!(calculate_entropy("aB3$xY9!kL2@mN4#") > 3.5);
    }
    
    #[test]
    fn test_is_aws_credential() {
        assert!(is_aws_credential("AKIAIOSFODNN7EXAMPLE"));
        assert!(!is_aws_credential("not-an-aws-key"));
        assert!(!is_aws_credential("AKIA")); // Too short
    }
    
    #[test]
    fn test_azure_connection_string() {
        assert!(is_azure_connection_string(
            "DefaultEndpointsProtocol=https;AccountName=test;AccountKey=abc123"
        ));
        assert!(!is_azure_connection_string("just-a-normal-value"));
    }
    
    #[test]
    fn test_has_password_in_url() {
        assert!(has_password_in_url("postgres://user:password@localhost/db"));
        assert!(has_password_in_url("mysql://root:secret123@db.example.com/app"));
        assert!(!has_password_in_url("https://example.com/path"));
        assert!(!has_password_in_url("redis://localhost:6379")); // Port, not password
    }
    
    #[test]
    fn test_check_private_key() {
        let var = EnvVar::new("KEY", "-----BEGIN RSA PRIVATE KEY-----\ndata...");
        let issue = check_secrets(&var, &Config::default());
        
        assert!(issue.is_some());
        assert_eq!(issue.unwrap().rule, LintRule::PrivateKey);
    }
    
    #[test]
    fn test_check_aws_creds() {
        let var = EnvVar::new("AWS_KEY", "AKIAIOSFODNN7EXAMPLE");
        let issue = check_secrets(&var, &Config::default());
        
        assert!(issue.is_some());
        assert_eq!(issue.unwrap().rule, LintRule::AwsCreds);
    }
    
    #[test]
    fn test_check_high_entropy_secret() {
        // Variable name matches secret pattern
        let var = EnvVar::new("API_KEY", "aB3xY9kL2mN4pQ5rS7tU8vW0zX1cV2bN");
        let issue = check_secrets(&var, &Config::default());
        
        assert!(issue.is_some());
        assert_eq!(issue.unwrap().rule, LintRule::HardcodedSecret);
    }
    
    #[test]
    fn test_database_url_with_password() {
        let var = EnvVar::new("DATABASE_URL", "postgres://admin:supersecret@db.example.com/mydb");
        let issue = check_secrets(&var, &Config::default());
        
        assert!(issue.is_some());
        assert_eq!(issue.unwrap().rule, LintRule::HardcodedSecret);
    }
}
