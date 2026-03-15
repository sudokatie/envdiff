//! .env file parser.
//!
//! Handles real-world .env variations including comments, quotes, exports, and multiline values.

mod env_file;
mod lexer;

pub use env_file::{EnvFile, EnvVar, QuoteStyle, Comment};
pub use lexer::Lexer;

use crate::config::Config;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use thiserror::Error;

/// Threshold for streaming parsing (1MB).
const STREAMING_THRESHOLD: u64 = 1024 * 1024;

/// Parser errors.
#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Cannot read file '{path}': {source}")]
    IoError {
        path: String,
        source: std::io::Error,
    },
    
    #[error("Cannot parse '{path}' at line {line}: {message}")]
    SyntaxError {
        path: String,
        line: usize,
        message: String,
    },
}

/// Parse an .env file from path.
pub fn parse_env_file<P: AsRef<Path>>(path: P) -> Result<EnvFile, ParseError> {
    parse_env_file_with_config(path, &Config::default())
}

/// Parse an .env file with custom config.
pub fn parse_env_file_with_config<P: AsRef<Path>>(path: P, _config: &Config) -> Result<EnvFile, ParseError> {
    let path = path.as_ref();
    
    // Check file size for streaming decision
    let metadata = std::fs::metadata(path).map_err(|e| ParseError::IoError {
        path: path.display().to_string(),
        source: e,
    })?;
    
    if metadata.len() > STREAMING_THRESHOLD {
        // Use streaming parser for large files
        parse_env_file_streaming(path)
    } else {
        // Load entire file for small files
        let content = std::fs::read_to_string(path).map_err(|e| ParseError::IoError {
            path: path.display().to_string(),
            source: e,
        })?;
        
        parse_env_content(&content, path.display().to_string())
    }
}

/// Stream-parse a large .env file line by line.
fn parse_env_file_streaming<P: AsRef<Path>>(path: P) -> Result<EnvFile, ParseError> {
    let path = path.as_ref();
    let file = File::open(path).map_err(|e| ParseError::IoError {
        path: path.display().to_string(),
        source: e,
    })?;
    
    let reader = BufReader::new(file);
    let mut env_file = EnvFile::new(path.display().to_string());
    let mut line_num = 0;
    
    for line_result in reader.lines() {
        line_num += 1;
        let line = line_result.map_err(|e| ParseError::IoError {
            path: path.display().to_string(),
            source: e,
        })?;
        
        let trimmed = line.trim();
        
        // Skip empty lines
        if trimmed.is_empty() {
            continue;
        }
        
        // Handle comments
        if let Some(comment) = trimmed.strip_prefix('#') {
            let text = comment.trim_start().to_string();
            env_file.add_comment(line_num, text);
            continue;
        }
        if let Some(comment) = trimmed.strip_prefix(';') {
            let text = comment.trim_start().to_string();
            env_file.add_comment(line_num, text);
            continue;
        }
        
        // Parse variable line
        if let Some(var) = parse_line_simple(&line, line_num) {
            env_file.add_var(var);
        }
    }
    
    // For streaming, we can't easily detect mixed line endings or missing final newline
    // without reading raw bytes. For now, leave these as false for large files.
    env_file.mixed_line_endings = false;
    env_file.missing_final_newline = false;
    
    Ok(env_file)
}

/// Simple line parser for streaming (handles most common cases).
fn parse_line_simple(line: &str, line_num: usize) -> Option<EnvVar> {
    let line = line.trim();
    
    // Check for export prefix
    let (has_export, line) = if let Some(rest) = line.strip_prefix("export ") {
        (true, rest)
    } else {
        (false, line)
    };
    
    // Find the equals sign
    let eq_pos = line.find('=')?;
    
    let name = line[..eq_pos].trim().to_string();
    if name.is_empty() {
        return None;
    }
    
    let value_part = &line[eq_pos + 1..];
    let (value, quote_style) = parse_value_simple(value_part);
    
    Some(EnvVar {
        name,
        value,
        line: line_num,
        quote_style,
        has_export,
    })
}

/// Simple value parser for streaming.
fn parse_value_simple(value_part: &str) -> (String, QuoteStyle) {
    let value_part = value_part.trim_start();
    
    if value_part.is_empty() {
        return (String::new(), QuoteStyle::None);
    }
    
    let first_char = value_part.chars().next().unwrap();
    
    match first_char {
        '"' => {
            // Double quoted - find closing quote
            if let Some(end) = find_closing_quote(&value_part[1..], '"') {
                let inner = &value_part[1..1+end];
                (unescape_value(inner), QuoteStyle::Double)
            } else {
                (value_part.to_string(), QuoteStyle::None)
            }
        }
        '\'' => {
            // Single quoted - find closing quote
            if let Some(end) = find_closing_quote(&value_part[1..], '\'') {
                let inner = &value_part[1..1+end];
                (inner.to_string(), QuoteStyle::Single)
            } else {
                (value_part.to_string(), QuoteStyle::None)
            }
        }
        '`' => {
            // Backtick quoted - find closing
            if let Some(end) = find_closing_quote(&value_part[1..], '`') {
                let inner = &value_part[1..1+end];
                (inner.to_string(), QuoteStyle::Backtick)
            } else {
                (value_part.to_string(), QuoteStyle::None)
            }
        }
        _ => {
            // Unquoted - stop at # (comment)
            let value = if let Some(hash_pos) = value_part.find('#') {
                value_part[..hash_pos].trim_end()
            } else {
                value_part.trim_end()
            };
            (value.to_string(), QuoteStyle::None)
        }
    }
}

