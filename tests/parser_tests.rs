//! Parser tests.

use envdiff::parser::{parse_env_file, parse_env_content, QuoteStyle};

#[test]
fn test_parse_basic() {
    let env = parse_env_file("tests/fixtures/basic.env").unwrap();
    
    assert_eq!(env.len(), 3);
    assert_eq!(env.get("FOO").unwrap().value, "bar");
    assert_eq!(env.get("BAZ").unwrap().value, "qux");
    assert_eq!(env.get("NUMBER").unwrap().value, "42");
}

#[test]
fn test_parse_quoted() {
    let env = parse_env_file("tests/fixtures/quoted.env").unwrap();
    
    assert_eq!(env.get("DOUBLE").unwrap().value, "double quoted value");
    assert_eq!(env.get("DOUBLE").unwrap().quote_style, QuoteStyle::Double);
    
    assert_eq!(env.get("SINGLE").unwrap().value, "single quoted value");
    assert_eq!(env.get("SINGLE").unwrap().quote_style, QuoteStyle::Single);
    
    assert_eq!(env.get("BACK").unwrap().value, "backtick quoted");
    assert_eq!(env.get("BACK").unwrap().quote_style, QuoteStyle::Backtick);
    
    assert_eq!(env.get("WITH_SPACES").unwrap().value, "value with spaces");
    assert_eq!(env.get("ESCAPED").unwrap().value, r#"value with "escaped" quotes"#);
}

#[test]
fn test_parse_multiline() {
    let env = parse_env_file("tests/fixtures/multiline.env").unwrap();
    
    assert_eq!(env.get("SINGLE_LINE").unwrap().value, "simple");
    assert_eq!(env.get("MULTI").unwrap().value, "line one\nline two\nline three");
    assert_eq!(env.get("AFTER").unwrap().value, "value");
}

#[test]
fn test_parse_comments() {
    let env = parse_env_file("tests/fixtures/comments.env").unwrap();
    
    // Comments should be ignored
    assert_eq!(env.len(), 3);
    assert_eq!(env.get("FOO").unwrap().value, "bar");
    assert_eq!(env.get("BAZ").unwrap().value, "qux");
    assert_eq!(env.get("INLINE").unwrap().value, "value");
}

#[test]
fn test_parse_export() {
    let env = parse_env_file("tests/fixtures/export.env").unwrap();
    
    let exported = env.get("EXPORTED").unwrap();
    assert_eq!(exported.value, "value");
    assert!(exported.has_export);
    
    let normal = env.get("NORMAL").unwrap();
    assert!(!normal.has_export);
}

#[test]
fn test_parse_complex() {
    let env = parse_env_file("tests/fixtures/complex.env").unwrap();
    
    assert_eq!(env.get("API_URL").unwrap().value, "https://api.example.com/v1?token=abc123");
    assert_eq!(env.get("CONNECTION_STRING").unwrap().value, "host=localhost;port=5432;database=mydb");
    assert_eq!(env.get("DERIVED").unwrap().value, "${BASE_URL}/api/v1");
    assert_eq!(env.get("EMPTY").unwrap().value, "");
    assert_eq!(env.get("NOVALUE").unwrap().value, "");
    assert_eq!(env.get("SPACED").unwrap().value, "value");
}

#[test]
fn test_parse_unicode() {
    let env = parse_env_file("tests/fixtures/unicode.env").unwrap();
    
    assert_eq!(env.get("GREETING").unwrap().value, "Hëllo Wörld");
    assert_eq!(env.get("EMOJI").unwrap().value, "🎉 Party time!");
    assert_eq!(env.get("JAPANESE").unwrap().value, "日本語");
    assert_eq!(env.get("CYRILLIC").unwrap().value, "Привет");
}

#[test]
fn test_parse_bom() {
    let content = "\u{FEFF}FOO=bar\n";
    let env = parse_env_content(content, "test".into()).unwrap();
    assert_eq!(env.get("FOO").unwrap().value, "bar");
}

#[test]
fn test_parse_crlf() {
    let content = "FOO=bar\r\nBAZ=qux\r\n";
    let env = parse_env_content(content, "test".into()).unwrap();
    assert_eq!(env.len(), 2);
}

#[test]
fn test_parse_missing_file() {
    let result = parse_env_file("/nonexistent/file.env");
    assert!(result.is_err());
}

#[test]
fn test_find_duplicates() {
    let env = parse_env_file("tests/fixtures/duplicates.env").unwrap();
    let dups = env.find_duplicates();
    
    // FOO appears 3 times, so 2 duplicates
    assert_eq!(dups.len(), 2);
}
