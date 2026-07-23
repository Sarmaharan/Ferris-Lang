use crate::lexer::TokenKind;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    StringLiteral(String),
    Bool(bool),
    Identifier(String),

    BinaryOp {
        left: Box<Expr>,
        operator: TokenKind,
        right: Box<Expr>,
    },

    UnaryOp {
        operator: TokenKind,
        operand: Box<Expr>,
    },

    Assignment {
        name: String,
        value: Box<Expr>,
    },

    Call {
        callee: Box<Expr>,
        arguments: Vec<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),

    Let {
        name: String,
        value: Expr,
    },

    If {
        condition: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>,
    },

    While {
        condition: Expr,
        body: Vec<Stmt>,
    },

    Return(Option<Expr>),

    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
}
