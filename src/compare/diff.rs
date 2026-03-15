//! Comparison logic for .env files.

use crate::parser::{EnvFile, parse_env_file, ParseError};
use globset::GlobSet;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Result of comparing env files.
#[derive(Debug, Clone, Serialize)]
pub struct CompareResult {
    /// Filenames compared.
    pub files: Vec<String>,
    /// Variables missing in each file (filename -> [var names]).
    pub missing: HashMap<String, Vec<String>>,
    /// Variables with different values (var name -> {filename -> value}).
    pub different: HashMap<String, HashMap<String, String>>,
    /// Count of variables with same value across all files.
    pub same_count: usize,
    /// Names of variables that are same (only populated with --all).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub same: Vec<String>,
}

impl CompareResult {
    /// Create a new empty result.
    pub fn new(files: Vec<String>) -> Self {
        Self {
            files,
            missing: HashMap::new(),
            different: HashMap::new(),
            same_count: 0,
            same: Vec::new(),
        }
    }
    
    /// Check if there are any differences.
    pub fn has_differences(&self) -> bool {
        !self.missing.values().all(|v| v.is_empty()) || !self.different.is_empty()
    }
    
    /// Get total number of issues.
    pub fn issue_count(&self) -> usize {
        let missing: usize = self.missing.values().map(|v| v.len()).sum();
        missing + self.different.len()
    }
}

/// A single difference between files.
#[derive(Debug, Clone, Serialize)]
pub struct Difference {
    pub var_name: String,
    pub values: HashMap<String, Option<String>>,
}

/// Compare multiple .env files.
pub fn compare_files<P: AsRef<Path>>(
    paths: &[P],
    ignore: Option<&GlobSet>,
    include_same: bool,
) -> Result<CompareResult, ParseError> {
    let mut env_files = Vec::new();
    
    for path in paths {
        env_files.push(parse_env_file(path)?);
    }
    
    Ok(compare_env_files(&env_files, ignore, include_same))
}

/// Compare two env files (convenience function).
pub fn compare_two(
    file1: &EnvFile,
    file2: &EnvFile,
    ignore: Option<&GlobSet>,
    include_same: bool,
) -> CompareResult {
    compare_env_files(&[file1.clone(), file2.clone()], ignore, include_same)
}

