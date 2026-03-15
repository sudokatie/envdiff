//! Generate .env.example templates.

mod placeholders;

pub use placeholders::{generate_placeholder, generate_comment};

use crate::parser::{EnvFile, EnvVar, QuoteStyle};
use std::collections::BTreeMap;

/// Options for template generation.
#[derive(Debug, Clone, Default)]
pub struct TemplateOptions {
    /// Add auto-generated comments based on variable names.
    pub add_comments: bool,
    /// Preserve original comments from source file.
    pub preserve_comments: bool,
    /// Sort variables alphabetically.
    pub sort: bool,
    /// Group variables by prefix.
    pub group_by_prefix: bool,
}

/// Generate a template from an env file.
pub fn generate_template(env_file: &EnvFile, options: &TemplateOptions) -> String {
    let mut output = if options.group_by_prefix {
        generate_grouped(env_file, options)
    } else if options.sort {
        generate_sorted(env_file, options)
    } else {
        generate_ordered(env_file, options)
    };
    
    // Ensure final newline
    if !output.is_empty() && !output.ends_with('\n') {
        output.push('\n');
    }
    
    output
}

fn generate_ordered(env_file: &EnvFile, options: &TemplateOptions) -> String {
    let mut output = String::new();
    
    for var in &env_file.vars {
        output.push_str(&format_var_with_env(var, env_file, options));
    }
    
    output
}

fn generate_sorted(env_file: &EnvFile, options: &TemplateOptions) -> String {
    let mut vars: Vec<&EnvVar> = env_file.vars.iter().collect();
    vars.sort_by(|a, b| a.name.cmp(&b.name));
    
    let mut output = String::new();
    for var in vars {
        output.push_str(&format_var_with_env(var, env_file, options));
    }
    
    output
}

fn generate_grouped(env_file: &EnvFile, options: &TemplateOptions) -> String {
    // Group by prefix (everything before first underscore, or whole name)
    let mut groups: BTreeMap<String, Vec<&EnvVar>> = BTreeMap::new();
    
    for var in &env_file.vars {
        let prefix = var.name.split('_').next().unwrap_or(&var.name).to_string();
        groups.entry(prefix).or_default().push(var);
    }
    
    let mut output = String::new();
    let mut first_group = true;
    
    for (prefix, vars) in groups {
        if !first_group {
            output.push('\n');
        }
        first_group = false;
        
        output.push_str(&format!("# {} Configuration\n", prefix));
        
        for var in vars {
            output.push_str(&format_var_with_env(var, env_file, options));
        }
    }
    
    output
}

fn format_var_with_env(var: &EnvVar, env_file: &EnvFile, options: &TemplateOptions) -> String {
    let mut output = String::new();
    
    // Preserve original comment if requested
    if options.preserve_comments {
        if let Some(comment) = env_file.comment_for_var(var) {
            output.push_str(&format!("# {}\n", comment.text));
        }
    }
    
    // Add auto-generated comment if requested (and not preserving original)
    if options.add_comments && !options.preserve_comments {
        let comment = generate_comment(&var.name);
        output.push_str(&format!("# {}\n", comment));
    }
    
    // Generate placeholder value
    let placeholder = generate_placeholder(&var.name, &var.value);
    
    // Format with appropriate quoting
    let formatted_value = match var.quote_style {
        QuoteStyle::Double => format!("\"{}\"", placeholder),
        QuoteStyle::Single => format!("'{}'", placeholder),
        QuoteStyle::Backtick => format!("`{}`", placeholder),
        QuoteStyle::None => placeholder,
    };
    
    // Add export prefix if original had it
    if var.has_export {
        output.push_str("export ");
    }
    
    output.push_str(&format!("{}={}\n", var.name, formatted_value));
    
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::EnvVar;
    
    fn make_env(vars: &[(&str, &str)]) -> EnvFile {
        let mut env = EnvFile::new("test.env");
        for (name, value) in vars {
            env.add_var(EnvVar::new(*name, *value));
        }
        env
    }
    
    #[test]
    fn test_generate_basic() {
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
        
        let template = generate_template(&env, &TemplateOptions::default());
        assert!(template.contains("FOO=\""));
    }
    
    #[test]
    fn test_preserve_comments() {
        let mut env = EnvFile::new("test.env");
        // Add a comment on line 1
        env.add_comment(1, "This is the database URL".to_string());
        // Add a variable on line 2
        env.add_var(EnvVar::new("DATABASE_URL", "postgres://...").at_line(2));
        
        let opts = TemplateOptions {
            preserve_comments: true,
            ..Default::default()
        };
        let template = generate_template(&env, &opts);
        
        assert!(template.contains("# This is the database URL"));
        assert!(template.contains("DATABASE_URL="));
    }
}
