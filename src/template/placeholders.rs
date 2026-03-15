//! Placeholder generation for template values.

/// Generate a safe placeholder value based on variable name and original value.
pub fn generate_placeholder(name: &str, value: &str) -> String {
    let name_upper = name.to_uppercase();
    
    // Keep safe values as-is
    if is_safe_value(value) {
        return value.to_string();
    }
    
    // Database URLs - check name first before generic URL handling
    if name_upper.contains("DATABASE") || name_upper.contains("DB_URL") {
        return "postgres://user:password@localhost:5432/dbname".to_string();
    }
    
    // URLs
    if is_url(value) {
        return generate_url_placeholder(value);
    }
    
    // API keys and secrets
    if name_upper.contains("_KEY") || name_upper.contains("API_KEY") {
        if value.starts_with("sk_") {
            return "sk_xxxx".to_string();
        } else if value.starts_with("pk_") {
            return "pk_xxxx".to_string();
        }
        return "your_api_key_here".to_string();
    }
    
    if name_upper.contains("_SECRET") || name_upper.contains("SECRET_") {
        return "your_secret_here".to_string();
    }
    
    if name_upper.contains("_TOKEN") || name_upper.contains("TOKEN_") {
        return "your_token_here".to_string();
    }
    
    if name_upper.contains("PASSWORD") || name_upper.contains("PASSWD") {
        return "your_password_here".to_string();
    }
    
    // Emails
    if name_upper.contains("EMAIL") || value.contains('@') && value.contains('.') {
        return "user@example.com".to_string();
    }
    
    // Paths
    if value.starts_with('/') && !is_url(value) {
        return "/path/to/file".to_string();
    }
    
    // Redis URLs
    if name_upper.contains("REDIS") {
        return "redis://localhost:6379".to_string();
    }
    
    // Host/hostname
    if name_upper.contains("HOST") && !name_upper.contains("LOCALHOST") {
        return "localhost".to_string();
    }
    
    // Port
    if name_upper.contains("PORT") {
        // Keep numeric ports
        if value.chars().all(|c| c.is_ascii_digit()) {
            return value.to_string();
        }
        return "3000".to_string();
    }
    
    // Default placeholder
    "your_value_here".to_string()
}

/// Check if a value is safe to include as-is.
fn is_safe_value(value: &str) -> bool {
    // Booleans are safe
    let lower = value.to_lowercase();
    if lower == "true" || lower == "false" {
        return true;
    }
    
    // Pure numbers are usually safe
    if value.chars().all(|c| c.is_ascii_digit() || c == '.') && !value.is_empty() {
        return true;
    }
    
    // Empty is safe
    if value.is_empty() {
        return true;
    }
    
    // "development", "production", "staging" etc are safe
    let safe_values = ["development", "production", "staging", "test", "local"];
    if safe_values.contains(&lower.as_str()) {
        return true;
    }
    
    false
}

/// Check if value looks like a URL.
fn is_url(value: &str) -> bool {
    value.starts_with("http://") || 
    value.starts_with("https://") ||
    value.starts_with("redis://") ||
    value.starts_with("postgres://") ||
    value.starts_with("mysql://") ||
    value.starts_with("mongodb://")
}

/// Generate a placeholder URL preserving the structure.
fn generate_url_placeholder(url: &str) -> String {
    if url.starts_with("http://localhost") || url.starts_with("https://localhost") {
        return url.to_string(); // Keep localhost URLs
    }
    
    if let Some(proto_end) = url.find("://") {
        let proto = &url[..proto_end + 3];
        let rest = &url[proto_end + 3..];
        
        // Find path start
        if let Some(path_start) = rest.find('/') {
            let path = &rest[path_start..];
            return format!("{}example.com{}", proto, path);
        }
        
        return format!("{}example.com", proto);
    }
    
    "https://example.com".to_string()
}

/// Known acronyms that should stay uppercase.
const ACRONYMS: &[&str] = &["URL", "URI", "API", "SMTP", "SSL", "TLS", "AWS", "GCP", "TTL", "ID", "IP"];

/// Generate an auto-comment based on variable name.
pub fn generate_comment(name: &str) -> String {
    // Split on underscores and expand abbreviations
    let parts: Vec<String> = name
        .split('_')
        .map(expand_abbreviation)
        .collect();
    
    // Join with spaces
    let mut words: Vec<String> = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let is_acronym = ACRONYMS.contains(&part.to_uppercase().as_str());
        
        if is_acronym {
            words.push(part.to_uppercase());
        } else if i == 0 {
            // First word - capitalize first letter only
            let mut chars: Vec<char> = part.chars().collect();
            if !chars.is_empty() {
                chars[0] = chars[0].to_uppercase().next().unwrap_or(chars[0]);
                for c in &mut chars[1..] {
                    *c = c.to_lowercase().next().unwrap_or(*c);
                }
                words.push(chars.into_iter().collect());
            }
        } else {
            // Subsequent words - lowercase
            words.push(part.to_lowercase());
        }
    }
    
    words.join(" ")
}

