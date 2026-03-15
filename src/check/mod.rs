//! Check required variables.

mod required;

pub use required::{CheckResult, CheckStatus, VariableCheck, check_required, check_required_from_file};

use crate::parser::{parse_env_file, ParseError};
use std::path::Path;

/// Check required variables in a file.
pub fn check_file<P: AsRef<Path>>(
    env_path: P,
    required: &[String],
) -> Result<CheckResult, ParseError> {
    let env_file = parse_env_file(env_path)?;
    Ok(check_required(&env_file, required))
}

/// Check required variables from a requirements file.
pub fn check_file_with_required_file<P1: AsRef<Path>, P2: AsRef<Path>>(
    env_path: P1,
    required_path: P2,
) -> Result<CheckResult, ParseError> {
    let env_file = parse_env_file(env_path)?;
    check_required_from_file(&env_file, required_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;
    
    #[test]
    fn test_check_file_all_present() {
        let tmp = TempDir::new().unwrap();
        let env_path = tmp.path().join(".env");
        fs::write(&env_path, "FOO=bar\nBAZ=qux\n").unwrap();
        
        let result = check_file(&env_path, &["FOO".to_string(), "BAZ".to_string()]).unwrap();
        
        assert!(result.all_passed());
        assert_eq!(result.pass_count(), 2);
    }
    
    #[test]
    fn test_check_file_missing() {
        let tmp = TempDir::new().unwrap();
        let env_path = tmp.path().join(".env");
        fs::write(&env_path, "FOO=bar\n").unwrap();
        
        let result = check_file(&env_path, &["FOO".to_string(), "MISSING".to_string()]).unwrap();
        
        assert!(!result.all_passed());
        assert_eq!(result.pass_count(), 1);
        assert_eq!(result.fail_count(), 1);
    }
    
    #[test]
    fn test_check_with_required_file() {
        let tmp = TempDir::new().unwrap();
        let env_path = tmp.path().join(".env");
        let req_path = tmp.path().join(".env.required");
        
        fs::write(&env_path, "FOO=bar\nBAZ=qux\n").unwrap();
        fs::write(&req_path, "FOO\nBAZ\n").unwrap();
        
        let result = check_file_with_required_file(&env_path, &req_path).unwrap();
        
        assert!(result.all_passed());
    }
}
