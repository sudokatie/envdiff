//! Matrix view for multi-file comparison.

use crate::parser::EnvFile;
use std::collections::HashSet;

/// A row in the matrix view.
#[derive(Debug, Clone)]
pub struct MatrixRow {
    pub var_name: String,
    pub values: Vec<Option<String>>,
}

/// Matrix view for comparing multiple files.
#[derive(Debug, Clone)]
pub struct MatrixView {
    pub filenames: Vec<String>,
    pub rows: Vec<MatrixRow>,
}

impl MatrixView {
    /// Build a matrix view from multiple env files.
    pub fn from_files(files: &[EnvFile], mask_values: bool) -> Self {
        let filenames: Vec<String> = files.iter().map(|f| f.filename.clone()).collect();
        
        // Collect all variable names in order of first appearance
        let mut all_names: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        
        for file in files {
            for var in &file.vars {
                if !seen.contains(&var.name) {
                    seen.insert(var.name.clone());
                    all_names.push(var.name.clone());
                }
            }
        }
        
        // Build rows
        let rows: Vec<MatrixRow> = all_names
            .into_iter()
            .map(|name| {
                let values: Vec<Option<String>> = files
                    .iter()
                    .map(|file| {
                        file.get(&name).map(|var| {
                            if mask_values {
                                "[set]".to_string()
                            } else {
                                truncate_value(&var.value, 30)
                            }
                        })
                    })
                    .collect();
                
                MatrixRow {
                    var_name: name,
                    values,
                }
            })
            .collect();
        
        MatrixView { filenames, rows }
    }
    
    /// Get rows where values differ between files.
    pub fn different_rows(&self) -> Vec<&MatrixRow> {
        self.rows
            .iter()
            .filter(|row| {
                let present_values: Vec<_> = row.values.iter().filter_map(|v| v.as_ref()).collect();
                if present_values.len() <= 1 {
                    // Missing in some files
                    return true;
                }
                // Check if all present values are the same
                let first = present_values[0];
                !present_values.iter().all(|v| *v == first)
            })
            .collect()
    }
    
    /// Get rows where variable is missing in at least one file.
    pub fn missing_rows(&self) -> Vec<&MatrixRow> {
        self.rows
            .iter()
            .filter(|row| row.values.iter().any(|v| v.is_none()))
            .collect()
    }
}

/// Truncate a value for display.
fn truncate_value(value: &str, max_len: usize) -> String {
    if value.len() <= max_len {
        value.to_string()
    } else {
        format!("{}...", &value[..max_len])
    }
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
    fn test_matrix_view_basic() {
        let env1 = make_env("a.env", &[("FOO", "a"), ("BAR", "same")]);
        let env2 = make_env("b.env", &[("FOO", "b"), ("BAR", "same")]);
        
        let matrix = MatrixView::from_files(&[env1, env2], false);
        
        assert_eq!(matrix.filenames.len(), 2);
        assert_eq!(matrix.rows.len(), 2);
    }
    
    #[test]
    fn test_matrix_view_missing() {
        let env1 = make_env("a.env", &[("FOO", "a"), ("EXTRA", "val")]);
        let env2 = make_env("b.env", &[("FOO", "b")]);
        
        let matrix = MatrixView::from_files(&[env1, env2], false);
        
        let extra_row = matrix.rows.iter().find(|r| r.var_name == "EXTRA").unwrap();
        assert!(extra_row.values[0].is_some());
        assert!(extra_row.values[1].is_none());
    }
    
    #[test]
    fn test_matrix_view_masked() {
        let env1 = make_env("a.env", &[("SECRET", "my-secret-value")]);
        let env2 = make_env("b.env", &[("SECRET", "other-secret")]);
        
        let matrix = MatrixView::from_files(&[env1, env2], true);
        
        let row = &matrix.rows[0];
        assert_eq!(row.values[0].as_ref().unwrap(), "[set]");
        assert_eq!(row.values[1].as_ref().unwrap(), "[set]");
    }
    
    #[test]
    fn test_different_rows() {
        let env1 = make_env("a.env", &[("SAME", "val"), ("DIFF", "a")]);
        let env2 = make_env("b.env", &[("SAME", "val"), ("DIFF", "b")]);
        
        let matrix = MatrixView::from_files(&[env1, env2], false);
        let diff = matrix.different_rows();
        
        assert_eq!(diff.len(), 1);
        assert_eq!(diff[0].var_name, "DIFF");
    }
    
    #[test]
    fn test_truncate_value() {
        assert_eq!(truncate_value("short", 10), "short");
        assert_eq!(truncate_value("this is a very long value", 10), "this is a ...");
    }
}
