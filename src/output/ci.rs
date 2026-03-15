//! CI-friendly output (no colors, one issue per line).

use crate::compare::CompareResult;
use crate::lint::LintResult;
use crate::check::CheckResult;

/// Format compare result for CI.
pub fn format_compare(result: &CompareResult) -> String {
    let mut output = String::new();
    
    // Missing variables
    for (filename, missing) in &result.missing {
        for var in missing {
            output.push_str(&format!("MISSING:{}:{}\n", filename, var));
        }
    }
    
    // Different values
    for (var_name, values) in &result.different {
        let files: Vec<&str> = values.keys().map(|s| s.as_str()).collect();
        output.push_str(&format!("DIFFERENT:{}:{}\n", var_name, files.join(",")));
    }
    
    // Summary line
    let missing_count: usize = result.missing.values().map(|v| v.len()).sum();
    output.push_str(&format!(
        "SUMMARY:missing={},different={},same={}\n",
        missing_count,
        result.different.len(),
        result.same_count
    ));
    
    output
}

/// Format lint result for CI.
pub fn format_lint(result: &LintResult) -> String {
    let mut output = String::new();
    
    for issue in &result.issues {
        let location = if issue.line > 0 {
            format!("{}:{}", result.filename, issue.line)
        } else {
            result.filename.clone()
        };
        
        output.push_str(&format!(
            "{}:{}:{}:[{}]\n",
            location,
            issue.level,
            issue.message,
            issue.rule
        ));
    }
    
    output.push_str(&format!(
        "SUMMARY:errors={},warnings={}\n",
        result.error_count(),
        result.warning_count()
    ));
    
    output
}

/// Format check result for CI.
pub fn format_check(result: &CheckResult) -> String {
    let mut output = String::new();
    
    for check in &result.checks {
        output.push_str(&format!("{}:{}\n", check.name, check.status));
    }
    
    output.push_str(&format!(
        "SUMMARY:pass={},fail={}\n",
        result.pass_count(),
        result.fail_count()
    ));
    
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    
    #[test]
    fn test_format_compare_ci() {
        let mut missing = HashMap::new();
        missing.insert("b.env".to_string(), vec!["VAR1".to_string()]);
        
        let result = CompareResult {
            files: vec!["a.env".to_string(), "b.env".to_string()],
            missing,
            different: HashMap::new(),
            same_count: 5,
            same: vec![],
        };
        
        let ci = format_compare(&result);
        
        assert!(ci.contains("MISSING:b.env:VAR1"));
        assert!(ci.contains("SUMMARY:"));
    }
    
    #[test]
    fn test_format_lint_ci() {
        use crate::lint::{LintIssue, LintLevel, LintRule};
        
        let result = LintResult {
            filename: "test.env".to_string(),
            issues: vec![LintIssue {
                line: 5,
                level: LintLevel::Error,
                rule: LintRule::DuplicateVar,
                message: "Duplicate".to_string(),
                var_name: Some("FOO".to_string()),
            }],
        };
        
        let ci = format_lint(&result);
        
        assert!(ci.contains("test.env:5:ERROR:Duplicate"));
        assert!(ci.contains("[DUPLICATE_VAR]"));
    }
    
    #[test]
    fn test_format_check_ci() {
        use crate::check::{CheckStatus, VariableCheck};
        
        let result = CheckResult {
            checks: vec![
                VariableCheck { name: "FOO".to_string(), status: CheckStatus::Pass },
                VariableCheck { name: "BAR".to_string(), status: CheckStatus::Missing },
            ],
        };
        
        let ci = format_check(&result);
        
        assert!(ci.contains("FOO:PASS"));
        assert!(ci.contains("BAR:FAIL"));
        assert!(ci.contains("SUMMARY:pass=1,fail=1"));
    }
}