/// Compare parsed env files.
pub fn compare_env_files(
    files: &[EnvFile],
    ignore: Option<&GlobSet>,
    include_same: bool,
) -> CompareResult {
    if files.is_empty() {
        return CompareResult::new(vec![]);
    }
    
    let filenames: Vec<String> = files.iter().map(|f| f.filename.clone()).collect();
    let mut result = CompareResult::new(filenames.clone());
    
    // Initialize missing map for each file
    for filename in &filenames {
        result.missing.insert(filename.clone(), Vec::new());
    }
    
    // Collect all variable names
    let mut all_names: HashSet<&str> = HashSet::new();
    for file in files {
        for name in file.names() {
            all_names.insert(name);
        }
    }
    
    // Check each variable
    for name in all_names {
        // Skip ignored variables
        if let Some(ignore_set) = ignore {
            if ignore_set.is_match(name) {
                continue;
            }
        }
        
        // Collect values from each file
        let mut values: HashMap<String, Option<String>> = HashMap::new();
        for file in files {
            let value = file.get(name).map(|v| v.value.clone());
            values.insert(file.filename.clone(), value);
        }
        
        // Check for missing
        let present_count = values.values().filter(|v| v.is_some()).count();
        
        if present_count == 0 {
            // Shouldn't happen if name came from a file
            continue;
        }
        
        if present_count < files.len() {
            // Some files are missing this variable
            for (filename, value) in &values {
                if value.is_none() {
                    result.missing.get_mut(filename).unwrap().push(name.to_string());
                }
            }
            continue;
        }
        
        // All files have this variable - check if values differ
        let first_value = values.values().find_map(|v| v.as_ref()).unwrap();
        let all_same = values.values().all(|v| v.as_ref() == Some(first_value));
        
        if all_same {
            result.same_count += 1;
            if include_same {
                result.same.push(name.to_string());
            }
        } else {
            // Values differ
            let diff_values: HashMap<String, String> = values
                .into_iter()
                .filter_map(|(k, v)| v.map(|val| (k, val)))
                .collect();
            result.different.insert(name.to_string(), diff_values);
        }
    }
    
    // Sort the results for consistent output
    for vars in result.missing.values_mut() {
        vars.sort();
    }
    result.same.sort();
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::EnvVar;
    
    fn make_env(filename: &str, vars: &[(&str, &str)]) -> EnvFile {
        let mut env = EnvFile::new(filename);
        for (name, value) in vars {
            env.add_var(EnvVar::new(*name, *value));
        }
        env
    }
    
    #[test]
    fn test_compare_identical() {
        let env1 = make_env("a.env", &[("FOO", "bar"), ("BAZ", "qux")]);
        let env2 = make_env("b.env", &[("FOO", "bar"), ("BAZ", "qux")]);
        
        let result = compare_two(&env1, &env2, None, false);
        
        assert!(!result.has_differences());
        assert_eq!(result.same_count, 2);
    }
    
    #[test]
    fn test_compare_missing() {
        let env1 = make_env("a.env", &[("FOO", "bar"), ("EXTRA", "val")]);
        let env2 = make_env("b.env", &[("FOO", "bar")]);
        
        let result = compare_two(&env1, &env2, None, false);
        
        assert!(result.has_differences());
        assert_eq!(result.missing.get("b.env").unwrap(), &["EXTRA"]);
        assert!(result.missing.get("a.env").unwrap().is_empty());
    }
    
    #[test]
    fn test_compare_different_values() {
        let env1 = make_env("a.env", &[("FOO", "bar")]);
        let env2 = make_env("b.env", &[("FOO", "baz")]);
        
        let result = compare_two(&env1, &env2, None, false);
        
        assert!(result.has_differences());
        assert!(result.different.contains_key("FOO"));
        assert_eq!(result.different.get("FOO").unwrap().get("a.env").unwrap(), "bar");
        assert_eq!(result.different.get("FOO").unwrap().get("b.env").unwrap(), "baz");
    }
    
    #[test]
    fn test_compare_with_ignore() {
        use super::super::build_ignore_patterns;
        
        let env1 = make_env("a.env", &[("FOO", "bar"), ("DEBUG", "true")]);
        let env2 = make_env("b.env", &[("FOO", "bar"), ("DEBUG", "false")]);
        
        let ignore = build_ignore_patterns("DEBUG").unwrap();
        let result = compare_two(&env1, &env2, Some(&ignore), false);
        
        assert!(!result.has_differences());
        assert_eq!(result.same_count, 1); // Only FOO counted
    }
    
    #[test]
    fn test_compare_include_same() {
        let env1 = make_env("a.env", &[("FOO", "bar"), ("BAZ", "qux")]);
        let env2 = make_env("b.env", &[("FOO", "bar"), ("BAZ", "qux")]);
        
        let result = compare_two(&env1, &env2, None, true);
        
        assert_eq!(result.same.len(), 2);
        assert!(result.same.contains(&"FOO".to_string()));
        assert!(result.same.contains(&"BAZ".to_string()));
    }
    
    #[test]
    fn test_compare_multi_file() {
        let env1 = make_env("a.env", &[("FOO", "a"), ("COMMON", "same")]);
        let env2 = make_env("b.env", &[("FOO", "b"), ("COMMON", "same")]);
        let env3 = make_env("c.env", &[("FOO", "c"), ("COMMON", "same")]);
        
        let result = compare_env_files(&[env1, env2, env3], None, false);
        
        assert_eq!(result.same_count, 1);
        assert!(result.different.contains_key("FOO"));
        assert_eq!(result.different.get("FOO").unwrap().len(), 3);
    }
}
