//! Lint .env files for issues.

mod rules;
mod security;
pub mod config;

pub use rules::{LintIssue, LintLevel, LintRule};
pub use security::{check_secrets, calculate_entropy};

use crate::parser::{EnvFile, parse_env_file, ParseError};
use crate::config::Config;
use std::path::Path;

/// Result of linting a file.
#[derive(Debug, Clone)]
pub struct LintResult {
    pub filename: String,
    pub issues: Vec<LintIssue>,
}

impl LintResult {
    /// Create a new lint result.
    pub fn new(filename: impl Into<String>) -> Self {
        Self {
            filename: filename.into(),
            issues: Vec::new(),
        }
    }
    
    /// Check if there are any errors.
    pub fn has_errors(&self) -> bool {
        self.issues.iter().any(|i| i.level == LintLevel::Error)
    }
    
    /// Check if there are any warnings.
    pub fn has_warnings(&self) -> bool {
        self.issues.iter().any(|i| i.level == LintLevel::Warning)
    }
    
    /// Check if there are any issues.
    pub fn has_issues(&self) -> bool {
        !self.issues.is_empty()
    }
    
    /// Get error count.
    pub fn error_count(&self) -> usize {
        self.issues.iter().filter(|i| i.level == LintLevel::Error).count()
    }
    
    /// Get warning count.
    pub fn warning_count(&self) -> usize {
        self.issues.iter().filter(|i| i.level == LintLevel::Warning).count()
    }
}

/// Lint an env file from path.
pub fn lint_file<P: AsRef<Path>>(path: P) -> Result<LintResult, ParseError> {
    lint_file_with_config(path, &Config::default())
}

/// Lint an env file with custom config.
pub fn lint_file_with_config<P: AsRef<Path>>(path: P, config: &Config) -> Result<LintResult, ParseError> {
    let path = path.as_ref();
    
    // Read raw content for line-level checks
    let raw_content = std::fs::read_to_string(path).map_err(|e| ParseError::IoError {
        path: path.display().to_string(),
        source: e,
    })?;
    
    let env_file = parse_env_file(path)?;
    let mut result = lint_env_file(&env_file, config);
    
    // Check trailing whitespace on raw content
    check_trailing_whitespace(&raw_content, &mut result);
    
    // Re-sort issues by line number
    result.issues.sort_by_key(|i| i.line);
    
    Ok(result)
}

/// Lint a parsed env file.
pub fn lint_env_file(env_file: &EnvFile, config: &Config) -> LintResult {
    let mut result = LintResult::new(&env_file.filename);
    
    // Check for duplicate variables
    if config.lint.check_duplicates {
        check_duplicates(env_file, &mut result);
    }
    
    // Check for secrets
    if config.lint.check_secrets {
        check_secrets_in_file(env_file, config, &mut result);
    }
    
    // Check quote issues
    if config.lint.check_quotes {
        check_quotes(env_file, &mut result);
    }
    
    // Check empty values
    if config.lint.check_empty {
        check_empty_values(env_file, config, &mut result);
    }
    
    // Check type consistency
    if config.lint.check_types {
        check_type_consistency(env_file, &mut result);
    }
    
    // Check file-level issues
    check_file_issues(env_file, &mut result);
    
    // Sort issues by line number
    result.issues.sort_by_key(|i| i.line);
    
    result
}

fn check_duplicates(env_file: &EnvFile, result: &mut LintResult) {
    let duplicates = env_file.find_duplicates();
    
    for (first, dup) in duplicates {
        result.issues.push(LintIssue {
            line: dup.line,
            level: LintLevel::Error,
            rule: LintRule::DuplicateVar,
            message: format!("Duplicate definition (first at line {})", first.line),
            var_name: Some(dup.name.clone()),
        });
    }
}

fn check_secrets_in_file(env_file: &EnvFile, config: &Config, result: &mut LintResult) {
    for var in &env_file.vars {
        if let Some(issue) = check_secrets(var, config) {
            result.issues.push(issue);
        }
    }
}

fn check_quotes(env_file: &EnvFile, result: &mut LintResult) {
    use crate::parser::QuoteStyle;
    
    for var in &env_file.vars {
        // Check for unquoted values with spaces
        if var.quote_style == QuoteStyle::None && var.value.contains(' ') {
            result.issues.push(LintIssue {
                line: var.line,
                level: LintLevel::Error,
                rule: LintRule::UnquotedSpaces,
                message: "Value contains spaces but isn't quoted".to_string(),
                var_name: Some(var.name.clone()),
            });
        }
    }
}

fn check_empty_values(env_file: &EnvFile, config: &Config, result: &mut LintResult) {
    for var in &env_file.vars {
        if var.value.is_empty() {
            // Check if in allow list
            if config.lint.allow_empty.contains(&var.name) {
                continue;
            }
            
            result.issues.push(LintIssue {
                line: var.line,
                level: LintLevel::Warning,
                rule: LintRule::EmptyValue,
                message: "Variable has empty value".to_string(),
                var_name: Some(var.name.clone()),
            });
        }
    }
}

