//! Lexer for .env files.

use super::env_file::{EnvVar, QuoteStyle};

/// Lexer for tokenizing .env content.
pub struct Lexer<'a> {
    content: &'a str,
    pos: usize,
    line: usize,
}

impl<'a> Lexer<'a> {
    /// Create a new lexer.
    pub fn new(content: &'a str) -> Self {
        Self {
            content,
            pos: 0,
            line: 1,
        }
    }
    
    /// Get current line number.
    pub fn line(&self) -> usize {
        self.line
    }
    
    /// Get next variable, if any.
    pub fn next_var(&mut self) -> Option<Result<EnvVar, String>> {
        loop {
            self.skip_whitespace_except_newline();
            
            if self.pos >= self.content.len() {
                return None;
            }
            
            let ch = self.peek()?;
            
            // Skip empty lines
            if ch == '\n' {
                self.advance();
                self.line += 1;
                continue;
            }
            
            // Skip comments
            if ch == '#' || ch == ';' {
                self.skip_line();
                continue;
            }
            
            // Parse variable
            return Some(self.parse_var());
        }
    }
    
    fn parse_var(&mut self) -> Result<EnvVar, String> {
        let line_num = self.line;
        
        // Check for export prefix
        let has_export = self.try_consume("export ");
        
        // Parse variable name
        let name = self.parse_name()?;
        if name.is_empty() {
            return Err("Empty variable name".to_string());
        }
        
        self.skip_whitespace_except_newline();
        
        // Check for = sign
        let has_equals = self.try_consume("=");
        
        if !has_equals {
            // Variable with no value (like just VARNAME on a line)
            self.skip_line();
            return Ok(EnvVar {
                name,
                value: String::new(),
                line: line_num,
                quote_style: QuoteStyle::None,
                has_export,
            });
        }
        
        self.skip_whitespace_except_newline();
        
        // Parse value
        let (value, quote_style) = self.parse_value()?;
        
        // Skip to end of line
        self.skip_to_newline();
        if self.peek() == Some('\n') {
            self.advance();
            self.line += 1;
        }
        
        Ok(EnvVar {
            name,
            value,
            line: line_num,
            quote_style,
            has_export,
        })
    }
    
    fn parse_name(&mut self) -> Result<String, String> {
        let start = self.pos;
        
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }
        
