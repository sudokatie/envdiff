//! Output formatting.

pub mod human;
pub mod json;
pub mod markdown;
pub mod ci;

use crate::compare::CompareResult;
use crate::lint::LintResult;
use crate::check::CheckResult;

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Human-readable with colors.
    #[default]
    Human,
    /// CI-friendly (no colors, one issue per line).
    Ci,
    /// JSON.
    Json,
    /// Markdown.
    Markdown,
}

/// Output options.
#[derive(Debug, Clone, Default)]
pub struct OutputOptions {
    /// Output format.
    pub format: OutputFormat,
    /// Mask actual values.
    pub mask_values: bool,
    /// Include matching variables.
    pub include_same: bool,
    /// Disable colors.
    pub no_color: bool,
    /// Quiet mode (no output).
    pub quiet: bool,
}

impl OutputOptions {
    /// Check if colors should be used.
    pub fn use_colors(&self) -> bool {
        if self.no_color {
            return false;
        }
        
        if self.format != OutputFormat::Human {
            return false;
        }
        
        // Check environment
        if std::env::var("NO_COLOR").is_ok() {
            return false;
        }
        
        if std::env::var("TERM").map(|t| t == "dumb").unwrap_or(false) {
            return false;
        }
        
        // Check if stdout is a TTY
        atty_check()
    }
}

/// Check if stdout is a TTY (simplified).
fn atty_check() -> bool {
    // Use colored crate's detection
    colored::control::SHOULD_COLORIZE.should_colorize()
}

/// Format a compare result.
pub fn format_compare(result: &CompareResult, options: &OutputOptions) -> String {
    if options.quiet {
        return String::new();
    }
    
    match options.format {
        OutputFormat::Human => human::format_compare(result, options),
        OutputFormat::Ci => ci::format_compare(result),
        OutputFormat::Json => json::format_compare(result),
        OutputFormat::Markdown => markdown::format_compare(result),
    }
}

/// Format a lint result.
pub fn format_lint(result: &LintResult, options: &OutputOptions) -> String {
    if options.quiet {
        return String::new();
    }
    
    match options.format {
        OutputFormat::Human => human::format_lint(result, options),
        OutputFormat::Ci => ci::format_lint(result),
        OutputFormat::Json => json::format_lint(result),
        OutputFormat::Markdown => markdown::format_lint(result),
    }
}

/// Format a check result.
pub fn format_check(result: &CheckResult, options: &OutputOptions) -> String {
    if options.quiet {
        return String::new();
    }
    
    match options.format {
        OutputFormat::Human => human::format_check(result, options),
        OutputFormat::Ci => ci::format_check(result),
        OutputFormat::Json => json::format_check(result),
        OutputFormat::Markdown => markdown::format_check(result),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_output_options_default() {
        let opts = OutputOptions::default();
        assert_eq!(opts.format, OutputFormat::Human);
        assert!(!opts.mask_values);
        assert!(!opts.no_color);
    }
    
    #[test]
    fn test_use_colors_no_color_flag() {
        let opts = OutputOptions {
            no_color: true,
            ..Default::default()
        };
        assert!(!opts.use_colors());
    }
    
    #[test]
    fn test_use_colors_non_human_format() {
        let opts = OutputOptions {
            format: OutputFormat::Json,
            ..Default::default()
        };
        assert!(!opts.use_colors());
    }
}
