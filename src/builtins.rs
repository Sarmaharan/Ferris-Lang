use crate::environment::{Environment, Value, NativeFn};
use crate::error::FerrisError;
use std::io::{self, Write};

pub fn register_builtins(environment: &mut Environment) {
    register_core(environment);
    register_string(environment);
    register_math(environment);
    register_file(environment);
}

fn define_all(environment: &mut Environment, builtins: Vec<(&str, Option<usize>, NativeFn)>) {
    for (name, arity, function) in builtins {
        environment.define(name.to_string(), Value::NativeFunction {
            name: name.to_string(), arity, function,
        });
    }
}

fn register_core(environment: &mut Environment) {
    let builtins: Vec<(&str, Option<usize>, NativeFn)> = vec![
        ("print",      None,    builtin_print),
        ("println",    None,    builtin_println),
        ("len",        Some(1), builtin_len),
        ("type",       Some(1), builtin_type),
        ("to_string",  Some(1), builtin_to_string),
        ("to_number",  Some(1), builtin_to_number),
        ("is_number",  Some(1), builtin_is_number),
        ("is_string",  Some(1), builtin_is_string),
        ("is_bool",    Some(1), builtin_is_bool),
        ("input",      Some(1), builtin_input),
    ];
    define_all(environment, builtins);
}

fn register_string(environment: &mut Environment) {
    let builtins: Vec<(&str, Option<usize>, NativeFn)> = vec![
        ("str_upper",    Some(1), builtin_str_upper),
        ("str_lower",    Some(1), builtin_str_lower),
        ("str_trim",     Some(1), builtin_str_trim),
        ("str_contains", Some(2), builtin_str_contains),
        ("str_starts",   Some(2), builtin_str_starts),
        ("str_ends",     Some(2), builtin_str_ends),
        ("str_replace",  Some(3), builtin_str_replace),
        ("str_split",    Some(2), builtin_str_split),
        ("str_join",     Some(2), builtin_str_join),
        ("str_slice",    Some(3), builtin_str_slice),
        ("str_repeat",   Some(2), builtin_str_repeat),
    ];
    define_all(environment, builtins);
}

fn register_math(environment: &mut Environment) {
    let builtins: Vec<(&str, Option<usize>, NativeFn)> = vec![
        ("math_floor",  Some(1), builtin_math_floor),
        ("math_ceil",   Some(1), builtin_math_ceil),
        ("math_round",  Some(1), builtin_math_round),
        ("math_abs",    Some(1), builtin_math_abs),
        ("math_sqrt",   Some(1), builtin_math_sqrt),
        ("math_pow",    Some(2), builtin_math_pow),
        ("math_min",    Some(2), builtin_math_min),
        ("math_max",    Some(2), builtin_math_max),
        ("math_random", Some(0), builtin_math_random),
    ];
    define_all(environment, builtins);
}

fn register_file(environment: &mut Environment) {
    let builtins: Vec<(&str, Option<usize>, NativeFn)> = vec![
        ("file_read",   Some(1), builtin_file_read),
        ("file_write",  Some(2), builtin_file_write),
        ("file_append", Some(2), builtin_file_append),
        ("file_exists", Some(1), builtin_file_exists),
    ];
    define_all(environment, builtins);
}

fn value_type_name(value: &Value) -> &str {
    match value {
        Value::Number(_) => "number",
        Value::StringValue(_) => "string",
        Value::Bool(_) => "boolean",
        Value::Function { .. } => "function",
        Value::NativeFunction { .. } => "function",
        Value::Nil => "nil",
    }
}

fn type_error(fn_name: &str, expected: &str, got: &Value) -> Result<Value, FerrisError> {
    Err(FerrisError::runtime_error(format!(
        "{}() requires a {} argument but received a {}",
        fn_name, expected, value_type_name(got)
    )))
}

fn two_string_error(fn_name: &str) -> Result<Value, FerrisError> {
    Err(FerrisError::runtime_error(format!("{}() requires two string arguments", fn_name)))
}

// Core built-ins
fn builtin_print(args: Vec<Value>) -> Result<Value, FerrisError> {
    let output: Vec<String> = args.iter().map(|v| format!("{}", v)).collect();
    print!("{}", output.join(" "));
    io::stdout().flush().ok();
    Ok(Value::Nil)
}

