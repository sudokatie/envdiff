//! JSON output formatting.

use crate::compare::CompareResult;
use crate::lint::LintResult;
use crate::check::CheckResult;

/// Format compare result as JSON.
pub fn format_compare(result: &CompareResult) -> String {
    serde_json::to_string_pretty(result).unwrap_or_else(|_| "{}".to_string())
}

/// Format lint result as JSON.
pub fn format_lint(result: &LintResult) -> String {
    #[derive(serde::Serialize)]
    struct LintOutput<'a> {
        filename: &'a str,
        issues: &'a [crate::lint::LintIssue],
        error_count: usize,
        warning_count: usize,
    }
    
    let output = LintOutput {
        filename: &result.filename,
        issues: &result.issues,
        error_count: result.error_count(),
        warning_count: result.warning_count(),
    };
    
    serde_json::to_string_pretty(&output).unwrap_or_else(|_| "{}".to_string())
}

/// Format check result as JSON.
pub fn format_check(result: &CheckResult) -> String {
    #[derive(serde::Serialize)]
    struct CheckOutput<'a> {
        checks: &'a [crate::check::VariableCheck],
        pass_count: usize,
        fail_count: usize,
        all_passed: bool,
    }
    
    let output = CheckOutput {
        checks: &result.checks,
        pass_count: result.pass_count(),
        fail_count: result.fail_count(),
        all_passed: result.all_passed(),
    };
    
    serde_json::to_string_pretty(&output).unwrap_or_else(|_| "{}".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    
    #[test]
    fn test_format_compare_json() {
        let result = CompareResult {
            files: vec!["a.env".to_string()],
            missing: HashMap::new(),
            different: HashMap::new(),
            same_count: 0,
            same: vec![],
        };
        
        let json = format_compare(&result);
        assert!(json.contains("\"files\""));
        assert!(json.contains("\"same_count\""));
    }
    
    #[test]
    fn test_format_lint_json() {
        let result = LintResult {
            filename: "test.env".to_string(),
            issues: vec![],
        };
        
        let json = format_lint(&result);
        assert!(json.contains("\"filename\""));
        assert!(json.contains("\"error_count\""));
    }
    
    #[test]
    fn test_format_check_json() {
        let result = CheckResult::default();
        
        let json = format_check(&result);
        assert!(json.contains("\"all_passed\""));
    }
}