/// Expand common abbreviations.
fn expand_abbreviation(abbr: &str) -> String {
    match abbr.to_uppercase().as_str() {
        "DB" => "Database".to_string(),
        "URL" => "URL".to_string(),
        "URI" => "URI".to_string(),
        "API" => "API".to_string(),
        "AUTH" => "Authentication".to_string(),
        "SMTP" => "SMTP".to_string(),
        "SSL" => "SSL".to_string(),
        "TLS" => "TLS".to_string(),
        "AWS" => "AWS".to_string(),
        "GCP" => "GCP".to_string(),
        "REDIS" => "Redis".to_string(),
        "MONGO" => "MongoDB".to_string(),
        "PG" => "PostgreSQL".to_string(),
        "PSQL" => "PostgreSQL".to_string(),
        "ENV" => "Environment".to_string(),
        "CFG" => "Configuration".to_string(),
        "CONFIG" => "Configuration".to_string(),
        "MAX" => "Maximum".to_string(),
        "MIN" => "Minimum".to_string(),
        "NUM" => "Number of".to_string(),
        "CONN" => "Connection".to_string(),
        "HOST" => "Host".to_string(),
        "PORT" => "Port".to_string(),
        "ADDR" => "Address".to_string(),
        "PWD" => "Password".to_string(),
        "PASSWD" => "Password".to_string(),
        "SECRET" => "Secret".to_string(),
        "KEY" => "Key".to_string(),
        "TOKEN" => "Token".to_string(),
        "ENABLE" => "Enable".to_string(),
        "DISABLE" => "Disable".to_string(),
        "TIMEOUT" => "Timeout".to_string(),
        "TTL" => "TTL".to_string(),
        "SVC" => "Service".to_string(),
        "MSG" => "Message".to_string(),
        "LOG" => "Log".to_string(),
        "DEBUG" => "Debug".to_string(),
        "PROD" => "Production".to_string(),
        "DEV" => "Development".to_string(),
        "STAGING" => "Staging".to_string(),
        "TEST" => "Test".to_string(),
        _ => abbr.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_safe_values() {
        assert!(is_safe_value("true"));
        assert!(is_safe_value("false"));
        assert!(is_safe_value("123"));
        assert!(is_safe_value("3.14"));
        assert!(is_safe_value("development"));
        assert!(is_safe_value(""));
        
        assert!(!is_safe_value("my-secret-key"));
        assert!(!is_safe_value("user@example.com"));
    }
    
    #[test]
    fn test_url_placeholder() {
        assert_eq!(
            generate_placeholder("API_URL", "https://api.stripe.com/v1"),
            "https://example.com/v1"
        );
        
        // Localhost URLs are kept
        assert_eq!(
            generate_placeholder("API_URL", "http://localhost:3000/api"),
            "http://localhost:3000/api"
        );
    }
    
    #[test]
    fn test_api_key_placeholder() {
        assert_eq!(
            generate_placeholder("API_KEY", "sk_test_abc123"),
            "sk_xxxx"
        );
        assert_eq!(
            generate_placeholder("STRIPE_KEY", "pk_test_xyz"),
            "pk_xxxx"
        );
        assert_eq!(
            generate_placeholder("OTHER_KEY", "random_key_value"),
            "your_api_key_here"
        );
    }
    
    #[test]
    fn test_database_url_placeholder() {
        assert_eq!(
            generate_placeholder("DATABASE_URL", "postgres://admin:secret@prod.db.com/myapp"),
            "postgres://user:password@localhost:5432/dbname"
        );
    }
    
    #[test]
    fn test_email_placeholder() {
        assert_eq!(
            generate_placeholder("ADMIN_EMAIL", "admin@company.com"),
            "user@example.com"
        );
    }
    
    #[test]
    fn test_path_placeholder() {
        assert_eq!(
            generate_placeholder("LOG_PATH", "/var/log/myapp/app.log"),
            "/path/to/file"
        );
    }
    
    #[test]
    fn test_generate_comment() {
        assert_eq!(generate_comment("DATABASE_URL"), "Database URL");
        assert_eq!(generate_comment("API_KEY"), "API key");
        assert_eq!(generate_comment("REDIS_HOST"), "Redis host");
        assert_eq!(generate_comment("ENABLE_FEATURE_X"), "Enable feature x");
    }
    
    #[test]
    fn test_booleans_kept() {
        assert_eq!(generate_placeholder("DEBUG", "true"), "true");
        assert_eq!(generate_placeholder("ENABLED", "false"), "false");
    }
    
    #[test]
    fn test_numbers_kept() {
        assert_eq!(generate_placeholder("PORT", "8080"), "8080");
        assert_eq!(generate_placeholder("MAX_CONNECTIONS", "100"), "100");
    }
}
