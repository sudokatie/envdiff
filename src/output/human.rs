//! Human-readable output with colors.

use crate::compare::CompareResult;
use crate::lint::{LintResult, LintLevel};
use crate::check::{CheckResult, CheckStatus};
use super::OutputOptions;
use colored::Colorize;

/// Format compare result for human output.
pub fn format_compare(result: &CompareResult, options: &OutputOptions) -> String {
    let mut output = String::new();
    let use_colors = options.use_colors();
    
    // Header
    let header = format!("Comparing: {}", result.files.join(" vs "));
    output.push_str(&if use_colors { header.bold().to_string() } else { header });
    output.push_str("\n\n");
    
    // Missing in each file
    for (filename, missing) in &result.missing {
        if missing.is_empty() {
            continue;
        }
        
        let header = format!("Missing in {}:", filename);
        output.push_str(&if use_colors { header.red().to_string() } else { header });
        output.push('\n');
        
        for var in missing {
            let line = format!("  - {}", var);
            output.push_str(&if use_colors { line.cyan().to_string() } else { line });
            output.push('\n');
        }
        output.push('\n');
    }
    
    // Different values
    if !result.different.is_empty() {
        let header = "Different values:";
        output.push_str(&if use_colors { header.yellow().to_string() } else { header.to_string() });
        output.push('\n');
        
        for (var_name, values) in &result.different {
            let name_str = format!("  {}:", var_name);
            output.push_str(&if use_colors { name_str.cyan().to_string() } else { name_str });
            output.push('\n');
            
            for (filename, value) in values {
                let display_value = if options.mask_values {
                    format!("[MASKED - {} chars]", value.len())
                } else {
                    truncate(value, 60)
                };
                output.push_str(&format!("    {}: {}\n", filename, display_value));
            }
        }
        output.push('\n');
    }
    
    // Summary
    let same_msg = format!("{} variables match", result.same_count);
    output.push_str(&if use_colors { same_msg.green().to_string() } else { same_msg });
    output.push('\n');
    
    // Same variables if requested
    if options.include_same && !result.same.is_empty() {
        output.push_str("\nMatching variables:\n");
        for var in &result.same {
            output.push_str(&format!("  {}\n", var));
        }
    }
    
    output
}

/// Format lint result for human output.
pub fn format_lint(result: &LintResult, options: &OutputOptions) -> String {
    let mut output = String::new();
    let use_colors = options.use_colors();
    
    if result.issues.is_empty() {
        let msg = format!("{}: No issues found", result.filename);
        output.push_str(&if use_colors { msg.green().to_string() } else { msg });
        output.push('\n');
        return output;
    }
    
    for issue in &result.issues {
        let level_str = match issue.level {
            LintLevel::Error => {
                if use_colors { "ERROR".red().to_string() } else { "ERROR".to_string() }
            }
            LintLevel::Warning => {
                if use_colors { "WARNING".yellow().to_string() } else { "WARNING".to_string() }
            }
        };
        
        let location = if issue.line > 0 {
            format!("{}:{}", result.filename, issue.line)
        } else {
            result.filename.clone()
        };
        
        output.push_str(&format!(
            "{}  {}  {}  [{}]\n",
            location,
            level_str,
            issue.message,
            issue.rule
        ));
    }
    
    // Summary
    output.push('\n');
    let summary = format!(
        "{} error(s), {} warning(s)",
        result.error_count(),
        result.warning_count()
    );
    output.push_str(&if result.has_errors() {
        if use_colors { summary.red().to_string() } else { summary }
    } else if result.has_warnings() {
        if use_colors { summary.yellow().to_string() } else { summary }
    } else {
        summary
    });
    output.push('\n');
    
    output
}

/// Format check result for human output.
pub fn format_check(result: &CheckResult, options: &OutputOptions) -> String {
    let mut output = String::new();
    let use_colors = options.use_colors();
    
    for check in &result.checks {
        let status_str = match check.status {
            CheckStatus::Pass => {
                if use_colors { "PASS".green().to_string() } else { "PASS".to_string() }
            }
            CheckStatus::Missing | CheckStatus::Empty => {
                let s = check.status.to_string();
                if use_colors { s.red().to_string() } else { s }
            }
        };
        
        let name_str = if use_colors {
            check.name.cyan().to_string()
        } else {
            check.name.clone()
        };
        
        output.push_str(&format!("{}: {}\n", status_str, name_str));
    }
    
    output.push('\n');
    
    if result.all_passed() {
        let msg = format!("All {} required variables present", result.total());
        output.push_str(&if use_colors { msg.green().to_string() } else { msg });
    } else {
        let msg = format!(
            "{} of {} required variables missing",
            result.fail_count(),
            result.total()
        );
        output.push_str(&if use_colors { msg.red().to_string() } else { msg });
    }
    output.push('\n');
    
    output
}

/// Truncate a string for display (spec: 50 chars for large values).
fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}... ({} chars total)", &s[..max_len], s.len())
    }
}

/// Truncate for large values (>1000 chars per spec section 8.3).
#[allow(dead_code)]
fn truncate_large(s: &str) -> String {
    if s.len() > 1000 {
        format!("{}... ({} chars total)", &s[..50], s.len())
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    
    #[test]
    fn test_format_compare_empty() {
        let result = CompareResult {
            files: vec!["a.env".to_string(), "b.env".to_string()],
            missing: HashMap::new(),
            different: HashMap::new(),
            same_count: 5,
            same: vec![],
        };
        
        let opts = OutputOptions { no_color: true, ..Default::default() };
        let output = format_compare(&result, &opts);
        
        assert!(output.contains("Comparing:"));
        assert!(output.contains("5 variables match"));
    }
    
    #[test]
    fn test_format_lint_no_issues() {
        let result = LintResult {
            filename: "test.env".to_string(),
            issues: vec![],
        };
        
        let opts = OutputOptions { no_color: true, ..Default::default() };
        let output = format_lint(&result, &opts);
        
        assert!(output.contains("No issues found"));
    }
    
    #[test]
    fn test_truncate() {
        assert_eq!(truncate("short", 10), "short");
        assert!(truncate("this is a very long string", 10).contains("..."));
    }
}
