//! Markdown output formatting.

use crate::compare::CompareResult;
use crate::lint::LintResult;
use crate::check::CheckResult;

/// Format compare result as Markdown.
pub fn format_compare(result: &CompareResult) -> String {
    let mut output = String::new();
    
    // Header
    output.push_str(&format!(
        "## Environment Comparison: {}\n\n",
        result.files.join(" vs ")
    ));
    
    // Missing in each file
    for (filename, missing) in &result.missing {
        if missing.is_empty() {
            continue;
        }
        
        output.push_str(&format!("### Missing in {}\n", filename));
        for var in missing {
            output.push_str(&format!("- `{}`\n", var));
        }
        output.push('\n');
    }
    
    // Different values
    if !result.different.is_empty() {
        output.push_str("### Different Values\n");
        
        // Build table header
        output.push_str("| Variable |");
        for file in &result.files {
            output.push_str(&format!(" {} |", file));
        }
        output.push('\n');
        
        // Table separator
        output.push_str("|----------|");
        for _ in &result.files {
            output.push_str("------|");
        }
        output.push('\n');
        
        // Table rows
        for (var_name, values) in &result.different {
            output.push_str(&format!("| `{}` |", var_name));
            for file in &result.files {
                let value = values.get(file).map(|v| escape_md(v)).unwrap_or_else(|| "-".to_string());
                output.push_str(&format!(" {} |", truncate(&value, 30)));
            }
            output.push('\n');
        }
        output.push('\n');
    }
    
    // Summary
    output.push_str("### Summary\n");
    output.push_str(&format!("{} variables match\n", result.same_count));
    
    output
}

/// Format lint result as Markdown.
pub fn format_lint(result: &LintResult) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("## Lint Results: {}\n\n", result.filename));
    
    if result.issues.is_empty() {
        output.push_str("No issues found.\n");
        return output;
    }
    
    output.push_str("| Line | Level | Message | Rule |\n");
    output.push_str("|------|-------|---------|------|\n");
    
    for issue in &result.issues {
        let line = if issue.line > 0 {
            issue.line.to_string()
        } else {
            "-".to_string()
        };
        
        output.push_str(&format!(
            "| {} | {} | {} | `{}` |\n",
            line,
            issue.level,
            escape_md(&issue.message),
            issue.rule
        ));
    }
    
    output.push_str(&format!(
        "\n**Summary:** {} error(s), {} warning(s)\n",
        result.error_count(),
        result.warning_count()
    ));
    
    output
}

/// Format check result as Markdown.
pub fn format_check(result: &CheckResult) -> String {
    let mut output = String::new();
    
    output.push_str("## Required Variables Check\n\n");
    
    output.push_str("| Variable | Status |\n");
    output.push_str("|----------|--------|\n");
    
    for check in &result.checks {
        let status_emoji = if check.status.is_pass() { "✓" } else { "✗" };
        output.push_str(&format!(
            "| `{}` | {} {} |\n",
            check.name,
            status_emoji,
            check.status
        ));
    }
    
    output.push_str(&format!(
        "\n**Summary:** {} of {} required variables {}\n",
        result.pass_count(),
        result.total(),
        if result.all_passed() { "present" } else { "verified" }
    ));
    
    output
}

/// Escape Markdown special characters.
fn escape_md(s: &str) -> String {
    s.replace('|', "\\|")
     .replace('`', "\\`")
     .replace('\n', " ")
}

/// Truncate a string.
fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    
    #[test]
    fn test_format_compare_markdown() {
        let mut missing = HashMap::new();
        missing.insert("b.env".to_string(), vec!["MISSING_VAR".to_string()]);
        
        let result = CompareResult {
            files: vec!["a.env".to_string(), "b.env".to_string()],
            missing,
            different: HashMap::new(),
            same_count: 5,
            same: vec![],
        };
        
        let md = format_compare(&result);
        
        assert!(md.contains("## Environment Comparison"));
        assert!(md.contains("### Missing in b.env"));
        assert!(md.contains("`MISSING_VAR`"));
    }
    
    #[test]
    fn test_format_lint_markdown() {
        let result = LintResult {
            filename: "test.env".to_string(),
            issues: vec![],
        };
        
        let md = format_lint(&result);
        
        assert!(md.contains("## Lint Results"));
        assert!(md.contains("No issues found"));
    }
    
    #[test]
    fn test_escape_md() {
        assert_eq!(escape_md("foo|bar"), "foo\\|bar");
        assert_eq!(escape_md("line1\nline2"), "line1 line2");
    }
}
