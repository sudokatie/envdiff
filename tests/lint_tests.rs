//! Lint tests.

use envdiff::lint::{lint_file, lint_env_file, LintRule, calculate_entropy};
use envdiff::parser::{EnvFile, EnvVar, QuoteStyle};
use envdiff::config::Config;

fn make_env(vars: &[(&str, &str)]) -> EnvFile {
    let mut env = EnvFile::new("test.env");
    for (i, (name, value)) in vars.iter().enumerate() {
        env.add_var(EnvVar::new(*name, *value).at_line(i + 1));
    }
    env
}

#[test]
fn test_lint_secrets_file() {
    let result = lint_file("tests/fixtures/secrets.env").unwrap();
    
    // Should detect various secrets
    assert!(result.has_issues());
    
    // Check for specific rules
    let rules: Vec<_> = result.issues.iter().map(|i| i.rule).collect();
    assert!(rules.contains(&LintRule::HardcodedSecret) || rules.contains(&LintRule::AwsCreds));
    assert!(rules.contains(&LintRule::PrivateKey));
}

#[test]
fn test_lint_duplicates() {
    let result = lint_file("tests/fixtures/duplicates.env").unwrap();
    
    assert!(result.has_errors());
    assert!(result.issues.iter().any(|i| i.rule == LintRule::DuplicateVar));
    
    // FOO appears 3 times, so 2 duplicate errors
    let dup_count = result.issues.iter()
        .filter(|i| i.rule == LintRule::DuplicateVar)
        .count();
    assert_eq!(dup_count, 2);
}

#[test]
fn test_lint_unquoted_spaces() {
    let mut env = EnvFile::new("test.env");
    let mut var = EnvVar::new("BAD", "value with spaces");
    var.line = 1;
    var.quote_style = QuoteStyle::None;
    env.add_var(var);
    
    let result = lint_env_file(&env, &Config::default());
    
    assert!(result.has_errors());
    assert!(result.issues.iter().any(|i| i.rule == LintRule::UnquotedSpaces));
}

#[test]
fn test_lint_quoted_spaces_ok() {
    let mut env = EnvFile::new("test.env");
    let mut var = EnvVar::new("GOOD", "value with spaces");
    var.line = 1;
    var.quote_style = QuoteStyle::Double;
    env.add_var(var);
    
    let result = lint_env_file(&env, &Config::default());
    
    // Should not have unquoted spaces error
    assert!(!result.issues.iter().any(|i| i.rule == LintRule::UnquotedSpaces));
}

#[test]
fn test_lint_inconsistent_bool() {
    let env = make_env(&[
        ("YES_FLAG", "yes"),
        ("NO_FLAG", "no"),
        ("ON_FLAG", "on"),
        ("ONE_FLAG", "1"),
        ("TRUE_FLAG", "true"),  // This one is fine
    ]);
    
    let result = lint_env_file(&env, &Config::default());
    
    let bool_issues: Vec<_> = result.issues.iter()
        .filter(|i| i.rule == LintRule::InconsistentBool)
        .collect();
    
    assert_eq!(bool_issues.len(), 4);
}

#[test]
fn test_lint_url_missing_protocol() {
    let env = make_env(&[
        ("BAD_URL", "api.example.com/v1"),
        ("GOOD_URL", "https://api.example.com/v1"),
        ("LOCALHOST", "localhost:3000"),
    ]);
    
    let result = lint_env_file(&env, &Config::default());
    
    let url_issues: Vec<_> = result.issues.iter()
        .filter(|i| i.rule == LintRule::UrlMissingProtocol)
        .collect();
    
    assert_eq!(url_issues.len(), 2);
}

#[test]
fn test_lint_empty_values() {
    let env = make_env(&[("EMPTY", ""), ("NONEMPTY", "value")]);
    
    // With check_empty enabled
    let mut config = Config::default();
    config.lint.check_empty = true;
    
    let result = lint_env_file(&env, &config);
    
    assert!(result.issues.iter().any(|i| i.rule == LintRule::EmptyValue));
}

#[test]
fn test_lint_allow_empty() {
    let env = make_env(&[("OPTIONAL", "")]);
    
    let mut config = Config::default();
    config.lint.check_empty = true;
    config.lint.allow_empty = vec!["OPTIONAL".to_string()];
    
    let result = lint_env_file(&env, &config);
    
    // Should not flag OPTIONAL
    assert!(!result.issues.iter().any(|i| 
        i.rule == LintRule::EmptyValue && i.var_name == Some("OPTIONAL".to_string())
    ));
}

#[test]
fn test_lint_aws_creds() {
    let env = make_env(&[("AWS_KEY", "AKIAIOSFODNN7EXAMPLE")]);
    
    let result = lint_env_file(&env, &Config::default());
    
    assert!(result.issues.iter().any(|i| i.rule == LintRule::AwsCreds));
}

#[test]
fn test_lint_private_key() {
    let env = make_env(&[("CERT", "-----BEGIN RSA PRIVATE KEY-----\ndata...")]);
    
    let result = lint_env_file(&env, &Config::default());
    
    assert!(result.issues.iter().any(|i| i.rule == LintRule::PrivateKey));
}

#[test]
fn test_entropy_calculation() {
    // Low entropy
    let low = calculate_entropy("aaaaaaaaaaaaaaaa");
    assert!(low < 1.0);
    
    // High entropy (random-looking)
    let high = calculate_entropy("aB3$xY9!kL2@mN4#");
    assert!(high > 3.5);
}

#[test]
fn test_lint_custom_secret_patterns() {
    let env = make_env(&[("MY_CUSTOM_CRED", "aB3xY9kL2mN4pQ5rS7tU8v")]);
    
    let mut config = Config::default();
    config.lint.secret_patterns = vec!["*_CRED".to_string()];
    
    let result = lint_env_file(&env, &config);
    
    assert!(result.issues.iter().any(|i| i.rule == LintRule::HardcodedSecret));
}

#[test]
fn test_lint_database_url_with_password() {
    let env = make_env(&[
        ("DATABASE_URL", "postgres://admin:secret123@db.example.com/mydb"),
    ]);
    
    let result = lint_env_file(&env, &Config::default());
    
    assert!(result.issues.iter().any(|i| i.rule == LintRule::HardcodedSecret));
}

#[test]
fn test_lint_result_counts() {
    let mut env = EnvFile::new("test.env");
    env.add_var(EnvVar::new("FOO", "first").at_line(1));
    env.add_var(EnvVar::new("FOO", "second").at_line(2)); // duplicate
    
    let result = lint_env_file(&env, &Config::default());
    
    assert_eq!(result.error_count(), 1);
    assert!(result.has_errors());
}