fn check_type_consistency(env_file: &EnvFile, result: &mut LintResult) {
    use crate::parser::QuoteStyle;
    
    for var in &env_file.vars {
        // Check boolean consistency
        let lower = var.value.to_lowercase();
        let non_standard_bools = ["1", "0", "yes", "no", "on", "off"];
        
        if non_standard_bools.contains(&lower.as_str()) {
            result.issues.push(LintIssue {
                line: var.line,
                level: LintLevel::Warning,
                rule: LintRule::InconsistentBool,
                message: format!("Boolean value '{}' should be 'true' or 'false'", var.value),
                var_name: Some(var.name.clone()),
            });
        } else if (var.value == "TRUE" || var.value == "FALSE") && var.value != lower {
            result.issues.push(LintIssue {
                line: var.line,
                level: LintLevel::Warning,
                rule: LintRule::InconsistentBool,
                message: format!("Boolean value '{}' should be lowercase '{}'", var.value, lower),
                var_name: Some(var.name.clone()),
            });
        }
        
        // Check URL missing protocol
        if looks_like_url_without_protocol(&var.value) {
            result.issues.push(LintIssue {
                line: var.line,
                level: LintLevel::Warning,
                rule: LintRule::UrlMissingProtocol,
                message: "Value looks like URL but missing http(s)://".to_string(),
                var_name: Some(var.name.clone()),
            });
        }
        
        // Check quoted numbers
        if var.quote_style != QuoteStyle::None && is_pure_number(&var.value) {
            result.issues.push(LintIssue {
                line: var.line,
                level: LintLevel::Warning,
                rule: LintRule::QuotedNumber,
                message: "Numeric value is unnecessarily quoted".to_string(),
                var_name: Some(var.name.clone()),
            });
        }
    }
}

fn is_pure_number(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-')
        && s.parse::<f64>().is_ok()
}

fn check_file_issues(env_file: &EnvFile, result: &mut LintResult) {
    if env_file.mixed_line_endings {
        result.issues.push(LintIssue {
            line: 0,
            level: LintLevel::Warning,
            rule: LintRule::MixedLineEndings,
            message: "File contains both CRLF and LF line endings".to_string(),
            var_name: None,
        });
    }
    
    if env_file.missing_final_newline {
        result.issues.push(LintIssue {
            line: 0,
            level: LintLevel::Warning,
            rule: LintRule::MissingFinalNewline,
            message: "File doesn't end with newline".to_string(),
            var_name: None,
        });
    }
}

fn check_trailing_whitespace(content: &str, result: &mut LintResult) {
    for (line_num, line) in content.lines().enumerate() {
        // Check if line ends with whitespace (before any line ending)
        if line.ends_with(' ') || line.ends_with('\t') {
            result.issues.push(LintIssue {
                line: line_num + 1,
                level: LintLevel::Warning,
                rule: LintRule::TrailingWhitespace,
                message: "Line ends with trailing whitespace".to_string(),
                var_name: None,
            });
        }
    }
}

fn looks_like_url_without_protocol(value: &str) -> bool {
    // Check for common URL-like patterns without protocol
    let value = value.trim();
    
    if value.starts_with("http://") || value.starts_with("https://") {
        return false;
    }
    
    // Patterns like: example.com/path, localhost:8080, api.service.com
    let has_domain_pattern = value.contains('.') && 
        (value.contains('/') || value.contains(':'));
    
    let is_localhost = value.starts_with("localhost:") || value.starts_with("localhost/");
    
    has_domain_pattern || is_localhost
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{EnvVar, QuoteStyle};
    
    fn make_env(vars: &[(&str, &str)]) -> EnvFile {
        let mut env = EnvFile::new("test.env");
        for (i, (name, value)) in vars.iter().enumerate() {
            env.add_var(EnvVar::new(*name, *value).at_line(i + 1));
        }
        env
    }
    
    #[test]
    fn test_lint_duplicates() {
        let mut env = EnvFile::new("test.env");
        env.add_var(EnvVar::new("FOO", "first").at_line(1));
        env.add_var(EnvVar::new("FOO", "second").at_line(3));
        
        let result = lint_env_file(&env, &Config::default());
        
        assert!(result.has_errors());
        assert!(result.issues.iter().any(|i| i.rule == LintRule::DuplicateVar));
    }
    
    #[test]
    fn test_lint_unquoted_spaces() {
        let mut env = EnvFile::new("test.env");
        let mut var = EnvVar::new("BAD", "value with spaces");
        var.line = 1;
        var.quote_style = QuoteStyle::None;
        env.add_var(var);
        
        let result = lint_env_file(&env, &Config::default());
        
        assert!(result.has_errors());
        assert!(result.issues.iter().any(|i| i.rule == LintRule::UnquotedSpaces));
    }
    
    #[test]
    fn test_lint_inconsistent_bool() {
        let env = make_env(&[("FLAG", "yes")]);
        let result = lint_env_file(&env, &Config::default());
        
        assert!(result.has_warnings());
        assert!(result.issues.iter().any(|i| i.rule == LintRule::InconsistentBool));
    }
    
    #[test]
    fn test_lint_url_missing_protocol() {
        let env = make_env(&[("API_URL", "api.example.com/v1")]);
        let result = lint_env_file(&env, &Config::default());
        
        assert!(result.issues.iter().any(|i| i.rule == LintRule::UrlMissingProtocol));
    }
    
    #[test]
    fn test_lint_valid_url() {
        let env = make_env(&[("API_URL", "https://api.example.com/v1")]);
        let result = lint_env_file(&env, &Config::default());
        
        assert!(!result.issues.iter().any(|i| i.rule == LintRule::UrlMissingProtocol));
    }
    
    #[test]
    fn test_trailing_whitespace() {
        let content = "FOO=bar \nBAZ=qux\nTRAILING=value\t\n";
        let mut result = LintResult::new("test.env");
        check_trailing_whitespace(content, &mut result);
        
        assert_eq!(result.issues.len(), 2);
        assert!(result.issues.iter().all(|i| i.rule == LintRule::TrailingWhitespace));
        assert!(result.issues.iter().any(|i| i.line == 1));
        assert!(result.issues.iter().any(|i| i.line == 3));
    }
}