        Ok(self.content[start..self.pos].to_string())
    }
    
    fn parse_value(&mut self) -> Result<(String, QuoteStyle), String> {
        let ch = self.peek();
        
        match ch {
            Some('"') => self.parse_quoted_value('"', QuoteStyle::Double),
            Some('\'') => self.parse_quoted_value('\'', QuoteStyle::Single),
            Some('`') => self.parse_quoted_value('`', QuoteStyle::Backtick),
            Some('\n') | None => Ok((String::new(), QuoteStyle::None)),
            _ => self.parse_unquoted_value(),
        }
    }
    
    fn parse_quoted_value(&mut self, quote: char, style: QuoteStyle) -> Result<(String, QuoteStyle), String> {
        self.advance(); // consume opening quote
        let mut value = String::new();
        let mut escaped = false;
        
        loop {
            match self.peek() {
                None => return Err(format!("Unterminated {} quote", quote)),
                Some(ch) => {
                    self.advance();
                    
                    if ch == '\n' {
                        self.line += 1;
                    }
                    
                    if escaped {
                        // Handle escape sequences
                        match ch {
                            'n' => value.push('\n'),
                            't' => value.push('\t'),
                            'r' => value.push('\r'),
                            '\\' => value.push('\\'),
                            '"' if quote == '"' => value.push('"'),
                            '\'' if quote == '\'' => value.push('\''),
                            '`' if quote == '`' => value.push('`'),
                            _ => {
                                value.push('\\');
                                value.push(ch);
                            }
                        }
                        escaped = false;
                    } else if ch == '\\' && quote == '"' {
                        // Only double quotes support escaping
                        escaped = true;
                    } else if ch == quote {
                        // End of quoted value
                        break;
                    } else {
                        value.push(ch);
                    }
                }
            }
        }
        
        Ok((value, style))
    }
    
    fn parse_unquoted_value(&mut self) -> Result<(String, QuoteStyle), String> {
        let start = self.pos;
        
        // Read until end of line or comment (if unquoted)
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            // Unquoted values stop at # (comment)
            if ch == '#' {
                break;
            }
            self.advance();
        }
        
        let value = self.content[start..self.pos].trim_end().to_string();
        Ok((value, QuoteStyle::None))
    }
    
    fn peek(&self) -> Option<char> {
        self.content[self.pos..].chars().next()
    }
    
    fn advance(&mut self) {
        if let Some(ch) = self.peek() {
            self.pos += ch.len_utf8();
        }
    }
    
    fn skip_whitespace_except_newline(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' {
                self.advance();
            } else {
                break;
            }
        }
    }
    
    fn skip_to_newline(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            self.advance();
        }
    }
    
    fn skip_line(&mut self) {
        self.skip_to_newline();
        if self.peek() == Some('\n') {
            self.advance();
            self.line += 1;
        }
    }
    
    fn try_consume(&mut self, s: &str) -> bool {
        if self.content[self.pos..].starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_simple_var() {
        let mut lexer = Lexer::new("FOO=bar\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.name, "FOO");
        assert_eq!(var.value, "bar");
        assert_eq!(var.quote_style, QuoteStyle::None);
    }
    
    #[test]
    fn test_quoted_vars() {
        let mut lexer = Lexer::new(r#"A="hello"
B='world'
C=`test`
"#);
        let a = lexer.next_var().unwrap().unwrap();
        assert_eq!(a.value, "hello");
        assert_eq!(a.quote_style, QuoteStyle::Double);
        
        let b = lexer.next_var().unwrap().unwrap();
        assert_eq!(b.value, "world");
        assert_eq!(b.quote_style, QuoteStyle::Single);
        
        let c = lexer.next_var().unwrap().unwrap();
        assert_eq!(c.value, "test");
        assert_eq!(c.quote_style, QuoteStyle::Backtick);
    }
    
    #[test]
    fn test_escaped_quotes() {
        let mut lexer = Lexer::new(r#"A="value with \"escaped\" quotes"
"#);
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.value, r#"value with "escaped" quotes"#);
    }
    
    #[test]
    fn test_multiline() {
        let mut lexer = Lexer::new("MULTI=\"line one\nline two\"\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.value, "line one\nline two");
    }
    
    #[test]
    fn test_value_with_equals() {
        let mut lexer = Lexer::new("URL=https://example.com?foo=bar\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.value, "https://example.com?foo=bar");
    }
    
    #[test]
    fn test_value_with_hash_in_quotes() {
        let mut lexer = Lexer::new("A=\"value # not a comment\"\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.value, "value # not a comment");
    }
    
    #[test]
    fn test_unquoted_stops_at_hash() {
        let mut lexer = Lexer::new("A=value # this is a comment\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.value, "value");
    }
    
    #[test]
    fn test_export_prefix() {
        let mut lexer = Lexer::new("export FOO=bar\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.name, "FOO");
        assert_eq!(var.value, "bar");
        assert!(var.has_export);
    }
    
    #[test]
    fn test_no_value() {
        let mut lexer = Lexer::new("NOVALUE\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.name, "NOVALUE");
        assert_eq!(var.value, "");
    }
    
    #[test]
    fn test_empty_value() {
        let mut lexer = Lexer::new("EMPTY=\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.name, "EMPTY");
        assert_eq!(var.value, "");
    }
    
    #[test]
    fn test_spaced_equals() {
        let mut lexer = Lexer::new("SPACED = value\n");
        let var = lexer.next_var().unwrap().unwrap();
        assert_eq!(var.name, "SPACED");
        assert_eq!(var.value, "value");
    }
}
