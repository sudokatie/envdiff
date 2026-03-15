//! Lint rule definitions.

use serde::{Deserialize, Serialize};

/// Lint severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LintLevel {
    /// Will likely cause runtime issues.
    Error,
    /// Potential problem or bad practice.
    Warning,
}

impl std::fmt::Display for LintLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LintLevel::Error => write!(f, "ERROR"),
            LintLevel::Warning => write!(f, "WARNING"),
        }
    }
}

/// Lint rule identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LintRule {
    // Security rules
    HardcodedSecret,
    PrivateKey,
    AwsCreds,
    GcpCreds,
    AzureCreds,
    
    // Configuration rules
    UnquotedSpaces,
    DuplicateVar,
    EmptyValue,
    TrailingWhitespace,
    MixedLineEndings,
    MissingFinalNewline,
    
    // Type consistency rules
    InconsistentBool,
    QuotedNumber,
    UrlMissingProtocol,
}

impl std::fmt::Display for LintRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LintRule::HardcodedSecret => write!(f, "HARDCODED_SECRET"),
            LintRule::PrivateKey => write!(f, "PRIVATE_KEY"),
            LintRule::AwsCreds => write!(f, "AWS_CREDS"),
            LintRule::GcpCreds => write!(f, "GCP_CREDS"),
            LintRule::AzureCreds => write!(f, "AZURE_CREDS"),
            LintRule::UnquotedSpaces => write!(f, "UNQUOTED_SPACES"),
            LintRule::DuplicateVar => write!(f, "DUPLICATE_VAR"),
            LintRule::EmptyValue => write!(f, "EMPTY_VALUE"),
            LintRule::TrailingWhitespace => write!(f, "TRAILING_WHITESPACE"),
            LintRule::MixedLineEndings => write!(f, "MIXED_LINE_ENDINGS"),
            LintRule::MissingFinalNewline => write!(f, "MISSING_FINAL_NEWLINE"),
            LintRule::InconsistentBool => write!(f, "INCONSISTENT_BOOL"),
            LintRule::QuotedNumber => write!(f, "QUOTED_NUMBER"),
            LintRule::UrlMissingProtocol => write!(f, "URL_MISSING_PROTOCOL"),
        }
    }
}

/// A single lint issue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintIssue {
    /// Line number (0 for file-level issues).
    pub line: usize,
    /// Severity level.
    pub level: LintLevel,
    /// Rule that triggered this issue.
    pub rule: LintRule,
    /// Human-readable message.
    pub message: String,
    /// Variable name, if applicable.
    pub var_name: Option<String>,
}

impl LintIssue {
    /// Create a new lint issue.
    pub fn new(line: usize, level: LintLevel, rule: LintRule, message: impl Into<String>) -> Self {
        Self {
            line,
            level,
            rule,
            message: message.into(),
            var_name: None,
        }
    }
    
    /// Set variable name.
    pub fn with_var(mut self, name: impl Into<String>) -> Self {
        self.var_name = Some(name.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_level_display() {
        assert_eq!(LintLevel::Error.to_string(), "ERROR");
        assert_eq!(LintLevel::Warning.to_string(), "WARNING");
    }
    
    #[test]
    fn test_rule_display() {
        assert_eq!(LintRule::HardcodedSecret.to_string(), "HARDCODED_SECRET");
        assert_eq!(LintRule::UnquotedSpaces.to_string(), "UNQUOTED_SPACES");
    }
    
    #[test]
    fn test_issue_builder() {
        let issue = LintIssue::new(10, LintLevel::Error, LintRule::DuplicateVar, "Duplicate!")
            .with_var("FOO");
        
        assert_eq!(issue.line, 10);
        assert_eq!(issue.var_name, Some("FOO".to_string()));
    }
}
