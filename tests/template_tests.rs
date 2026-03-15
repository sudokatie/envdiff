//! Template tests.

use envdiff::template::{generate_template, TemplateOptions, generate_placeholder, generate_comment};
use envdiff::parser::{EnvFile, EnvVar, QuoteStyle};

fn make_env(vars: &[(&str, &str)]) -> EnvFile {
    let mut env = EnvFile::new("test.env");
    for (name, value) in vars {
        env.add_var(EnvVar::new(*name, *value));
    }
    env
}

#[test]
fn test_generate_basic_template() {
    let env = make_env(&[("FOO", "bar"), ("BAZ", "qux")]);
    let template = generate_template(&env, &TemplateOptions::default());
    
    assert!(template.contains("FOO="));
    assert!(template.contains("BAZ="));
}

#[test]
fn test_generate_with_comments() {
    let env = make_env(&[("DATABASE_URL", "postgres://...")]);
    let opts = TemplateOptions {
        add_comments: true,
        ..Default::default()
    };
    let template = generate_template(&env, &opts);
    
    assert!(template.contains("# "));
    assert!(template.contains("DATABASE_URL="));
}

#[test]
fn test_generate_sorted() {
    let env = make_env(&[("ZEBRA", "z"), ("APPLE", "a"), ("MANGO", "m")]);
    let opts = TemplateOptions {
        sort: true,
        ..Default::default()
    };
    let template = generate_template(&env, &opts);
    
    let apple_pos = template.find("APPLE").unwrap();
    let mango_pos = template.find("MANGO").unwrap();
    let zebra_pos = template.find("ZEBRA").unwrap();
    
    assert!(apple_pos < mango_pos);
    assert!(mango_pos < zebra_pos);
}

#[test]
fn test_generate_grouped() {
    let env = make_env(&[
        ("DB_HOST", "localhost"),
        ("DB_PORT", "5432"),
        ("API_KEY", "xxx"),
        ("API_URL", "http://..."),
    ]);
    let opts = TemplateOptions {
        group_by_prefix: true,
        ..Default::default()
    };
    let template = generate_template(&env, &opts);
    
    assert!(template.contains("# DB Configuration"));
    assert!(template.contains("# API Configuration"));
}

#[test]
fn test_preserves_export() {
    let mut env = EnvFile::new("test.env");
    env.add_var(EnvVar::new("FOO", "bar").with_export(true));
    
    let template = generate_template(&env, &TemplateOptions::default());
    assert!(template.contains("export FOO="));
}

#[test]
fn test_preserves_quotes() {
    let mut env = EnvFile::new("test.env");
    env.add_var(EnvVar::new("FOO", "bar").with_quotes(QuoteStyle::Double));
    env.add_var(EnvVar::new("BAZ", "qux").with_quotes(QuoteStyle::Single));
    
    let template = generate_template(&env, &TemplateOptions::default());
    assert!(template.contains("FOO=\""));
    assert!(template.contains("BAZ='"));
}

#[test]
fn test_placeholder_api_key() {
    assert_eq!(generate_placeholder("API_KEY", "sk_test_abc123"), "sk_xxxx");
    assert_eq!(generate_placeholder("STRIPE_KEY", "pk_test_xyz"), "pk_xxxx");
    assert_eq!(generate_placeholder("OTHER_KEY", "random_value"), "your_api_key_here");
}

#[test]
fn test_placeholder_url() {
    let result = generate_placeholder("API_URL", "https://api.stripe.com/v1");
    assert_eq!(result, "https://example.com/v1");
    
    // Localhost URLs are kept
    let result = generate_placeholder("API_URL", "http://localhost:3000/api");
    assert_eq!(result, "http://localhost:3000/api");
}

#[test]
fn test_placeholder_database_url() {
    let result = generate_placeholder("DATABASE_URL", "postgres://admin:secret@prod.db.com/myapp");
    assert_eq!(result, "postgres://user:password@localhost:5432/dbname");
}

#[test]
fn test_placeholder_email() {
    let result = generate_placeholder("ADMIN_EMAIL", "admin@company.com");
    assert_eq!(result, "user@example.com");
}

#[test]
fn test_placeholder_path() {
    let result = generate_placeholder("LOG_PATH", "/var/log/myapp/app.log");
    assert_eq!(result, "/path/to/file");
}

#[test]
fn test_placeholder_booleans_kept() {
    assert_eq!(generate_placeholder("DEBUG", "true"), "true");
    assert_eq!(generate_placeholder("ENABLED", "false"), "false");
}

#[test]
fn test_placeholder_numbers_kept() {
    assert_eq!(generate_placeholder("PORT", "8080"), "8080");
    assert_eq!(generate_placeholder("MAX_CONNECTIONS", "100"), "100");
}

#[test]
fn test_generate_comment() {
    assert_eq!(generate_comment("DATABASE_URL"), "Database URL");
    assert_eq!(generate_comment("API_KEY"), "API key");
    assert_eq!(generate_comment("REDIS_HOST"), "Redis host");
}

#[test]
fn test_final_newline() {
    let env = make_env(&[("FOO", "bar")]);
    let template = generate_template(&env, &TemplateOptions::default());
    
    assert!(template.ends_with('\n'));
}