fn builtin_println(args: Vec<Value>) -> Result<Value, FerrisError> {
    let output: Vec<String> = args.iter().map(|v| format!("{}", v)).collect();
    println!("{}", output.join(" "));
    Ok(Value::Nil)
}

fn builtin_len(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::StringValue(s) => Ok(Value::Number(s.len() as f64)),
        other => type_error("len", "string", other),
    }
}

fn builtin_type(args: Vec<Value>) -> Result<Value, FerrisError> {
    Ok(Value::StringValue(value_type_name(&args[0]).to_string()))
}

fn builtin_to_string(args: Vec<Value>) -> Result<Value, FerrisError> {
    Ok(Value::StringValue(format!("{}", args[0])))
}

fn builtin_to_number(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(*n)),
        Value::StringValue(s) => match s.trim().parse::<f64>() {
            Ok(n) => Ok(Value::Number(n)),
            Err(_) => Err(FerrisError::runtime_error_with_hint(
                format!("Cannot convert \"{}\" to a number", s),
                "Make sure the string contains only digits and at most one decimal point",
            )),
        },
        Value::Bool(b) => Ok(Value::Number(if *b { 1.0 } else { 0.0 })),
        other => Err(FerrisError::runtime_error(format!("Cannot convert {} to a number", value_type_name(other)))),
    }
}

fn builtin_is_number(args: Vec<Value>) -> Result<Value, FerrisError> {
    Ok(Value::Bool(matches!(args[0], Value::Number(_))))
}

fn builtin_is_string(args: Vec<Value>) -> Result<Value, FerrisError> {
    Ok(Value::Bool(matches!(args[0], Value::StringValue(_))))
}

fn builtin_is_bool(args: Vec<Value>) -> Result<Value, FerrisError> {
    Ok(Value::Bool(matches!(args[0], Value::Bool(_))))
}

fn builtin_input(args: Vec<Value>) -> Result<Value, FerrisError> {
    if let Value::StringValue(prompt) = &args[0] {
        print!("{}", prompt);
        io::stdout().flush().ok();
    }
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) => Ok(Value::StringValue(line.trim_end().to_string())),
        Err(e) => Err(FerrisError::runtime_error(format!("Failed to read input: {}", e))),
    }
}

// String built-ins
fn builtin_str_upper(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::StringValue(s) => Ok(Value::StringValue(s.to_uppercase())),
        other => type_error("str_upper", "string", other),
    }
}

fn builtin_str_lower(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::StringValue(s) => Ok(Value::StringValue(s.to_lowercase())),
        other => type_error("str_lower", "string", other),
    }
}

fn builtin_str_trim(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::StringValue(s) => Ok(Value::StringValue(s.trim().to_string())),
        other => type_error("str_trim", "string", other),
    }
}

fn builtin_str_contains(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(h), Value::StringValue(n)) => Ok(Value::Bool(h.contains(n.as_str()))),
        _ => two_string_error("str_contains"),
    }
}

fn builtin_str_starts(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(s), Value::StringValue(p)) => Ok(Value::Bool(s.starts_with(p.as_str()))),
        _ => two_string_error("str_starts"),
    }
}

fn builtin_str_ends(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(s), Value::StringValue(p)) => Ok(Value::Bool(s.ends_with(p.as_str()))),
        _ => two_string_error("str_ends"),
    }
}

fn builtin_str_replace(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1], &args[2]) {
        (Value::StringValue(s), Value::StringValue(from), Value::StringValue(to)) => {
            Ok(Value::StringValue(s.replace(from.as_str(), to.as_str())))
        }
        _ => Err(FerrisError::runtime_error("str_replace() requires three string arguments")),
    }
}

fn builtin_str_split(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(s), Value::StringValue(delimiter)) => {
            let parts: Vec<String> = s.split(delimiter.as_str()).map(|p| p.to_string()).collect();
            Ok(Value::StringValue(parts.join(",")))
        }
        _ => two_string_error("str_split"),
    }
}

fn builtin_str_join(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(separator), Value::StringValue(items)) => {
            let parts: Vec<&str> = items.split(',').collect();
            Ok(Value::StringValue(parts.join(separator.as_str())))
        }
        _ => two_string_error("str_join"),
    }
}

