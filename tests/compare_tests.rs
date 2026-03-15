//! Compare tests.

use envdiff::compare::{compare_files, compare_two, build_ignore_patterns};
use envdiff::parser::{EnvFile, EnvVar};
use tempfile::TempDir;
use std::fs;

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
    assert_eq!(result.issue_count(), 0);
}

#[test]
fn test_compare_missing_in_second() {
    let env1 = make_env("a.env", &[("FOO", "bar"), ("EXTRA", "val")]);
    let env2 = make_env("b.env", &[("FOO", "bar")]);
    
    let result = compare_two(&env1, &env2, None, false);
    
    assert!(result.has_differences());
    assert!(result.missing.get("b.env").unwrap().contains(&"EXTRA".to_string()));
}

#[test]
fn test_compare_missing_in_first() {
    let env1 = make_env("a.env", &[("FOO", "bar")]);
    let env2 = make_env("b.env", &[("FOO", "bar"), ("EXTRA", "val")]);
    
    let result = compare_two(&env1, &env2, None, false);
    
    assert!(result.has_differences());
    assert!(result.missing.get("a.env").unwrap().contains(&"EXTRA".to_string()));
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
    let env1 = make_env("a.env", &[("FOO", "bar"), ("DEBUG", "true")]);
    let env2 = make_env("b.env", &[("FOO", "bar"), ("DEBUG", "false")]);
    
    let ignore = build_ignore_patterns("DEBUG").unwrap();
    let result = compare_two(&env1, &env2, Some(&ignore), false);
    
    assert!(!result.has_differences());
    assert_eq!(result.same_count, 1); // Only FOO counted
}

#[test]
fn test_compare_with_glob_ignore() {
    let env1 = make_env("a.env", &[("API_KEY", "a"), ("API_SECRET", "b"), ("OTHER", "c")]);
    let env2 = make_env("b.env", &[("API_KEY", "x"), ("API_SECRET", "y"), ("OTHER", "c")]);
    
    let ignore = build_ignore_patterns("API_*").unwrap();
    let result = compare_two(&env1, &env2, Some(&ignore), false);
    
    assert!(!result.has_differences());
    assert_eq!(result.same_count, 1); // Only OTHER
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
fn test_compare_files_from_disk() {
    let tmp = TempDir::new().unwrap();
    
    let path1 = tmp.path().join("a.env");
    let path2 = tmp.path().join("b.env");
    
    fs::write(&path1, "FOO=bar\nBAZ=qux\n").unwrap();
    fs::write(&path2, "FOO=bar\nBAZ=different\n").unwrap();
    
    let result = compare_files(&[&path1, &path2], None, false).unwrap();
    
    assert!(result.has_differences());
    assert!(result.different.contains_key("BAZ"));
}

#[test]
fn test_compare_three_files() {
    let env1 = make_env("a.env", &[("FOO", "a"), ("COMMON", "same")]);
    let env2 = make_env("b.env", &[("FOO", "b"), ("COMMON", "same")]);
    let env3 = make_env("c.env", &[("FOO", "c"), ("COMMON", "same")]);
    
    let envs = vec![env1, env2, env3];
    let result = envdiff::compare::diff::compare_env_files(&envs, None, false);
    
    assert_eq!(result.same_count, 1);
    assert!(result.different.contains_key("FOO"));
    assert_eq!(result.different.get("FOO").unwrap().len(), 3);
}

#[test]
fn test_json_output() {
    let env1 = make_env("a.env", &[("FOO", "bar")]);
    let env2 = make_env("b.env", &[("FOO", "baz")]);
    
    let result = compare_two(&env1, &env2, None, false);
    
    let json = serde_json::to_string(&result).unwrap();
    assert!(json.contains("\"files\""));
    assert!(json.contains("\"different\""));
}
