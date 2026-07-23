use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
}

impl SourceLocation {
    pub fn new(line: usize, column: usize) -> SourceLocation {
        SourceLocation { line, column }
    }
}

impl fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FerrisError {
    LexerError {
        message: String,
        location: SourceLocation,
    },
    ParseError {
        message: String,
        location: SourceLocation,
        hint: Option<String>,
    },
    RuntimeError {
        message: String,
        location: Option<SourceLocation>,
        hint: Option<String>,
    },
}

impl fmt::Display for FerrisError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FerrisError::LexerError { message, location } => {
                write!(f, "Lexer error at {}: {}", location, message)
            }
            FerrisError::ParseError { message, location, hint } => {
                write!(f, "Parse error at {}: {}", location, message)?;
                if let Some(h) = hint {
                    write!(f, "\n  Hint: {}", h)?;
                }
                Ok(())
            }
            FerrisError::RuntimeError { message, location, hint } => {
                match location {
                    Some(loc) => write!(f, "Runtime error at {}: {}", loc, message)?,
                    None => write!(f, "Runtime error: {}", message)?,
                }
                if let Some(h) = hint {
                    write!(f, "\n  Hint: {}", h)?;
                }
                Ok(())
            }
        }
    }
}

impl FerrisError {
    pub fn lexer_error(
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> FerrisError {
        FerrisError::LexerError {
            message: message.into(),
            location: SourceLocation::new(line, column),
        }
    }

    pub fn parse_error(
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> FerrisError {
        FerrisError::ParseError {
            message: message.into(),
            location: SourceLocation::new(line, column),
            hint: None,
        }
    }

    pub fn parse_error_with_hint(
        message: impl Into<String>,
        line: usize,
        column: usize,
        hint: impl Into<String>,
    ) -> FerrisError {
        FerrisError::ParseError {
            message: message.into(),
            location: SourceLocation::new(line, column),
            hint: Some(hint.into()),
        }
    }

    pub fn runtime_error(message: impl Into<String>) -> FerrisError {
        FerrisError::RuntimeError {
            message: message.into(),
            location: None,
            hint: None,
        }
    }

    pub fn runtime_error_at(
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> FerrisError {
        FerrisError::RuntimeError {
            message: message.into(),
            location: Some(SourceLocation::new(line, column)),
            hint: None,
        }
    }

    pub fn runtime_error_with_hint(
        message: impl Into<String>,
        hint: impl Into<String>,
    ) -> FerrisError {
        FerrisError::RuntimeError {
            message: message.into(),
            location: None,
            hint: Some(hint.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_error_display() {
        let error = FerrisError::lexer_error("Unexpected character '@'", 5, 12);
        let display = format!("{}", error);
        assert!(display.contains("line 5, column 12"));
        assert!(display.contains("Unexpected character '@'"));
    }

    #[test]
    fn test_parse_error_with_hint_display() {
        let error = FerrisError::parse_error_with_hint(
            "Expected ';' after expression",
            7,
            20,
            "All statements must end with a semicolon",
        );
        let display = format!("{}", error);
        assert!(display.contains("line 7, column 20"));
        assert!(display.contains("Expected ';'"));
        assert!(display.contains("Hint:"));
    }

    #[test]
    fn test_runtime_error_display() {
        let error = FerrisError::runtime_error("Division by zero");
        let display = format!("{}", error);
        assert!(display.contains("Runtime error"));
        assert!(display.contains("Division by zero"));
    }

    #[test]
    fn test_source_location_display() {
        let location = SourceLocation::new(3, 8);
        assert_eq!(format!("{}", location), "line 3, column 8");
    }

    #[test]
    fn test_error_categories_are_distinct() {
        let lexer_err = FerrisError::lexer_error("test", 1, 1);
        let parse_err = FerrisError::parse_error("test", 1, 1);
        let runtime_err = FerrisError::runtime_error("test");
        assert!(matches!(lexer_err, FerrisError::LexerError { .. }));
        assert!(matches!(parse_err, FerrisError::ParseError { .. }));
        assert!(matches!(runtime_err, FerrisError::RuntimeError { .. }));
    }
}
