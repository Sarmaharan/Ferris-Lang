use std::cell::RefCell;
use std::rc::Rc;
use crate::ast::{Expr, Stmt};
use crate::environment::{Environment, Value};
use crate::error::FerrisError;
use crate::lexer::TokenKind;
use crate::builtins::register_builtins;

pub struct Interpreter {
    pub environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Interpreter {
        let mut global = Environment::new();
        register_builtins(&mut global);
        Interpreter {
            environment: Rc::new(RefCell::new(global)),
        }
    }

    pub fn run(&mut self, statements: &[Stmt]) -> Result<(), FerrisError> {
        for stmt in statements {
            self.execute(stmt)?;
        }
        Ok(())
    }

    pub fn execute_repl(&mut self, stmt: &Stmt) -> Result<Option<Value>, FerrisError> {
        match stmt {
            Stmt::Expression(expr) => {
                let value = self.evaluate(expr)?;
                Ok(Some(value))
            }
            other => {
                self.execute(other)?;
                Ok(None)
            }
        }
    }

    fn execute(&mut self, stmt: &Stmt) -> Result<Option<Value>, FerrisError> {
        match stmt {
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(None)
            }

            Stmt::Let { name, value } => {
                let val = self.evaluate(value)?;
                self.environment.borrow_mut().define(name.clone(), val);
                Ok(None)
            }

            Stmt::If { condition, then_block, else_block } => {
                let condition_value = self.evaluate(condition)?;
                if self.is_truthy(&condition_value) {
                    let env = Rc::new(RefCell::new(
                        Environment::new_enclosed(Rc::clone(&self.environment))
                    ));
                    self.execute_block(then_block, env)
                } else if let Some(else_stmts) = else_block {
                    let env = Rc::new(RefCell::new(
                        Environment::new_enclosed(Rc::clone(&self.environment))
                    ));
                    self.execute_block(else_stmts, env)
                } else {
                    Ok(None)
                }
            }

            Stmt::While { condition, body } => {
                loop {
                    let condition_value = self.evaluate(condition)?;
                    if !self.is_truthy(&condition_value) { break; }
                    let env = Rc::new(RefCell::new(
                        Environment::new_enclosed(Rc::clone(&self.environment))
                    ));
                    match self.execute_block(body, env)? {
                        Some(value) => return Ok(Some(value)),
                        None => {}
                    }
                }
                Ok(None)
            }

            Stmt::Return(expr) => {
                let value = match expr {
                    Some(e) => self.evaluate(e)?,
                    None => Value::Nil,
                };
                Ok(Some(value))
            }

            Stmt::Function { name, params, body } => {
                // Share the live environment (not a cloned snapshot) so the
                // function can see itself for recursive calls, and so it
                // picks up sibling bindings defined later in the same scope.
                let function = Value::Function {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                    closure: Rc::clone(&self.environment),
                };
                self.environment.borrow_mut().define(name.clone(), function);
                Ok(None)
            }
        }
    }

    fn execute_block(
        &mut self,
        statements: &[Stmt],
        environment: Rc<RefCell<Environment>>,
    ) -> Result<Option<Value>, FerrisError> {
        let previous = std::mem::replace(&mut self.environment, environment);
        let result = (|| {
            for stmt in statements {
                if let Some(value) = self.execute(stmt)? {
                    return Ok(Some(value));
                }
            }
            Ok(None)
        })();
        self.environment = previous;
        result
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, FerrisError> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::StringLiteral(s) => Ok(Value::StringValue(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),

            Expr::Identifier(name) => {
                match self.environment.borrow().get(name) {
                    Some(value) => Ok(value),
                    None => Err(FerrisError::runtime_error_with_hint(
                        format!("Undefined variable '{}'", name),
                        format!("Declare '{}' with 'let {} = value;' before using it", name, name),
                    )),
                }
            }

            Expr::Assignment { name, value } => {
                let val = self.evaluate(value)?;
                if self.environment.borrow_mut().assign(name, val.clone()) {
                    Ok(val)
                } else {
                    Err(FerrisError::runtime_error(
                        format!("Cannot assign to undefined variable '{}'", name)
                    ))
                }
            }

            Expr::UnaryOp { operator, operand } => {
                self.evaluate_unary(operator, operand)
            }

            Expr::BinaryOp { left, operator, right } => {
                self.evaluate_binary(left, operator, right)
            }

            Expr::Call { callee, arguments } => {
                self.evaluate_call(callee, arguments)
            }
        }
    }

    fn evaluate_unary(&mut self, operator: &TokenKind, operand: &Expr) -> Result<Value, FerrisError> {
        let value = self.evaluate(operand)?;
        match operator {
            TokenKind::Bang => Ok(Value::Bool(!self.is_truthy(&value))),
            TokenKind::Minus => match value {
                Value::Number(n) => Ok(Value::Number(-n)),
                _ => Err(FerrisError::runtime_error(format!(
                    "Unary '-' requires a number but received a {}",
                    self.type_name(&value)
                ))),
            },
            _ => Err(FerrisError::runtime_error(format!("Unknown unary operator: {:?}", operator))),
        }
    }

    fn evaluate_binary(
        &mut self,
        left: &Expr,
        operator: &TokenKind,
        right: &Expr,
    ) -> Result<Value, FerrisError> {
        let left_val = self.evaluate(left)?;
        let right_val = self.evaluate(right)?;

        match operator {
            TokenKind::Plus => match (&left_val, &right_val) {
                (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                (Value::StringValue(a), Value::StringValue(b)) => Ok(Value::StringValue(format!("{}{}", a, b))),
                (Value::StringValue(a), Value::Number(b)) => Ok(Value::StringValue(format!("{}{}", a, b))),
                (Value::Number(a), Value::StringValue(b)) => Ok(Value::StringValue(format!("{}{}", a, b))),
                _ => Err(FerrisError::runtime_error(format!(
                    "Cannot apply '+' to {} and {}",
                    self.type_name(&left_val), self.type_name(&right_val)
                ))),
            },
            TokenKind::Minus => self.numeric_binary_op(&left_val, &right_val, "-", |a, b| a - b),
            TokenKind::Asterisk => self.numeric_binary_op(&left_val, &right_val, "*", |a, b| a * b),
            TokenKind::Slash => match (&left_val, &right_val) {
                (Value::Number(a), Value::Number(b)) => {
                    if *b == 0.0 {
                        Err(FerrisError::runtime_error_with_hint(
                            "Division by zero",
                            "Check that the divisor is not zero before dividing",
                        ))
                    } else {
                        Ok(Value::Number(a / b))
                    }
                }
                _ => Err(FerrisError::runtime_error(format!(
                    "Cannot apply '/' to {} and {}",
                    self.type_name(&left_val), self.type_name(&right_val)
                ))),
            },
            TokenKind::Percent => match (&left_val, &right_val) {
                (Value::Number(a), Value::Number(b)) => {
                    if *b == 0.0 {
                        Err(FerrisError::runtime_error("Modulo by zero"))
                    } else {
                        Ok(Value::Number(a % b))
                    }
                }
                _ => Err(FerrisError::runtime_error(format!(
                    "Cannot apply '%' to {} and {}",
                    self.type_name(&left_val), self.type_name(&right_val)
                ))),
            },
            TokenKind::EqualsEquals => Ok(Value::Bool(self.is_equal(&left_val, &right_val))),
            TokenKind::BangEquals => Ok(Value::Bool(!self.is_equal(&left_val, &right_val))),
            TokenKind::LessThan => self.numeric_comparison(&left_val, &right_val, "<", |a, b| a < b),
            TokenKind::LessThanEquals => self.numeric_comparison(&left_val, &right_val, "<=", |a, b| a <= b),
            TokenKind::GreaterThan => self.numeric_comparison(&left_val, &right_val, ">", |a, b| a > b),
            TokenKind::GreaterThanEquals => self.numeric_comparison(&left_val, &right_val, ">=", |a, b| a >= b),
            _ => Err(FerrisError::runtime_error(format!("Unknown binary operator: {:?}", operator))),
        }
    }

    fn numeric_binary_op(
        &self, left: &Value, right: &Value, op: &str, f: impl Fn(f64, f64) -> f64,
    ) -> Result<Value, FerrisError> {
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(f(*a, *b))),
            _ => Err(FerrisError::runtime_error(format!(
                "Cannot apply '{}' to {} and {}", op, self.type_name(left), self.type_name(right)
            ))),
        }
    }

    fn numeric_comparison(
        &self, left: &Value, right: &Value, op: &str, f: impl Fn(f64, f64) -> bool,
    ) -> Result<Value, FerrisError> {
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => Ok(Value::Bool(f(*a, *b))),
            _ => Err(FerrisError::runtime_error(format!(
                "Cannot apply '{}' to {} and {}", op, self.type_name(left), self.type_name(right)
            ))),
        }
    }

    fn evaluate_call(&mut self, callee: &Expr, arguments: &[Expr]) -> Result<Value, FerrisError> {
        let callee_value = self.evaluate(callee)?;

        match callee_value {
            Value::NativeFunction { name, arity, function } => {
                if let Some(expected) = arity {
                    if arguments.len() != expected {
                        return Err(FerrisError::runtime_error(format!(
                            "Built-in function '{}' expects {} argument(s) but received {}",
                            name, expected, arguments.len()
                        )));
                    }
                }
                let mut evaluated_args = Vec::new();
                for arg in arguments { evaluated_args.push(self.evaluate(arg)?); }
                function(evaluated_args)
            }

            Value::Function { name, params, body, closure } => {
                if arguments.len() != params.len() {
                    return Err(FerrisError::runtime_error(format!(
                        "Function '{}' expects {} argument(s) but received {}",
                        name, params.len(), arguments.len()
                    )));
                }
                let mut evaluated_args = Vec::new();
                for arg in arguments { evaluated_args.push(self.evaluate(arg)?); }

                let mut function_env = Environment::new_enclosed(
                    Rc::clone(&closure)
                );
                for (param, value) in params.iter().zip(evaluated_args.iter()) {
                    function_env.define(param.clone(), value.clone());
                }

                let function_env_rc = Rc::new(RefCell::new(function_env));
                let result = self.execute_block(&body, function_env_rc)?;
                match result {
                    Some(value) => Ok(value),
                    None => Ok(Value::Nil),
                }
            }

            other => Err(FerrisError::runtime_error(format!(
                "Cannot call a {} as a function. Only values defined with 'fn' can be called",
                self.type_name(&other)
            ))),
        }
    }

    fn is_truthy(&self, value: &Value) -> bool {
        match value {
            Value::Nil => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::StringValue(s) => !s.is_empty(),
            Value::Function { .. } => true,
            Value::NativeFunction { .. } => true,
        }
    }

    fn is_equal(&self, left: &Value, right: &Value) -> bool {
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::StringValue(a), Value::StringValue(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Nil, Value::Nil) => true,
            _ => false,
        }
    }

    pub fn type_name(&self, value: &Value) -> &str {
        match value {
            Value::Number(_) => "number",
            Value::StringValue(_) => "string",
            Value::Bool(_) => "boolean",
            Value::Function { .. } => "function",
            Value::NativeFunction { .. } => "function",
            Value::Nil => "nil",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn run(source: &str) -> Result<(), FerrisError> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        let stmts = parser.parse().expect("Parser failed");
        let mut interpreter = Interpreter::new();
        interpreter.run(&stmts)
    }

    fn eval(source: &str) -> Value {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        let stmts = parser.parse().expect("Parser failed");
        let mut interpreter = Interpreter::new();
        interpreter.run(&stmts).expect("Runtime error");
        let value = interpreter.environment.borrow().get("result").expect("No result variable");
        value
    }

    #[test]
    fn test_arithmetic() {
        assert_eq!(eval("let result = 1 + 2 * 3;"), Value::Number(7.0));
    }

    #[test]
    fn test_string_concatenation() {
        assert_eq!(
            eval(r#"let result = "hello" + " " + "world";"#),
            Value::StringValue(String::from("hello world"))
        );
    }

    #[test]
    fn test_variable_assignment() {
        assert_eq!(eval("let result = 10; result = 20;"), Value::Number(20.0));
    }

    #[test]
    fn test_if_true_branch() {
        assert_eq!(eval("let result = 0; if true { result = 1; }"), Value::Number(1.0));
    }

    #[test]
    fn test_if_false_branch() {
        assert_eq!(
            eval("let result = 0; if false { result = 1; } else { result = 2; }"),
            Value::Number(2.0)
        );
    }

    #[test]
    fn test_while_loop() {
        assert_eq!(
            eval("let result = 0; let i = 0; while i < 5 { result = result + 1; i = i + 1; }"),
            Value::Number(5.0)
        );
    }

    #[test]
    fn test_function_call() {
        assert_eq!(
            eval("fn double(x) { return x * 2; } let result = double(21);"),
            Value::Number(42.0)
        );
    }

    #[test]
    fn test_recursive_function() {
        assert_eq!(
            eval("fn factorial(n) { if n == 0 { return 1; } return n * factorial(n - 1); } let result = factorial(5);"),
            Value::Number(120.0)
        );
    }

    #[test]
    fn test_closure_captures_environment() {
        assert_eq!(
            eval(r#"
                fn make_adder(x) {
                    fn adder(n) { return n + x; }
                    return adder;
                }
                let add5 = make_adder(5);
                let result = add5(3);
            "#),
            Value::Number(8.0)
        );
    }

    #[test]
    fn test_first_class_function() {
        assert_eq!(
            eval(r#"
                fn apply(f, x) { return f(x); }
                fn double(n) { return n * 2; }
                let result = apply(double, 21);
            "#),
            Value::Number(42.0)
        );
    }

    #[test]
    fn test_division_by_zero_error() {
        assert!(run("let x = 1 / 0;").is_err());
    }

    #[test]
    fn test_undefined_variable_error() {
        assert!(run("let x = y;").is_err());
    }

    #[test]
    fn test_undefined_function_error() {
        assert!(run("foo();").is_err());
    }

    #[test]
    fn test_argument_count_error() {
        assert!(run("fn add(a, b) { return a + b; } add(1);").is_err());
    }
}
