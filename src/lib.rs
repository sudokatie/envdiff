//! envdiff - Compare .env files across environments.
//!
//! Spot missing vars, different values, and dangerous defaults before they hit production.

pub mod cli;
pub mod compare;
pub mod check;
pub mod config;
pub mod lint;
pub mod output;
pub mod parser;
pub mod template;

pub use cli::Cli;
pub use compare::{CompareResult, compare_files};
pub use check::{CheckResult, check_required};
pub use config::Config;
pub use lint::{LintResult, LintIssue, LintLevel, lint_file};
pub use parser::{EnvFile, EnvVar, QuoteStyle, parse_env_file};
pub use template::generate_template;
