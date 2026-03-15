//! envdiff CLI.

use clap::Parser;
use envdiff::cli::{Cli, Command};
use envdiff::compare::{compare_files, build_ignore_patterns};
use envdiff::config::Config;
use envdiff::output::{OutputFormat, OutputOptions, format_compare, format_lint, format_check};
use envdiff::parser::parse_env_file;
use envdiff::template::{generate_template, TemplateOptions};
use envdiff::check::{check_required, check_required_from_file};
use envdiff::lint::lint_env_file;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = Cli::parse();
    
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Error: {}", e);
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cli.command {
        Some(Command::Lint { file, config, json, markdown, ci, quiet, no_color }) => {
            run_lint(&file, config.as_deref(), json, markdown, ci, quiet, no_color)
        }
        Some(Command::Template { file, comments, preserve_comments, sort, group }) => {
            run_template(&file, comments, preserve_comments, sort, group)
        }
        Some(Command::Check { file, required, required_file, json, markdown, ci, quiet, no_color }) => {
            run_check(&file, required.as_deref(), required_file.as_deref(), json, markdown, ci, quiet, no_color)
        }
        None => {
            if cli.files.len() >= 2 {
                run_compare(&cli)
            } else if cli.files.len() == 1 {
                // Single file - default to lint
                run_lint(&cli.files[0], cli.config.as_deref(), cli.json, cli.markdown, cli.ci, cli.quiet, cli.no_color)
            } else {
                eprintln!("Usage: envdiff <file1> <file2> [files...]");
                eprintln!("       envdiff lint <file>");
                eprintln!("       envdiff template <file>");
                eprintln!("       envdiff check <file> --required VAR1,VAR2");
                Ok(ExitCode::from(2))
            }
        }
    }
}

fn run_compare(cli: &Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let ignore = cli.ignore.as_ref()
        .map(|p| build_ignore_patterns(p))
        .transpose()?;
    
    let result = compare_files(&cli.files, ignore.as_ref(), cli.all)?;
    
    let options = OutputOptions {
        format: cli.output_format(),
        mask_values: cli.mask_values,
        include_same: cli.all,
        no_color: cli.no_color,
        quiet: cli.quiet,
    };
    
    let output = format_compare(&result, &options);
    if !output.is_empty() {
        print!("{}", output);
    }
    
    if result.has_differences() {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_lint(
    file: &str,
    config_path: Option<&str>,
    json: bool,
    markdown: bool,
    ci: bool,
    quiet: bool,
    no_color: bool,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let config = match config_path {
        Some(path) => Config::load(path)?,
        None => Config::load_default(),
    };
    
    let env_file = parse_env_file(file)?;
    let result = lint_env_file(&env_file, &config);
    
    let format = if json {
        OutputFormat::Json
    } else if markdown {
        OutputFormat::Markdown
    } else if ci {
        OutputFormat::Ci
    } else {
        OutputFormat::Human
    };
    
    let options = OutputOptions {
        format,
        no_color,
        quiet,
        ..Default::default()
    };
    
    let output = format_lint(&result, &options);
    if !output.is_empty() {
        print!("{}", output);
    }
    
    if result.has_errors() {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_template(
    file: &str,
    comments: bool,
    preserve_comments: bool,
    sort: bool,
    group: bool,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let env_file = parse_env_file(file)?;
    
    let options = TemplateOptions {
        add_comments: comments,
        preserve_comments,
        sort,
        group_by_prefix: group,
    };
    
    let template = generate_template(&env_file, &options);
    print!("{}", template);
    
    Ok(ExitCode::SUCCESS)
}

fn run_check(
    file: &str,
    required: Option<&str>,
    required_file: Option<&str>,
    json: bool,
    markdown: bool,
    ci: bool,
    quiet: bool,
    no_color: bool,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let env_file = parse_env_file(file)?;
    
    let result = if let Some(req_file) = required_file {
        check_required_from_file(&env_file, req_file)?
    } else if let Some(req_str) = required {
        let required_vars: Vec<String> = req_str
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        check_required(&env_file, &required_vars)
    } else {
        eprintln!("Error: Must specify --required or --required-file");
        return Ok(ExitCode::from(2));
    };
    
    let format = if json {
        OutputFormat::Json
    } else if markdown {
        OutputFormat::Markdown
    } else if ci {
        OutputFormat::Ci
    } else {
        OutputFormat::Human
    };
    
    let options = OutputOptions {
        format,
        no_color,
        quiet,
        ..Default::default()
    };
    
    let output = format_check(&result, &options);
    if !output.is_empty() {
        print!("{}", output);
    }
    
    if result.all_passed() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}
