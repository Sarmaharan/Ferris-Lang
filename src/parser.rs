use crate::lexer::{Token, TokenKind};
use crate::ast::{Expr, Stmt};
use crate::error::FerrisError;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    errors: Vec<FerrisError>,
    function_depth: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser {
            tokens,
            current: 0,
            errors: Vec::new(),
            function_depth: 0,
        }
    }

    fn peek(&self) -> &Token { &self.tokens[self.current] }
    fn peek_kind(&self) -> &TokenKind { &self.peek().kind }
    fn is_at_end(&self) -> bool { matches!(self.peek_kind(), TokenKind::Eof) }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() { self.current += 1; }
        &self.tokens[self.current - 1]
    }

    fn check(&self, kind: &TokenKind) -> bool { self.peek_kind() == kind }

    fn match_token(&mut self, kinds: &[TokenKind]) -> bool {
        for kind in kinds {
            if self.check(kind) { self.advance(); return true; }
        }
        false
    }

    fn expect(&mut self, kind: &TokenKind, message: &str) -> Result<&Token, FerrisError> {
        if self.check(kind) { Ok(self.advance()) }
        else { Err(self.error(message)) }
    }

    fn previous(&self) -> &Token { &self.tokens[self.current - 1] }

    fn error(&self, message: &str) -> FerrisError {
        let token = self.peek();
        FerrisError::parse_error(message, token.line, token.column)
    }

    fn error_with_hint(&self, message: &str, hint: &str) -> FerrisError {
        let token = self.peek();
        FerrisError::parse_error_with_hint(message, token.line, token.column, hint)
    }

    fn synchronize(&mut self) {
        // Always consume the token that caused the error first. Otherwise,
        // if that token itself looks like the start of a new statement
        // (e.g. a stray 'return' outside a function), we'd return here
        // without advancing at all and the caller would retry the same
        // statement forever.
        self.advance();
        while !self.is_at_end() {
            if self.current > 0 && matches!(self.previous().kind, TokenKind::Semicolon) { return; }
            match self.peek_kind() {
                TokenKind::Fn | TokenKind::Let | TokenKind::If
                | TokenKind::While | TokenKind::Return => return,
                _ => {}
            }
            self.advance();
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, Vec<FerrisError>> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            match self.parse_declaration() {
                Ok(stmt) => statements.push(stmt),
                Err(e) => { self.errors.push(e); self.synchronize(); }
            }
        }
        if self.errors.is_empty() { Ok(statements) }
        else { Err(self.errors.clone()) }
    }

    fn parse_declaration(&mut self) -> Result<Stmt, FerrisError> {
        if self.check(&TokenKind::Fn) { self.parse_fn_declaration() }
        else if self.check(&TokenKind::Let) { self.parse_let_declaration() }
        else { self.parse_statement() }
    }

    fn parse_fn_declaration(&mut self) -> Result<Stmt, FerrisError> {
        self.advance();
        let name = match self.peek_kind().clone() {
            TokenKind::Identifier(name) => { self.advance(); name }
            _ => return Err(self.error("Expected function name after 'fn'")),
        };
        self.expect(&TokenKind::LeftParen, "Expected '(' after function name")?;
        let mut params = Vec::new();
        if !self.check(&TokenKind::RightParen) {
            loop {
                match self.peek_kind().clone() {
                    TokenKind::Identifier(param) => { self.advance(); params.push(param); }
                    _ => return Err(self.error("Expected parameter name")),
                }
                if !self.match_token(&[TokenKind::Comma]) { break; }
            }
        }
        self.expect(&TokenKind::RightParen, "Expected ')' after parameters")?;
        self.function_depth += 1;
        let body = self.parse_block()?;
        self.function_depth -= 1;
        Ok(Stmt::Function { name, params, body })
    }

    fn parse_let_declaration(&mut self) -> Result<Stmt, FerrisError> {
        self.advance();
        let name = match self.peek_kind().clone() {
            TokenKind::Identifier(name) => { self.advance(); name }
            _ => return Err(self.error("Expected variable name after 'let'")),
        };
        self.expect(&TokenKind::Equals, &format!("Expected '=' after variable name '{}'", name))?;
        let value = self.parse_expression()?;
        self.expect(&TokenKind::Semicolon, "Expected ';' after variable declaration")?;
        Ok(Stmt::Let { name, value })
    }

    fn parse_statement(&mut self) -> Result<Stmt, FerrisError> {
        if self.check(&TokenKind::If) { self.parse_if_statement() }
        else if self.check(&TokenKind::While) { self.parse_while_statement() }
        else if self.check(&TokenKind::Return) { self.parse_return_statement() }
        else { self.parse_expression_statement() }
    }

    fn parse_if_statement(&mut self) -> Result<Stmt, FerrisError> {
        self.advance();
        let condition = self.parse_expression()?;
        let then_block = self.parse_block()?;
        let else_block = if self.check(&TokenKind::Else) {
            self.advance();
            Some(self.parse_block()?)
        } else { None };
        Ok(Stmt::If { condition, then_block, else_block })
    }

    fn parse_while_statement(&mut self) -> Result<Stmt, FerrisError> {
        self.advance();
        let condition = self.parse_expression()?;
        let body = self.parse_block()?;
        Ok(Stmt::While { condition, body })
    }

    fn parse_return_statement(&mut self) -> Result<Stmt, FerrisError> {
        if self.function_depth == 0 {
            return Err(self.error_with_hint(
                "Cannot use 'return' outside of a function",
                "Move this return statement inside a function body",
            ));
        }
        self.advance();
        let value = if self.check(&TokenKind::Semicolon) { None }
        else { Some(self.parse_expression()?) };
        self.expect(&TokenKind::Semicolon, "Expected ';' after return statement")?;
        Ok(Stmt::Return(value))
    }

    fn parse_expression_statement(&mut self) -> Result<Stmt, FerrisError> {
        let expr = self.parse_expression()?;
        self.expect(&TokenKind::Semicolon, "Expected ';' after expression")?;
        Ok(Stmt::Expression(expr))
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, FerrisError> {
        self.expect(&TokenKind::LeftBrace, "Expected '{' before block")?;
        let mut statements = Vec::new();
        while !self.is_at_end() && !self.check(&TokenKind::RightBrace) {
            statements.push(self.parse_declaration()?);
        }
        self.expect(&TokenKind::RightBrace, "Expected '}' after block")?;
        Ok(statements)
    }

    fn parse_expression(&mut self) -> Result<Expr, FerrisError> { self.parse_assignment() }

    fn parse_assignment(&mut self) -> Result<Expr, FerrisError> {
        let expr = self.parse_equality()?;
        if self.match_token(&[TokenKind::Equals]) {
            let value = self.parse_assignment()?;
            if let Expr::Identifier(name) = expr {
                return Ok(Expr::Assignment { name, value: Box::new(value) });
            }
            return Err(self.error("Invalid assignment target"));
        }
        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expr, FerrisError> {
        let mut left = self.parse_comparison()?;
        while self.match_token(&[TokenKind::EqualsEquals, TokenKind::BangEquals]) {
            let operator = self.previous().kind.clone();
            let right = self.parse_comparison()?;
            left = Expr::BinaryOp { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, FerrisError> {
        let mut left = self.parse_addition()?;
        while self.match_token(&[
            TokenKind::LessThan, TokenKind::LessThanEquals,
            TokenKind::GreaterThan, TokenKind::GreaterThanEquals,
        ]) {
            let operator = self.previous().kind.clone();
            let right = self.parse_addition()?;
            left = Expr::BinaryOp { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_addition(&mut self) -> Result<Expr, FerrisError> {
        let mut left = self.parse_multiplication()?;
        while self.match_token(&[TokenKind::Plus, TokenKind::Minus]) {
            let operator = self.previous().kind.clone();
            let right = self.parse_multiplication()?;
            left = Expr::BinaryOp { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_multiplication(&mut self) -> Result<Expr, FerrisError> {
        let mut left = self.parse_unary()?;
        while self.match_token(&[TokenKind::Asterisk, TokenKind::Slash, TokenKind::Percent]) {
            let operator = self.previous().kind.clone();
            let right = self.parse_unary()?;
            left = Expr::BinaryOp { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, FerrisError> {
        if self.match_token(&[TokenKind::Bang, TokenKind::Minus]) {
            let operator = self.previous().kind.clone();
            let operand = self.parse_unary()?;
            return Ok(Expr::UnaryOp { operator, operand: Box::new(operand) });
        }
        self.parse_call()
    }

    fn parse_call(&mut self) -> Result<Expr, FerrisError> {
        let mut expr = self.parse_primary()?;
        while self.check(&TokenKind::LeftParen) {
            self.advance();
            let mut arguments = Vec::new();
            if !self.check(&TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression()?);
                    if !self.match_token(&[TokenKind::Comma]) { break; }
                }
            }
            self.expect(&TokenKind::RightParen, "Expected ')' after arguments")?;
            expr = Expr::Call { callee: Box::new(expr), arguments };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, FerrisError> {
        let token = self.peek().clone();
        match token.kind {
            TokenKind::Number(value) => { self.advance(); Ok(Expr::Number(value)) }
            TokenKind::StringLiteral(ref value) => {
                let value = value.clone(); self.advance();
                Ok(Expr::StringLiteral(value))
            }
            TokenKind::True => { self.advance(); Ok(Expr::Bool(true)) }
            TokenKind::False => { self.advance(); Ok(Expr::Bool(false)) }
            TokenKind::Identifier(ref name) => {
                let name = name.clone(); self.advance();
                Ok(Expr::Identifier(name))
            }
            TokenKind::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(&TokenKind::RightParen, "Expected ')' after expression")?;
                Ok(expr)
            }
            _ => Err(self.error(&format!("Unexpected token '{:?}'", token.kind))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(source: &str) -> Vec<Stmt> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        parser.parse().expect("Parser failed")
    }

    #[test]
    fn test_let_declaration() {
        let stmts = parse("let x = 42;");
        assert_eq!(stmts, vec![Stmt::Let { name: String::from("x"), value: Expr::Number(42.0) }]);
    }

    #[test]
    fn test_binary_expression_precedence() {
        let stmts = parse("1 + 2 * 3;");
        assert_eq!(stmts, vec![Stmt::Expression(Expr::BinaryOp {
            left: Box::new(Expr::Number(1.0)),
            operator: TokenKind::Plus,
            right: Box::new(Expr::BinaryOp {
                left: Box::new(Expr::Number(2.0)),
                operator: TokenKind::Asterisk,
                right: Box::new(Expr::Number(3.0)),
            }),
        })]);
    }

    #[test]
    fn test_if_statement() {
        let stmts = parse("if x { let y = 1; }");
        assert!(matches!(stmts[0], Stmt::If { .. }));
    }

    #[test]
    fn test_while_statement() {
        let stmts = parse("while x { let y = 1; }");
        assert!(matches!(stmts[0], Stmt::While { .. }));
    }

    #[test]
    fn test_function_declaration() {
        let stmts = parse("fn add(a, b) { return a + b; }");
        assert!(matches!(stmts[0], Stmt::Function { .. }));
    }

    #[test]
    fn test_function_call() {
        let stmts = parse("print(42);");
        assert!(matches!(stmts[0], Stmt::Expression(Expr::Call { .. })));
    }

    #[test]
    fn test_missing_semicolon_error() {
        let mut lexer = Lexer::new("let x = 42");
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        assert!(parser.parse().is_err());
    }

    #[test]
    fn test_return_outside_function_error() {
        let mut lexer = Lexer::new("return 42;");
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        let result = parser.parse();
        assert!(result.is_err());
        if let Err(errors) = result {
            assert!(errors[0].to_string().contains("outside of a function"));
        }
    }

    #[test]
    fn test_nested_function() {
        let stmts = parse("fn outer() { fn inner() { return 1; } }");
        assert!(matches!(stmts[0], Stmt::Function { .. }));
    }

    #[test]
    fn test_empty_function_call() {
        let stmts = parse("print();");
        assert!(matches!(stmts[0], Stmt::Expression(Expr::Call { .. })));
    }
}
