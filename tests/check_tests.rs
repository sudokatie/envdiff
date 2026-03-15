//! Check tests.

use envdiff::check::{check_required, check_required_from_file, CheckStatus};
use envdiff::parser::{EnvFile, EnvVar};
use tempfile::TempDir;
use std::fs;

fn make_env(vars: &[(&str, &str)]) -> EnvFile {
    let mut env = EnvFile::new("test.env");
    for (name, value) in vars {
        env.add_var(EnvVar::new(*name, *value));
    }
    env
}

#[test]
fn test_check_all_present() {
    let env = make_env(&[("FOO", "bar"), ("BAZ", "qux")]);
    let result = check_required(&env, &["FOO".to_string(), "BAZ".to_string()]);
    
    assert!(result.all_passed());
    assert_eq!(result.pass_count(), 2);
    assert_eq!(result.fail_count(), 0);
}

#[test]
fn test_check_missing() {
    let env = make_env(&[("FOO", "bar")]);
    let result = check_required(&env, &["FOO".to_string(), "MISSING".to_string()]);
    
    assert!(!result.all_passed());
    assert_eq!(result.pass_count(), 1);
    assert_eq!(result.fail_count(), 1);
    
    let missing = result.checks.iter().find(|c| c.name == "MISSING").unwrap();
    assert_eq!(missing.status, CheckStatus::Missing);
}

#[test]
fn test_check_empty() {
    let env = make_env(&[("FOO", "bar"), ("EMPTY", "")]);
    let result = check_required(&env, &["FOO".to_string(), "EMPTY".to_string()]);
    
    assert!(!result.all_passed());
    
    let empty = result.checks.iter().find(|c| c.name == "EMPTY").unwrap();
    assert_eq!(empty.status, CheckStatus::Empty);
}

#[test]
fn test_check_from_file() {
    let env = make_env(&[("FOO", "bar"), ("BAZ", "qux")]);
    
    let tmp = TempDir::new().unwrap();
    let req_path = tmp.path().join("required");
    fs::write(&req_path, "FOO\nBAZ\n").unwrap();
    
    let result = check_required_from_file(&env, &req_path).unwrap();
    
    assert!(result.all_passed());
    assert_eq!(result.total(), 2);
}

#[test]
fn test_check_from_file_with_comments() {
    let env = make_env(&[("FOO", "bar")]);
    
    let tmp = TempDir::new().unwrap();
    let req_path = tmp.path().join("required");
    fs::write(&req_path, "# Comment\nFOO\n# Another comment\n").unwrap();
    
    let result = check_required_from_file(&env, &req_path).unwrap();
    
    assert!(result.all_passed());
    assert_eq!(result.total(), 1);
}

#[test]
fn test_check_status_display() {
    assert_eq!(CheckStatus::Pass.to_string(), "PASS");
    assert_eq!(CheckStatus::Missing.to_string(), "FAIL (missing)");
    assert_eq!(CheckStatus::Empty.to_string(), "FAIL (empty)");
}

#[test]
fn test_check_status_is_pass() {
    assert!(CheckStatus::Pass.is_pass());
    assert!(!CheckStatus::Missing.is_pass());
    assert!(!CheckStatus::Empty.is_pass());
}
