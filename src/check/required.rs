//! Required variable verification.

use crate::parser::{EnvFile, ParseError};
use serde::Serialize;
use std::path::Path;

/// Status of a required variable check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CheckStatus {
    /// Variable exists and has a non-empty value.
    Pass,
    /// Variable is missing.
    Missing,
    /// Variable exists but has empty value.
    Empty,
}

impl CheckStatus {
    pub fn is_pass(&self) -> bool {
        matches!(self, CheckStatus::Pass)
    }
}

impl std::fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckStatus::Pass => write!(f, "PASS"),
            CheckStatus::Missing => write!(f, "FAIL (missing)"),
            CheckStatus::Empty => write!(f, "FAIL (empty)"),
        }
    }
}

/// A single check result.
#[derive(Debug, Clone, Serialize)]
pub struct VariableCheck {
    pub name: String,
    pub status: CheckStatus,
}

/// Result of checking required variables.
#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub checks: Vec<VariableCheck>,
}

impl CheckResult {
    /// Create a new check result.
    pub fn new() -> Self {
        Self { checks: Vec::new() }
    }
    
    /// Add a check.
    pub fn add(&mut self, name: String, status: CheckStatus) {
        self.checks.push(VariableCheck { name, status });
    }
    
    /// Check if all variables passed.
    pub fn all_passed(&self) -> bool {
        self.checks.iter().all(|c| c.status.is_pass())
    }
    
    /// Get number of passed checks.
    pub fn pass_count(&self) -> usize {
        self.checks.iter().filter(|c| c.status.is_pass()).count()
    }
    
    /// Get number of failed checks.
    pub fn fail_count(&self) -> usize {
        self.checks.iter().filter(|c| !c.status.is_pass()).count()
    }
    
    /// Get total number of checks.
    pub fn total(&self) -> usize {
        self.checks.len()
    }
}

impl Default for CheckResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Check required variables in an env file.
pub fn check_required(env_file: &EnvFile, required: &[String]) -> CheckResult {
    let mut result = CheckResult::new();
    
    for name in required {
        let status = match env_file.get(name) {
            Some(var) if !var.value.is_empty() => CheckStatus::Pass,
            Some(_) => CheckStatus::Empty,
            None => CheckStatus::Missing,
        };
        result.add(name.clone(), status);
    }
    
    result
}

/// Check required variables from a requirements file.
pub fn check_required_from_file<P: AsRef<Path>>(
    env_file: &EnvFile,
    required_file: P,
) -> Result<CheckResult, ParseError> {
    let content = std::fs::read_to_string(required_file.as_ref()).map_err(|e| {
        ParseError::IoError {
            path: required_file.as_ref().display().to_string(),
            source: e,
        }
    })?;
    
    let required: Vec<String> = content
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.to_string())
        .collect();
    
    Ok(check_required(env_file, &required))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::EnvVar;
    
    fn make_env(vars: &[(&str, &str)]) -> EnvFile {
        let mut env = EnvFile::new("test.env");
        for (name, value) in vars {
            env.add_var(EnvVar::new(*name, *value));
        }
        env
    }
    
    #[test]
    fn test_check_all_present() {
        let env = make_env(&[("FOO", "bar"), ("BAZ", "qux")]);
        let result = check_required(&env, &["FOO".to_string(), "BAZ".to_string()]);
        
        assert!(result.all_passed());
        assert_eq!(result.pass_count(), 2);
        assert_eq!(result.fail_count(), 0);
    }
    
    #[test]
    fn test_check_missing() {
        let env = make_env(&[("FOO", "bar")]);
        let result = check_required(&env, &["FOO".to_string(), "MISSING".to_string()]);
        
        assert!(!result.all_passed());
        assert_eq!(result.pass_count(), 1);
        assert_eq!(result.fail_count(), 1);
        assert_eq!(result.checks[1].status, CheckStatus::Missing);
    }
    
    #[test]
    fn test_check_empty() {
        let env = make_env(&[("FOO", "bar"), ("EMPTY", "")]);
        let result = check_required(&env, &["FOO".to_string(), "EMPTY".to_string()]);
        
        assert!(!result.all_passed());
        assert_eq!(result.checks[1].status, CheckStatus::Empty);
    }
    
    #[test]
    fn test_status_display() {
        assert_eq!(CheckStatus::Pass.to_string(), "PASS");
        assert_eq!(CheckStatus::Missing.to_string(), "FAIL (missing)");
        assert_eq!(CheckStatus::Empty.to_string(), "FAIL (empty)");
    }
}
