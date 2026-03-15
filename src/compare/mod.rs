//! Compare .env files.

pub mod diff;
mod matrix;

pub use diff::{CompareResult, Difference, compare_files, compare_two};
pub use matrix::MatrixView;

use globset::{Glob, GlobSet, GlobSetBuilder};

/// Build a GlobSet from comma-separated patterns.
pub fn build_ignore_patterns(patterns: &str) -> Result<GlobSet, globset::Error> {
    let mut builder = GlobSetBuilder::new();
    
    for pattern in patterns.split(',') {
        let pattern = pattern.trim();
        if !pattern.is_empty() {
            builder.add(Glob::new(pattern)?);
        }
    }
    
    builder.build()
}

/// Check if a variable name should be ignored.
pub fn should_ignore(name: &str, ignore_set: Option<&GlobSet>) -> bool {
    match ignore_set {
        Some(set) => set.is_match(name),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_build_ignore_patterns() {
        let set = build_ignore_patterns("FOO,BAR_*,*_SECRET").unwrap();
        assert!(set.is_match("FOO"));
        assert!(set.is_match("BAR_TEST"));
        assert!(set.is_match("MY_SECRET"));
        assert!(!set.is_match("OTHER"));
    }
    
    #[test]
    fn test_should_ignore() {
        let set = build_ignore_patterns("DEBUG,*_KEY").unwrap();
        assert!(should_ignore("DEBUG", Some(&set)));
        assert!(should_ignore("API_KEY", Some(&set)));
        assert!(!should_ignore("OTHER", Some(&set)));
        assert!(!should_ignore("DEBUG", None));
    }
}
