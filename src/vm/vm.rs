use crate::environment::Value;
use crate::error::FerrisError;
use super::chunk::{Chunk, OpCode};
use std::collections::HashMap;

const STACK_MAX: usize = 256;

pub struct VM {
    chunk: Chunk,
    ip: usize,
    stack: Vec<Value>,
    pub globals: HashMap<String, Value>,
}

impl VM {
    pub fn new(chunk: Chunk) -> VM {
        VM {
            chunk,
            ip: 0,
            stack: Vec::with_capacity(STACK_MAX),
            globals: HashMap::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), FerrisError> {
        loop {
            let instruction = self.read_byte();
            match OpCode::try_from(instruction) {
                Ok(opcode) => match opcode {
                    OpCode::Constant => {
                        let index = self.read_byte() as usize;
                        let value = self.chunk.constants[index].clone();
                        self.push(value);
                    }
                    OpCode::Nil => self.push(Value::Nil),
                    OpCode::True => self.push(Value::Bool(true)),
                    OpCode::False => self.push(Value::Bool(false)),

                    OpCode::Add => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a + b)),
                            (Value::StringValue(a), Value::StringValue(b)) => {
                                self.push(Value::StringValue(format!("{}{}", a, b)))
                            }
                            _ => return Err(FerrisError::runtime_error(
                                format!("Cannot add {:?} and {:?}", left, right)
                            )),
                        }
                    }
                    OpCode::Subtract => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a - b)),
                            _ => return Err(FerrisError::runtime_error("Subtraction requires two numbers")),
                        }
                    }
                    OpCode::Multiply => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Number(a * b)),
                            _ => return Err(FerrisError::runtime_error("Multiplication requires two numbers")),
                        }
                    }
                    OpCode::Divide => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => {
                                if *b == 0.0 {
                                    return Err(FerrisError::runtime_error("Division by zero"));
                                }
                                self.push(Value::Number(a / b));
                            }
                            _ => return Err(FerrisError::runtime_error("Division requires two numbers")),
                        }
                    }
                    OpCode::Modulo => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => {
                                if *b == 0.0 {
                                    return Err(FerrisError::runtime_error("Modulo by zero"));
                                }
                                self.push(Value::Number(a % b));
                            }
                            _ => return Err(FerrisError::runtime_error("Modulo requires two numbers")),
                        }
                    }
                    OpCode::Negate => {
                        let value = self.pop();
                        match value {
                            Value::Number(n) => self.push(Value::Number(-n)),
                            _ => return Err(FerrisError::runtime_error("Negation requires a number")),
                        }
                    }
                    OpCode::Not => {
                        let value = self.pop();
                        let result = !self.is_truthy(&value);
                        self.push(Value::Bool(result));
                    }
                    OpCode::Equal => {
                        let right = self.pop();
                        let left = self.pop();
                        self.push(Value::Bool(left == right));
                    }
                    OpCode::NotEqual => {
                        let right = self.pop();
                        let left = self.pop();
                        self.push(Value::Bool(left != right));
                    }
                    OpCode::Less => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a < b)),
                            _ => return Err(FerrisError::runtime_error("Comparison requires two numbers")),
                        }
                    }
                    OpCode::LessEqual => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a <= b)),
                            _ => return Err(FerrisError::runtime_error("Comparison requires two numbers")),
                        }
                    }
                    OpCode::Greater => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a > b)),
                            _ => return Err(FerrisError::runtime_error("Comparison requires two numbers")),
                        }
                    }
                    OpCode::GreaterEqual => {
                        let right = self.pop();
                        let left = self.pop();
                        match (&left, &right) {
                            (Value::Number(a), Value::Number(b)) => self.push(Value::Bool(a >= b)),
                            _ => return Err(FerrisError::runtime_error("Comparison requires two numbers")),
                        }
                    }
                    OpCode::GetGlobal => {
                        let index = self.read_byte() as usize;
                        let name = match &self.chunk.constants[index] {
                            Value::StringValue(s) => s.clone(),
                            _ => return Err(FerrisError::runtime_error("Invalid global name")),
                        };
                        match self.globals.get(&name) {
                            Some(value) => { let val = value.clone(); self.push(val); }
                            None => return Err(FerrisError::runtime_error(
                                format!("Undefined variable '{}'", name)
                            )),
                        }
                    }
                    OpCode::SetGlobal => {
                        let index = self.read_byte() as usize;
                        let name = match &self.chunk.constants[index] {
                            Value::StringValue(s) => s.clone(),
                            _ => return Err(FerrisError::runtime_error("Invalid global name")),
                        };
                        let value = self.peek().clone();
                        self.globals.insert(name, value);
                    }
                    OpCode::GetLocal => {
                        let slot = self.read_byte() as usize;
                        let value = self.stack[slot].clone();
                        self.push(value);
                    }
                    OpCode::SetLocal => {
                        let slot = self.read_byte() as usize;
                        let value = self.peek().clone();
                        self.stack[slot] = value;
                    }
                    OpCode::Jump => {
                        let offset = self.read_u16() as usize;
                        self.ip += offset;
                    }
                    OpCode::JumpIfFalse => {
                        let offset = self.read_u16() as usize;
                        if !self.is_truthy(self.peek()) { self.ip += offset; }
                    }
                    OpCode::Loop => {
                        let offset = self.read_u16() as usize;
                        self.ip -= offset;
                    }
                    OpCode::Pop => { self.pop(); }
                    OpCode::Print => {
                        let value = self.pop();
                        println!("{}", value);
                    }
                    OpCode::Call => {
                        let _arg_count = self.read_byte();
                        return Err(FerrisError::runtime_error(
                            "Full function calls in the bytecode VM are coming in a future version. See Chapter 15."
                        ));
                    }
                    OpCode::Return => return Ok(()),
                },
                Err(_) => return Err(FerrisError::runtime_error(
                    format!("Unknown opcode: {}", instruction)
                )),
            }
        }
    }

    fn read_byte(&mut self) -> u8 {
        let byte = self.chunk.code[self.ip];
        self.ip += 1;
        byte
    }

    fn read_u16(&mut self) -> u16 {
        let high = self.chunk.code[self.ip] as u16;
        let low = self.chunk.code[self.ip + 1] as u16;
        self.ip += 2;
        (high << 8) | low
    }

    fn push(&mut self, value: Value) { self.stack.push(value); }

    fn pop(&mut self) -> Value { self.stack.pop().expect("Stack underflow") }

    fn peek(&self) -> &Value { self.stack.last().expect("Stack is empty") }

    fn is_truthy(&self, value: &Value) -> bool {
        match value {
            Value::Nil => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::StringValue(s) => !s.is_empty(),
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use crate::vm::compiler::Compiler;

    fn compile_and_run(source: &str) -> Result<VM, FerrisError> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        let stmts = parser.parse().expect("Parser failed");
        let mut compiler = Compiler::new();
        let chunk = compiler.compile(&stmts)?;
        let mut vm = VM::new(chunk);
        vm.run()?;
        Ok(vm)
    }

    #[test]
    fn test_arithmetic_addition() {
        let vm = compile_and_run("let x = 1 + 2;").expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::Number(3.0)));
    }

    #[test]
    fn test_arithmetic_precedence() {
        let vm = compile_and_run("let x = 1 + 2 * 3;").expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::Number(7.0)));
    }

    #[test]
    fn test_boolean_true() {
        let vm = compile_and_run("let x = true;").expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::Bool(true)));
    }

    #[test]
    fn test_boolean_false() {
        let vm = compile_and_run("let x = false;").expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::Bool(false)));
    }

    #[test]
    fn test_comparison() {
        let vm = compile_and_run("let x = 5 > 3;").expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::Bool(true)));
    }

    #[test]
    fn test_string_concatenation() {
        let vm = compile_and_run(r#"let x = "hello" + " world";"#).expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::StringValue(String::from("hello world"))));
    }

    #[test]
    fn test_negation() {
        let vm = compile_and_run("let x = -5;").expect("VM error");
        assert_eq!(vm.globals.get("x"), Some(&Value::Number(-5.0)));
    }

    #[test]
    fn test_division_by_zero_error() {
        let result = compile_and_run("let x = 1 / 0;");
        assert!(result.is_err());
    }

    #[test]
    fn test_disassemble_does_not_panic() {
        let mut lexer = Lexer::new("let x = 1 + 2;");
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        let stmts = parser.parse().expect("Parser failed");
        let mut compiler = Compiler::new();
        let chunk = compiler.compile(&stmts).expect("Compile failed");
        chunk.disassemble("test");
    }
}