/// Find closing quote, handling escapes for double quotes.
fn find_closing_quote(s: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' && quote == '"' {
            escaped = true;
            continue;
        }
        if c == quote {
            return Some(i);
        }
    }
    None
}

/// Unescape a double-quoted value.
fn unescape_value(s: &str) -> String {
    let mut result = String::new();
    let mut escaped = false;
    
    for c in s.chars() {
        if escaped {
            match c {
                'n' => result.push('\n'),
                't' => result.push('\t'),
                'r' => result.push('\r'),
                '\\' => result.push('\\'),
                '"' => result.push('"'),
                _ => {
                    result.push('\\');
                    result.push(c);
                }
            }
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else {
            result.push(c);
        }
    }
    
    result
}

/// Parse .env content from a string.
pub fn parse_env_content(content: &str, filename: String) -> Result<EnvFile, ParseError> {
    let mut env_file = EnvFile::new(filename.clone());
    
    // Detect mixed line endings
    let has_crlf = content.contains("\r\n");
    let has_lf_only = content.contains('\n') && !content.contains("\r\n");
    env_file.mixed_line_endings = has_crlf && has_lf_only;
    
    // Check for final newline
    env_file.missing_final_newline = !content.is_empty() && !content.ends_with('\n');
    
    // Normalize content
    let normalized = normalize_content(content);
    
    // Extract comments before parsing variables
    extract_comments(&normalized, &mut env_file);
    
    let mut lexer = Lexer::new(&normalized);
    
    while let Some(result) = lexer.next_var() {
        match result {
            Ok(var) => env_file.add_var(var),
            Err(msg) => {
                return Err(ParseError::SyntaxError {
                    path: filename,
                    line: lexer.line(),
                    message: msg,
                });
            }
        }
    }
    
    Ok(env_file)
}

/// Extract comments from content.
fn extract_comments(content: &str, env_file: &mut EnvFile) {
    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(comment) = trimmed.strip_prefix('#') {
            let text = comment.trim_start().to_string();
            env_file.add_comment(line_num + 1, text);
        } else if let Some(comment) = trimmed.strip_prefix(';') {
            let text = comment.trim_start().to_string();
            env_file.add_comment(line_num + 1, text);
        }
    }
}

/// Normalize file content: strip BOM, normalize line endings.
fn normalize_content(content: &str) -> String {
    // Strip BOM
    let content = content.strip_prefix('\u{FEFF}').unwrap_or(content);
    
    // Normalize CRLF to LF
    content.replace("\r\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_simple() {
        let content = "FOO=bar\nBAZ=qux\n";
        let env = parse_env_content(content, "test".into()).unwrap();
        assert_eq!(env.vars.len(), 2);
        assert_eq!(env.get("FOO").unwrap().value, "bar");
        assert_eq!(env.get("BAZ").unwrap().value, "qux");
    }
    
    #[test]
    fn test_parse_quoted() {
        let content = r#"
DOUBLE="double quoted"
SINGLE='single quoted'
BACK=`backtick quoted`
"#;
        let env = parse_env_content(content, "test".into()).unwrap();
        assert_eq!(env.get("DOUBLE").unwrap().value, "double quoted");
        assert_eq!(env.get("SINGLE").unwrap().value, "single quoted");
        assert_eq!(env.get("BACK").unwrap().value, "backtick quoted");
    }
    
    #[test]
    fn test_parse_export() {
        let content = "export EXPORTED=value\n";
        let env = parse_env_content(content, "test".into()).unwrap();
        let var = env.get("EXPORTED").unwrap();
        assert_eq!(var.value, "value");
        assert!(var.has_export);
    }
    
    #[test]
    fn test_parse_empty_value() {
        let content = "EMPTY=\nNOVALUE\n";
        let env = parse_env_content(content, "test".into()).unwrap();
        assert_eq!(env.get("EMPTY").unwrap().value, "");
        assert_eq!(env.get("NOVALUE").unwrap().value, "");
    }
    
    #[test]
    fn test_parse_comments() {
        let content = "# Comment\n; Also comment\nFOO=bar\n";
        let env = parse_env_content(content, "test".into()).unwrap();
        assert_eq!(env.vars.len(), 1);
    }
    
    #[test]
    fn test_normalize_bom() {
        let content = "\u{FEFF}FOO=bar\n";
        let env = parse_env_content(content, "test".into()).unwrap();
        assert_eq!(env.get("FOO").unwrap().value, "bar");
    }
    
    #[test]
    fn test_normalize_crlf() {
        let content = "FOO=bar\r\nBAZ=qux\r\n";
        let env = parse_env_content(content, "test".into()).unwrap();
        assert_eq!(env.vars.len(), 2);
    }
}