fn builtin_str_slice(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1], &args[2]) {
        (Value::StringValue(s), Value::Number(start), Value::Number(end)) => {
            let start = *start as usize;
            let end = (*end as usize).min(s.len());
            if start > s.len() {
                return Err(FerrisError::runtime_error(format!(
                    "str_slice() start index {} is out of bounds for string of length {}", start, s.len()
                )));
            }
            if start > end {
                return Err(FerrisError::runtime_error(format!(
                    "str_slice() start index {} is greater than end index {}", start, end
                )));
            }
            Ok(Value::StringValue(s[start..end].to_string()))
        }
        _ => Err(FerrisError::runtime_error("str_slice() requires a string and two numbers")),
    }
}

fn builtin_str_repeat(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(s), Value::Number(n)) => {
            if *n < 0.0 {
                return Err(FerrisError::runtime_error("str_repeat() count must be a positive number"));
            }
            Ok(Value::StringValue(s.repeat(*n as usize)))
        }
        _ => Err(FerrisError::runtime_error("str_repeat() requires a string and a number")),
    }
}

// Math built-ins
fn builtin_math_floor(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.floor())),
        other => type_error("math_floor", "number", other),
    }
}

fn builtin_math_ceil(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.ceil())),
        other => type_error("math_ceil", "number", other),
    }
}

fn builtin_math_round(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.round())),
        other => type_error("math_round", "number", other),
    }
}

fn builtin_math_abs(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::Number(n) => Ok(Value::Number(n.abs())),
        other => type_error("math_abs", "number", other),
    }
}

fn builtin_math_sqrt(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::Number(n) => {
            if *n < 0.0 {
                return Err(FerrisError::runtime_error_with_hint(
                    format!("math_sqrt() cannot compute the square root of a negative number: {}", n),
                    "Make sure the argument is zero or positive before calling math_sqrt()",
                ));
            }
            Ok(Value::Number(n.sqrt()))
        }
        other => type_error("math_sqrt", "number", other),
    }
}

fn builtin_math_pow(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::Number(base), Value::Number(exp)) => Ok(Value::Number(base.powf(*exp))),
        _ => Err(FerrisError::runtime_error("math_pow() requires two number arguments")),
    }
}

fn builtin_math_min(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a.min(*b))),
        _ => Err(FerrisError::runtime_error("math_min() requires two number arguments")),
    }
}

fn builtin_math_max(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a.max(*b))),
        _ => Err(FerrisError::runtime_error("math_max() requires two number arguments")),
    }
}

fn builtin_math_random(_args: Vec<Value>) -> Result<Value, FerrisError> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::SystemTime;
    let mut hasher = DefaultHasher::new();
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos()
        .hash(&mut hasher);
    let hash = hasher.finish();
    let random = (hash % 1_000_000) as f64 / 1_000_000.0;
    Ok(Value::Number(random))
}

// File built-ins
fn builtin_file_read(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::StringValue(path) => match std::fs::read_to_string(path) {
            Ok(contents) => Ok(Value::StringValue(contents)),
            Err(e) => Err(FerrisError::runtime_error_with_hint(
                format!("file_read() could not read file '{}': {}", path, e),
                format!("Check that the file '{}' exists and that you have permission to read it", path),
            )),
        },
        other => type_error("file_read", "string", other),
    }
}

fn builtin_file_write(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(path), Value::StringValue(contents)) => {
            match std::fs::write(path, contents) {
                Ok(_) => Ok(Value::Bool(true)),
                Err(e) => Err(FerrisError::runtime_error(format!(
                    "file_write() could not write to file '{}': {}", path, e
                ))),
            }
        }
        _ => Err(FerrisError::runtime_error("file_write() requires two string arguments: file_write(path, contents)")),
    }
}

