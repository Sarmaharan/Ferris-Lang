use crate::ast::{Expr, Stmt};
use crate::environment::Value;
use crate::error::FerrisError;
use crate::lexer::TokenKind;
use super::chunk::{Chunk, OpCode};

pub struct Compiler {
    chunk: Chunk,
    locals: Vec<String>,
    scope_depth: usize,
}

impl Compiler {
    pub fn new() -> Compiler {
        Compiler { chunk: Chunk::new(), locals: Vec::new(), scope_depth: 0 }
    }

    pub fn compile(&mut self, statements: &[Stmt]) -> Result<Chunk, FerrisError> {
        for stmt in statements { self.compile_stmt(stmt)?; }
        self.chunk.write_opcode(OpCode::Return, 0);
        Ok(self.chunk.clone())
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), FerrisError> {
        match stmt {
            Stmt::Expression(expr) => {
                self.compile_expr(expr)?;
                self.chunk.write_opcode(OpCode::Pop, 0);
                Ok(())
            }
            Stmt::Let { name, value } => {
                self.compile_expr(value)?;
                if self.scope_depth == 0 {
                    let index = self.chunk.add_constant(Value::StringValue(name.clone()));
                    self.chunk.write_opcode(OpCode::SetGlobal, 0);
                    self.chunk.write(index as u8, 0);
                } else {
                    self.locals.push(name.clone());
                }
                Ok(())
            }
            Stmt::If { condition, then_block, else_block } => {
                self.compile_expr(condition)?;
                let then_jump = self.emit_jump(OpCode::JumpIfFalse);
                self.chunk.write_opcode(OpCode::Pop, 0);
                self.compile_block(then_block)?;
                let else_jump = self.emit_jump(OpCode::Jump);
                self.patch_jump(then_jump)?;
                self.chunk.write_opcode(OpCode::Pop, 0);
                if let Some(else_stmts) = else_block { self.compile_block(else_stmts)?; }
                self.patch_jump(else_jump)?;
                Ok(())
            }
            Stmt::While { condition, body } => {
                let loop_start = self.chunk.code.len();
                self.compile_expr(condition)?;
                let exit_jump = self.emit_jump(OpCode::JumpIfFalse);
                self.chunk.write_opcode(OpCode::Pop, 0);
                self.compile_block(body)?;
                let loop_offset = self.chunk.code.len() - loop_start + 3;
                self.chunk.write_opcode(OpCode::Loop, 0);
                self.chunk.write(((loop_offset >> 8) & 0xff) as u8, 0);
                self.chunk.write((loop_offset & 0xff) as u8, 0);
                self.patch_jump(exit_jump)?;
                self.chunk.write_opcode(OpCode::Pop, 0);
                Ok(())
            }
            Stmt::Return(expr) => {
                if let Some(e) = expr { self.compile_expr(e)?; }
                else { self.chunk.write_opcode(OpCode::Nil, 0); }
                self.chunk.write_opcode(OpCode::Return, 0);
                Ok(())
            }
            Stmt::Function { name, .. } => {
                let index = self.chunk.add_constant(Value::StringValue(name.clone()));
                self.chunk.write_opcode(OpCode::Nil, 0);
                self.chunk.write_opcode(OpCode::SetGlobal, 0);
                self.chunk.write(index as u8, 0);
                Ok(())
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), FerrisError> {
        match expr {
            Expr::Number(n) => { self.chunk.write_constant(Value::Number(*n), 0); Ok(()) }
            Expr::StringLiteral(s) => { self.chunk.write_constant(Value::StringValue(s.clone()), 0); Ok(()) }
            Expr::Bool(b) => {
                if *b { self.chunk.write_opcode(OpCode::True, 0); }
                else { self.chunk.write_opcode(OpCode::False, 0); }
                Ok(())
            }
            Expr::Identifier(name) => {
                if let Some(index) = self.resolve_local(name) {
                    self.chunk.write_opcode(OpCode::GetLocal, 0);
                    self.chunk.write(index as u8, 0);
                } else {
                    let index = self.chunk.add_constant(Value::StringValue(name.clone()));
                    self.chunk.write_opcode(OpCode::GetGlobal, 0);
                    self.chunk.write(index as u8, 0);
                }
                Ok(())
            }
            Expr::Assignment { name, value } => {
                self.compile_expr(value)?;
                if let Some(index) = self.resolve_local(name) {
                    self.chunk.write_opcode(OpCode::SetLocal, 0);
                    self.chunk.write(index as u8, 0);
                } else {
                    let index = self.chunk.add_constant(Value::StringValue(name.clone()));
                    self.chunk.write_opcode(OpCode::SetGlobal, 0);
                    self.chunk.write(index as u8, 0);
                }
                Ok(())
            }
            Expr::BinaryOp { left, operator, right } => {
                self.compile_expr(left)?;
                self.compile_expr(right)?;
                match operator {
                    TokenKind::Plus => self.chunk.write_opcode(OpCode::Add, 0),
                    TokenKind::Minus => self.chunk.write_opcode(OpCode::Subtract, 0),
                    TokenKind::Asterisk => self.chunk.write_opcode(OpCode::Multiply, 0),
                    TokenKind::Slash => self.chunk.write_opcode(OpCode::Divide, 0),
                    TokenKind::Percent => self.chunk.write_opcode(OpCode::Modulo, 0),
                    TokenKind::EqualsEquals => self.chunk.write_opcode(OpCode::Equal, 0),
                    TokenKind::BangEquals => self.chunk.write_opcode(OpCode::NotEqual, 0),
                    TokenKind::LessThan => self.chunk.write_opcode(OpCode::Less, 0),
                    TokenKind::LessThanEquals => self.chunk.write_opcode(OpCode::LessEqual, 0),
                    TokenKind::GreaterThan => self.chunk.write_opcode(OpCode::Greater, 0),
                    TokenKind::GreaterThanEquals => self.chunk.write_opcode(OpCode::GreaterEqual, 0),
                    _ => {}
                }
                Ok(())
            }
            Expr::UnaryOp { operator, operand } => {
                self.compile_expr(operand)?;
                match operator {
                    TokenKind::Minus => self.chunk.write_opcode(OpCode::Negate, 0),
                    TokenKind::Bang => self.chunk.write_opcode(OpCode::Not, 0),
                    _ => {}
                }
                Ok(())
            }
            Expr::Call { callee, arguments } => {
                self.compile_expr(callee)?;
                for arg in arguments.iter() { self.compile_expr(arg)?; }
                self.chunk.write_opcode(OpCode::Call, 0);
                self.chunk.write(arguments.len() as u8, 0);
                Ok(())
            }
        }
    }

    fn compile_block(&mut self, statements: &[Stmt]) -> Result<(), FerrisError> {
        self.scope_depth += 1;
        let locals_before = self.locals.len();
        for stmt in statements { self.compile_stmt(stmt)?; }
        let locals_to_pop = self.locals.len() - locals_before;
        for _ in 0..locals_to_pop {
            self.chunk.write_opcode(OpCode::Pop, 0);
            self.locals.pop();
        }
        self.scope_depth -= 1;
        Ok(())
    }

    fn resolve_local(&self, name: &str) -> Option<usize> {
        self.locals.iter().rposition(|local| local == name)
    }

    fn emit_jump(&mut self, opcode: OpCode) -> usize {
        self.chunk.write_opcode(opcode, 0);
        self.chunk.write(0xff, 0);
        self.chunk.write(0xff, 0);
        self.chunk.code.len() - 2
    }

    fn patch_jump(&mut self, offset: usize) -> Result<(), FerrisError> {
        let jump = self.chunk.code.len() - offset - 2;
        if jump > u16::MAX as usize {
            return Err(FerrisError::runtime_error("Jump target too far"));
        }
        self.chunk.code[offset] = ((jump >> 8) & 0xff) as u8;
        self.chunk.code[offset + 1] = (jump & 0xff) as u8;
        Ok(())
    }
}
