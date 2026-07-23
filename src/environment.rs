use std::collections::HashMap;
use std::cell::RefCell;
use std::rc::Rc;
use std::fmt;
use crate::ast::Stmt;
use crate::error::FerrisError;

pub type NativeFn = fn(Vec<Value>) -> Result<Value, FerrisError>;

#[derive(Clone)]
pub enum Value {
    Number(f64),
    StringValue(String),
    Bool(bool),
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
        closure: Rc<RefCell<Environment>>,
    },
    NativeFunction {
        name: String,
        arity: Option<usize>,
        function: NativeFn,
    },
    Nil,
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "Number({})", n),
            Value::StringValue(s) => write!(f, "StringValue({:?})", s),
            Value::Bool(b) => write!(f, "Bool({})", b),
            Value::Function { name, .. } => write!(f, "Function({})", name),
            Value::NativeFunction { name, .. } => write!(f, "NativeFunction({})", name),
            Value::Nil => write!(f, "Nil"),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Number(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::StringValue(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Function { name, .. } => write!(f, "<fn {}>", name),
            Value::NativeFunction { name, .. } => write!(f, "<native fn {}>", name),
            Value::Nil => write!(f, "nil"),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::StringValue(a), Value::StringValue(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Nil, Value::Nil) => true,
            (Value::Function { name: a, .. }, Value::Function { name: b, .. }) => a == b,
            (Value::NativeFunction { name: a, .. }, Value::NativeFunction { name: b, .. }) => a == b,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Environment {
    values: HashMap<String, Value>,
    parent: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new() -> Environment {
        Environment {
            values: HashMap::new(),
            parent: None,
        }
    }

    pub fn new_enclosed(parent: Rc<RefCell<Environment>>) -> Environment {
        Environment {
            values: HashMap::new(),
            parent: Some(parent),
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        match self.values.get(name) {
            Some(value) => Some(value.clone()),
            None => match &self.parent {
                Some(parent) => parent.borrow().get(name),
                None => None,
            },
        }
    }

    pub fn assign(&mut self, name: &str, value: Value) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            true
        } else {
            match &self.parent {
                Some(parent) => parent.borrow_mut().assign(name, value),
                None => false,
            }
        }
    }
}
