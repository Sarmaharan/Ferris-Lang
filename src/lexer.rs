use crate::error::FerrisError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals
    Number(f64),
    StringLiteral(String),
    Identifier(String),

    // Keywords
    Let,
    Fn,
    If,
    Else,
    While,
    Return,
    True,
    False,

    // Arithmetic operators
    Plus,
    Minus,
    Asterisk,
    Slash,
    Percent,

    // Comparison operators
    Equals,
    EqualsEquals,
    Bang,
    BangEquals,
    LessThan,
    LessThanEquals,
    GreaterThan,
    GreaterThanEquals,

    // Punctuation
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Semicolon,

    // Special
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize, column: usize) -> Token {
        Token { kind, line, column }
    }
}

pub struct Lexer {
    source: Vec<char>,
    start: usize,
    current: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Lexer {
        Lexer {
            source: source.chars().collect(),
            start: 0,
            current: 0,
            line: 1,
            column: 1,
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn peek(&self) -> char {
        if self.is_at_end() { return '\0'; }
        self.source[self.current]
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() { return '\0'; }
        self.source[self.current + 1]
    }

    fn advance(&mut self) -> char {
        let ch = self.source[self.current];
        self.current += 1;
        self.column += 1;
        ch
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() { return false; }
        if self.source[self.current] != expected { return false; }
        self.current += 1;
        self.column += 1;
        true
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, FerrisError> {
        let mut tokens = Vec::new();
        while !self.is_at_end() {
            self.start = self.current;
            match self.scan_token() {
                Ok(Some(token)) => tokens.push(token),
                Ok(None) => {}
                Err(e) => return Err(e),
            }
        }
        tokens.push(Token::new(TokenKind::Eof, self.line, self.column));
        Ok(tokens)
    }

    fn scan_token(&mut self) -> Result<Option<Token>, FerrisError> {
        let ch = self.advance();
        let line = self.line;
        let column = self.column - 1;

        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Asterisk,
            '%' => TokenKind::Percent,
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '{' => TokenKind::LeftBrace,
            '}' => TokenKind::RightBrace,
            ',' => TokenKind::Comma,
            ';' => TokenKind::Semicolon,

            '=' => {
                if self.match_char('=') { TokenKind::EqualsEquals }
                else { TokenKind::Equals }
            }
            '!' => {
                if self.match_char('=') { TokenKind::BangEquals }
                else { TokenKind::Bang }
            }
            '<' => {
                if self.match_char('=') { TokenKind::LessThanEquals }
                else { TokenKind::LessThan }
            }
            '>' => {
                if self.match_char('=') { TokenKind::GreaterThanEquals }
                else { TokenKind::GreaterThan }
            }
            '/' => {
                if self.match_char('/') {
                    self.skip_comment();
                    return Ok(None);
                } else {
                    TokenKind::Slash
                }
            }

            ' ' | '\r' | '\t' => return Ok(None),
            '\n' => {
                self.line += 1;
                self.column = 1;
                return Ok(None);
            }

            '"' => self.scan_string(line, column)?,
            c if c.is_ascii_digit() => self.scan_number(c, line)?,
            c if c.is_alphabetic() || c == '_' => self.scan_identifier(c),

            c => {
                return Err(FerrisError::lexer_error(
                    format!("Unexpected character '{}'. This character is not valid in Ferris-Lang source code", c),
                    line,
                    column,
                ));
            }
        };

        Ok(Some(Token::new(kind, line, column)))
    }

    fn skip_comment(&mut self) {
        while !self.is_at_end() && self.peek() != '\n' {
            self.advance();
        }
    }

    fn scan_string(&mut self, start_line: usize, start_column: usize) -> Result<TokenKind, FerrisError> {
        let mut value = String::new();

        while !self.is_at_end() && self.peek() != '"' {
            if self.peek() == '\n' {
                return Err(FerrisError::lexer_error(
                    "Unterminated string literal. String literals cannot span multiple lines",
                    self.line,
                    self.column,
                ));
            }
            if self.peek() == '\\' {
                self.advance();
                let escaped = match self.advance() {
                    'n' => '\n',
                    't' => '\t',
                    '\\' => '\\',
                    '"' => '"',
                    c => {
                        return Err(FerrisError::lexer_error(
                            format!("Unknown escape sequence '\\{}'. Valid sequences are \\n, \\t, \\\\, and \\\"", c),
                            self.line,
                            self.column,
                        ));
                    }
                };
                value.push(escaped);
            } else {
                value.push(self.advance());
            }
        }

        if self.is_at_end() {
            return Err(FerrisError::lexer_error(
                format!("Unterminated string literal. The string opened at line {}, column {} was never closed", start_line, start_column),
                self.line,
                self.column,
            ));
        }

        self.advance();
        Ok(TokenKind::StringLiteral(value))
    }

    fn scan_number(&mut self, first_digit: char, line: usize) -> Result<TokenKind, FerrisError> {
        let mut text = String::from(first_digit);

        while !self.is_at_end() && self.peek().is_ascii_digit() {
            text.push(self.advance());
        }

        if !self.is_at_end() && self.peek() == '.' && self.peek_next().is_ascii_digit() {
            text.push(self.advance());
            while !self.is_at_end() && self.peek().is_ascii_digit() {
                text.push(self.advance());
            }
        }

        match text.parse::<f64>() {
            Ok(value) => Ok(TokenKind::Number(value)),
            Err(_) => Err(FerrisError::lexer_error(
                format!("Invalid number literal '{}'", text),
                line,
                self.column,
            )),
        }
    }

    fn scan_identifier(&mut self, first_char: char) -> TokenKind {
        let mut text = String::from(first_char);
        while !self.is_at_end() && (self.peek().is_alphanumeric() || self.peek() == '_') {
            text.push(self.advance());
        }
        self.keyword_or_identifier(text)
    }

    fn keyword_or_identifier(&self, text: String) -> TokenKind {
        match text.as_str() {
            "let"    => TokenKind::Let,
            "fn"     => TokenKind::Fn,
            "if"     => TokenKind::If,
            "else"   => TokenKind::Else,
            "while"  => TokenKind::While,
            "return" => TokenKind::Return,
            "true"   => TokenKind::True,
            "false"  => TokenKind::False,
            _        => TokenKind::Identifier(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokenize(source: &str) -> Vec<TokenKind> {
        let mut lexer = Lexer::new(source);
        lexer.tokenize()
            .expect("Lexer failed")
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    #[test]
    fn test_single_tokens() {
        let tokens = tokenize("+ - * / ( ) { } , ;");
        assert_eq!(tokens, vec![
            TokenKind::Plus, TokenKind::Minus, TokenKind::Asterisk,
            TokenKind::Slash, TokenKind::LeftParen, TokenKind::RightParen,
            TokenKind::LeftBrace, TokenKind::RightBrace, TokenKind::Comma,
            TokenKind::Semicolon, TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_two_character_operators() {
        let tokens = tokenize("== != <= >=");
        assert_eq!(tokens, vec![
            TokenKind::EqualsEquals, TokenKind::BangEquals,
            TokenKind::LessThanEquals, TokenKind::GreaterThanEquals,
            TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_number_literals() {
        let tokens = tokenize("42 3.14");
        assert_eq!(tokens, vec![
            TokenKind::Number(42.0), TokenKind::Number(3.14), TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_string_literals() {
        let tokens = tokenize("\"hello\"");
        assert_eq!(tokens, vec![
            TokenKind::StringLiteral(String::from("hello")), TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_keywords() {
        let tokens = tokenize("let fn if else while return true false");
        assert_eq!(tokens, vec![
            TokenKind::Let, TokenKind::Fn, TokenKind::If, TokenKind::Else,
            TokenKind::While, TokenKind::Return, TokenKind::True, TokenKind::False,
            TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_identifiers() {
        let tokens = tokenize("foo bar_baz result123");
        assert_eq!(tokens, vec![
            TokenKind::Identifier(String::from("foo")),
            TokenKind::Identifier(String::from("bar_baz")),
            TokenKind::Identifier(String::from("result123")),
            TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_comment_ignored() {
        let tokens = tokenize("let x = 1; // comment");
        assert_eq!(tokens, vec![
            TokenKind::Let, TokenKind::Identifier(String::from("x")),
            TokenKind::Equals, TokenKind::Number(1.0), TokenKind::Semicolon,
            TokenKind::Eof,
        ]);
    }

    #[test]
    fn test_unterminated_string_error() {
        let mut lexer = Lexer::new("\"unterminated");
        assert!(lexer.tokenize().is_err());
    }

    #[test]
    fn test_unexpected_character_error() {
        let mut lexer = Lexer::new("@");
        assert!(lexer.tokenize().is_err());
    }
}
