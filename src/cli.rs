//! CLI argument parsing.

use clap::{Parser, Subcommand};

/// envdiff - Compare .env files across environments.
#[derive(Parser, Debug)]
#[command(name = "envdiff")]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Command to run.
    #[command(subcommand)]
    pub command: Option<Command>,
    
    /// Files to compare (when no subcommand).
    #[arg(num_args = 2..)]
    pub files: Vec<String>,
    
    /// Include matching variables in output.
    #[arg(short = 'a', long)]
    pub all: bool,
    
    /// Hide actual values in output.
    #[arg(short = 'm', long)]
    pub mask_values: bool,
    
    /// Ignore variables matching patterns (comma-separated, supports globs).
    #[arg(short = 'i', long)]
    pub ignore: Option<String>,
    
    /// Config file path.
    #[arg(short = 'c', long)]
    pub config: Option<String>,
    
    /// Machine-friendly output (no colors, one issue per line).
    #[arg(long)]
    pub ci: bool,
    
    /// Output as JSON.
    #[arg(long)]
    pub json: bool,
    
    /// Output as Markdown.
    #[arg(long)]
    pub markdown: bool,
    
    /// No output, exit code only.
    #[arg(short = 'q', long)]
    pub quiet: bool,
    
    /// Disable colored output.
    #[arg(long)]
    pub no_color: bool,
}

/// Available commands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Static analysis for .env files.
    Lint {
        /// File to lint.
        file: String,
        
        /// Config file path.
        #[arg(short = 'c', long)]
        config: Option<String>,
        
        /// Output as JSON.
        #[arg(long)]
        json: bool,
        
        /// Output as Markdown.
        #[arg(long)]
        markdown: bool,
        
        /// Machine-friendly output.
        #[arg(long)]
        ci: bool,
        
        /// No output, exit code only.
        #[arg(short = 'q', long)]
        quiet: bool,
        
        /// Disable colored output.
        #[arg(long)]
        no_color: bool,
    },
    
    /// Generate .env.example from real .env.
    Template {
        /// Source file.
        file: String,
        
        /// Add auto-generated comments based on variable names.
        #[arg(long)]
        comments: bool,
        
        /// Keep original comments from source file.
        #[arg(long)]
        preserve_comments: bool,
        
        /// Sort variables alphabetically.
        #[arg(long)]
        sort: bool,
        
        /// Group variables by prefix.
        #[arg(long)]
        group: bool,
    },
    
    /// Verify required variables exist.
    Check {
        /// File to check.
        file: String,
        
        /// Required variables (comma-separated).
        #[arg(long)]
        required: Option<String>,
        
        /// File listing required variables (one per line).
        #[arg(long)]
        required_file: Option<String>,
        
        /// Output as JSON.
        #[arg(long)]
        json: bool,
        
        /// Output as Markdown.
        #[arg(long)]
        markdown: bool,
        
        /// Machine-friendly output.
        #[arg(long)]
        ci: bool,
        
        /// No output, exit code only.
        #[arg(short = 'q', long)]
        quiet: bool,
        
        /// Disable colored output.
        #[arg(long)]
        no_color: bool,
    },
}

impl Cli {
    /// Get the output format based on flags.
    pub fn output_format(&self) -> crate::output::OutputFormat {
        if self.json {
            crate::output::OutputFormat::Json
        } else if self.markdown {
            crate::output::OutputFormat::Markdown
        } else if self.ci {
            crate::output::OutputFormat::Ci
        } else {
            crate::output::OutputFormat::Human
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_compare() {
        let cli = Cli::parse_from(["envdiff", ".env", ".env.prod"]);
        assert_eq!(cli.files, vec![".env", ".env.prod"]);
        assert!(cli.command.is_none());
    }
    
    #[test]
    fn test_parse_lint() {
        let cli = Cli::parse_from(["envdiff", "lint", ".env"]);
        assert!(matches!(cli.command, Some(Command::Lint { .. })));
    }
    
    #[test]
    fn test_parse_template() {
        let cli = Cli::parse_from(["envdiff", "template", ".env", "--sort", "--comments"]);
        if let Some(Command::Template { file, sort, comments, .. }) = cli.command {
            assert_eq!(file, ".env");
            assert!(sort);
            assert!(comments);
        } else {
            panic!("Expected template command");
        }
    }
    
    #[test]
    fn test_parse_check() {
        let cli = Cli::parse_from(["envdiff", "check", ".env", "--required", "FOO,BAR"]);
        if let Some(Command::Check { file, required, .. }) = cli.command {
            assert_eq!(file, ".env");
            assert_eq!(required, Some("FOO,BAR".to_string()));
        } else {
            panic!("Expected check command");
        }
    }
    
    #[test]
    fn test_output_format() {
        let cli = Cli::parse_from(["envdiff", "--json", ".env", ".env.prod"]);
        assert_eq!(cli.output_format(), crate::output::OutputFormat::Json);
        
        let cli = Cli::parse_from(["envdiff", "--markdown", ".env", ".env.prod"]);
        assert_eq!(cli.output_format(), crate::output::OutputFormat::Markdown);
        
        let cli = Cli::parse_from(["envdiff", "--ci", ".env", ".env.prod"]);
        assert_eq!(cli.output_format(), crate::output::OutputFormat::Ci);
    }
}
