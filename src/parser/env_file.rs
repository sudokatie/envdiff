//! EnvFile struct and related types.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Quote style for a variable value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuoteStyle {
    None,
    Single,
    Double,
    Backtick,
}

/// A single environment variable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVar {
    /// Variable name.
    pub name: String,
    /// Variable value (after quote removal and unescaping).
    pub value: String,
    /// Line number where defined.
    pub line: usize,
    /// Quote style used.
    pub quote_style: QuoteStyle,
    /// Whether `export` prefix was present.
    pub has_export: bool,
}

impl EnvVar {
    /// Create a new environment variable.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            line: 0,
            quote_style: QuoteStyle::None,
            has_export: false,
        }
    }
    
    /// Set line number.
    pub fn at_line(mut self, line: usize) -> Self {
        self.line = line;
        self
    }
    
    /// Set quote style.
    pub fn with_quotes(mut self, style: QuoteStyle) -> Self {
        self.quote_style = style;
        self
    }
    
    /// Set export prefix.
    pub fn with_export(mut self, has_export: bool) -> Self {
        self.has_export = has_export;
        self
    }
}

/// A comment line from the source file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    /// Line number.
    pub line: usize,
    /// Comment text (without leading # or ;).
    pub text: String,
}

/// A parsed .env file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvFile {
    /// Source filename.
    pub filename: String,
    /// Parsed variables in order of appearance.
    pub vars: Vec<EnvVar>,
    /// Comments from the source file.
    pub comments: Vec<Comment>,
    /// Index for fast lookup by name.
    #[serde(skip)]
    index: HashMap<String, usize>,
    /// Whether file has mixed line endings.
    pub mixed_line_endings: bool,
    /// Whether file is missing final newline.
    pub missing_final_newline: bool,
}

impl EnvFile {
    /// Create a new empty EnvFile.
    pub fn new(filename: impl Into<String>) -> Self {
        Self {
            filename: filename.into(),
            vars: Vec::new(),
            comments: Vec::new(),
            index: HashMap::new(),
            mixed_line_endings: false,
            missing_final_newline: false,
        }
    }
    
    /// Add a variable.
    pub fn add_var(&mut self, var: EnvVar) {
        let idx = self.vars.len();
        self.index.insert(var.name.clone(), idx);
        self.vars.push(var);
    }
    
    /// Add a comment.
    pub fn add_comment(&mut self, line: usize, text: String) {
        self.comments.push(Comment { line, text });
    }
    
    /// Get comments that appear before a given line.
    pub fn comments_before(&self, line: usize) -> Vec<&Comment> {
        self.comments.iter().filter(|c| c.line < line).collect()
    }
    
    /// Get the comment immediately before a variable (on the line directly above).
    pub fn comment_for_var(&self, var: &EnvVar) -> Option<&Comment> {
        self.comments.iter().find(|c| c.line + 1 == var.line)
    }
    
    /// Get a variable by name.
    pub fn get(&self, name: &str) -> Option<&EnvVar> {
        self.index.get(name).map(|&idx| &self.vars[idx])
    }
    
    /// Get all variable names.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.vars.iter().map(|v| v.name.as_str())
    }
    
    /// Check if a variable exists.
    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(name)
    }
    
    /// Get the number of variables.
    pub fn len(&self) -> usize {
        self.vars.len()
    }
    
    /// Check if empty.
    pub fn is_empty(&self) -> bool {
        self.vars.is_empty()
    }
    
    /// Find duplicate variable definitions.
    pub fn find_duplicates(&self) -> Vec<(&EnvVar, &EnvVar)> {
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut duplicates = Vec::new();
        
        for (idx, var) in self.vars.iter().enumerate() {
            if let Some(&first_idx) = seen.get(var.name.as_str()) {
                duplicates.push((&self.vars[first_idx], var));
            } else {
                seen.insert(&var.name, idx);
            }
        }
        
        duplicates
    }
    
    /// Iterate over variables.
    pub fn iter(&self) -> impl Iterator<Item = &EnvVar> {
        self.vars.iter()
    }
}

impl IntoIterator for EnvFile {
    type Item = EnvVar;
    type IntoIter = std::vec::IntoIter<EnvVar>;
    
    fn into_iter(self) -> Self::IntoIter {
        self.vars.into_iter()
    }
}

impl<'a> IntoIterator for &'a EnvFile {
    type Item = &'a EnvVar;
    type IntoIter = std::slice::Iter<'a, EnvVar>;
    
    fn into_iter(self) -> Self::IntoIter {
        self.vars.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_env_file_new() {
        let env = EnvFile::new("test.env");
        assert_eq!(env.filename, "test.env");
        assert!(env.is_empty());
    }
    
    #[test]
    fn test_add_and_get() {
        let mut env = EnvFile::new("test.env");
        env.add_var(EnvVar::new("FOO", "bar").at_line(1));
        env.add_var(EnvVar::new("BAZ", "qux").at_line(2));
        
        assert_eq!(env.len(), 2);
        assert_eq!(env.get("FOO").unwrap().value, "bar");
        assert_eq!(env.get("BAZ").unwrap().value, "qux");
        assert!(env.get("MISSING").is_none());
    }
    
    #[test]
    fn test_contains() {
        let mut env = EnvFile::new("test.env");
        env.add_var(EnvVar::new("FOO", "bar"));
        
        assert!(env.contains("FOO"));
        assert!(!env.contains("BAR"));
    }
    
    #[test]
    fn test_names() {
        let mut env = EnvFile::new("test.env");
        env.add_var(EnvVar::new("A", "1"));
        env.add_var(EnvVar::new("B", "2"));
        env.add_var(EnvVar::new("C", "3"));
        
        let names: Vec<_> = env.names().collect();
        assert_eq!(names, vec!["A", "B", "C"]);
    }
    
    #[test]
    fn test_find_duplicates() {
        let mut env = EnvFile::new("test.env");
        env.add_var(EnvVar::new("FOO", "first").at_line(1));
        env.add_var(EnvVar::new("BAR", "only").at_line(2));
        env.add_var(EnvVar::new("FOO", "second").at_line(3));
        
        let dups = env.find_duplicates();
        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].0.line, 1);
        assert_eq!(dups[0].1.line, 3);
    }
    
    #[test]
    fn test_iterate() {
        let mut env = EnvFile::new("test.env");
        env.add_var(EnvVar::new("A", "1"));
        env.add_var(EnvVar::new("B", "2"));
        
        let values: Vec<_> = env.iter().map(|v| &v.value).collect();
        assert_eq!(values, vec!["1", "2"]);
    }
}