fn builtin_file_append(args: Vec<Value>) -> Result<Value, FerrisError> {
    match (&args[0], &args[1]) {
        (Value::StringValue(path), Value::StringValue(contents)) => {
            use std::fs::OpenOptions;
            match OpenOptions::new().append(true).create(true).open(path) {
                Ok(mut file) => match file.write_all(contents.as_bytes()) {
                    Ok(_) => Ok(Value::Bool(true)),
                    Err(e) => Err(FerrisError::runtime_error(format!(
                        "file_append() could not write to file '{}': {}", path, e
                    ))),
                },
                Err(e) => Err(FerrisError::runtime_error(format!(
                    "file_append() could not open file '{}': {}", path, e
                ))),
            }
        }
        _ => Err(FerrisError::runtime_error("file_append() requires two string arguments")),
    }
}

fn builtin_file_exists(args: Vec<Value>) -> Result<Value, FerrisError> {
    match &args[0] {
        Value::StringValue(path) => Ok(Value::Bool(std::path::Path::new(path).exists())),
        other => type_error("file_exists", "string", other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use crate::interpreter::Interpreter;

    fn run_and_get(source: &str, var: &str) -> Value {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        let stmts = parser.parse().expect("Parser failed");
        let mut interpreter = Interpreter::new();
        interpreter.run(&stmts).expect("Runtime error");
        let value = interpreter.environment.borrow().get(var).expect("Variable not found");
        value
    }

    #[test]
    fn test_len_string() {
        assert_eq!(run_and_get(r#"let result = len("hello");"#, "result"), Value::Number(5.0));
    }

    #[test]
    fn test_type_number() {
        assert_eq!(run_and_get("let result = type(42);", "result"), Value::StringValue(String::from("number")));
    }

    #[test]
    fn test_to_string_number() {
        assert_eq!(run_and_get("let result = to_string(42);", "result"), Value::StringValue(String::from("42")));
    }

    #[test]
    fn test_to_number_string() {
        assert_eq!(run_and_get(r#"let result = to_number("3.14");"#, "result"), Value::Number(3.14));
    }

    #[test]
    fn test_str_upper() {
        assert_eq!(run_and_get(r#"let result = str_upper("hello");"#, "result"), Value::StringValue(String::from("HELLO")));
    }

    #[test]
    fn test_str_lower() {
        assert_eq!(run_and_get(r#"let result = str_lower("HELLO");"#, "result"), Value::StringValue(String::from("hello")));
    }

    #[test]
    fn test_str_trim() {
        assert_eq!(run_and_get(r#"let result = str_trim("  hello  ");"#, "result"), Value::StringValue(String::from("hello")));
    }

    #[test]
    fn test_str_contains_true() {
        assert_eq!(run_and_get(r#"let result = str_contains("hello world", "world");"#, "result"), Value::Bool(true));
    }

    #[test]
    fn test_str_replace() {
        assert_eq!(
            run_and_get(r#"let result = str_replace("hello world", "world", "rust");"#, "result"),
            Value::StringValue(String::from("hello rust"))
        );
    }

    #[test]
    fn test_str_slice() {
        assert_eq!(
            run_and_get(r#"let result = str_slice("hello world", 0, 5);"#, "result"),
            Value::StringValue(String::from("hello"))
        );
    }

    #[test]
    fn test_math_floor() {
        assert_eq!(run_and_get("let result = math_floor(3.7);", "result"), Value::Number(3.0));
    }

    #[test]
    fn test_math_ceil() {
        assert_eq!(run_and_get("let result = math_ceil(3.2);", "result"), Value::Number(4.0));
    }

    #[test]
    fn test_math_sqrt() {
        assert_eq!(run_and_get("let result = math_sqrt(16);", "result"), Value::Number(4.0));
    }

    #[test]
    fn test_math_pow() {
        assert_eq!(run_and_get("let result = math_pow(2, 10);", "result"), Value::Number(1024.0));
    }

    #[test]
    fn test_math_min() {
        assert_eq!(run_and_get("let result = math_min(3, 7);", "result"), Value::Number(3.0));
    }

    #[test]
    fn test_math_max() {
        assert_eq!(run_and_get("let result = math_max(3, 7);", "result"), Value::Number(7.0));
    }

    #[test]
    fn test_is_number_true() {
        assert_eq!(run_and_get("let result = is_number(42);", "result"), Value::Bool(true));
    }

    #[test]
    fn test_is_string_true() {
        assert_eq!(run_and_get(r#"let result = is_string("hello");"#, "result"), Value::Bool(true));
    }
}
