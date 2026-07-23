use std::io::{self, Write, BufRead};
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::interpreter::Interpreter;
use crate::environment::Value;
use crate::error::FerrisError;

const PROMPT: &str = "ferris> ";
const CONTINUE_PROMPT: &str = "    ... ";
const VERSION: &str = "0.1.0";

pub struct Repl {
    pub interpreter: Interpreter,
    history: Vec<String>,
}

enum InputState {
    Complete,
    Incomplete,
    Empty,
}

impl Repl {
    pub fn new() -> Repl {
        Repl {
            interpreter: Interpreter::new(),
            history: Vec::new(),
        }
    }

    pub fn run(&mut self) {
        self.print_welcome();
        let stdin = io::stdin();
        let mut input_buffer = String::new();
        let mut is_continuation = false;

        loop {
            if is_continuation { print!("{}", CONTINUE_PROMPT); }
            else { print!("{}", PROMPT); }
            io::stdout().flush().ok();

            let mut line = String::new();
            match stdin.lock().read_line(&mut line) {
                Ok(0) => { println!("\nGoodbye!"); break; }
                Ok(_) => {
                    let trimmed = line.trim_end().to_string();

                    if trimmed == "exit" || trimmed == "quit" {
                        println!("Goodbye!");
                        break;
                    }
                    if trimmed == "help" { self.print_help(); continue; }
                    if trimmed == "clear" { self.clear_screen(); continue; }
                    if trimmed == "history" { self.print_history(); continue; }

                    input_buffer.push_str(&trimmed);
                    input_buffer.push('\n');

                    match self.is_complete(&input_buffer) {
                        InputState::Complete => {
                            let source = input_buffer.trim().to_string();
                            if !source.is_empty() {
                                self.history.push(source.clone());
                                self.execute_input(&source);
                            }
                            input_buffer.clear();
                            is_continuation = false;
                        }
                        InputState::Incomplete => { is_continuation = true; }
                        InputState::Empty => {
                            input_buffer.clear();
                            is_continuation = false;
                        }
                    }
                }
                Err(e) => { eprintln!("Error reading input: {}", e); break; }
            }
        }
    }

    fn is_complete(&self, input: &str) -> InputState {
        let trimmed = input.trim();
        if trimmed.is_empty() { return InputState::Empty; }

        let mut brace_depth: i32 = 0;
        let mut paren_depth: i32 = 0;
        let mut in_string = false;
        let mut escape_next = false;
        let mut chars = trimmed.chars().peekable();

        while let Some(ch) = chars.next() {
            if escape_next { escape_next = false; continue; }
            if ch == '\\' && in_string { escape_next = true; continue; }
            if ch == '"' { in_string = !in_string; continue; }
            if in_string { continue; }
            match ch {
                '{' => brace_depth += 1,
                '}' => brace_depth -= 1,
                '(' => paren_depth += 1,
                ')' => paren_depth -= 1,
                '/' => { if chars.peek() == Some(&'/') { break; } }
                _ => {}
            }
        }

        if brace_depth > 0 || paren_depth > 0 || in_string {
            InputState::Incomplete
        } else {
            InputState::Complete
        }
    }

    pub fn execute_input(&mut self, source: &str) {
        let mut lexer = Lexer::new(source);
        let tokens = match lexer.tokenize() {
            Ok(tokens) => tokens,
            Err(error) => { self.print_error(&error); return; }
        };

        let mut parser = Parser::new(tokens);
        let statements = match parser.parse() {
            Ok(stmts) => stmts,
            Err(errors) => {
                for error in &errors { self.print_error(error); }
                return;
            }
        };

        for stmt in &statements {
            match self.interpreter.execute_repl(stmt) {
                Ok(Some(value)) => {
                    if value != Value::Nil {
                        println!("{}", self.format_value(&value));
                    }
                }
                Ok(None) => {}
                Err(error) => { self.print_error(&error); return; }
            }
        }
    }

    pub fn format_value(&self, value: &Value) -> String {
        match value {
            Value::StringValue(s) => format!("\"{}\"", s),
            Value::Number(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) }
                else { format!("{}", n) }
            }
            Value::Bool(b) => format!("{}", b),
            Value::Nil => String::from("nil"),
            Value::Function { name, params, .. } => format!("<fn {}({})>", name, params.join(", ")),
            Value::NativeFunction { name, .. } => format!("<native fn {}>", name),
        }
    }

    fn print_error(&self, error: &FerrisError) {
        eprintln!("\x1b[31merror:\x1b[0m {}", error);
    }

    fn print_welcome(&self) {
        println!("Ferris-Lang {} 🦀", VERSION);
        println!("A scripting language built in Rust.");
        println!("Type 'help' for commands, 'exit' or 'quit' to leave.");
        println!("{}", "-".repeat(50));
    }

    fn print_help(&self) {
        println!();
        println!("Ferris-Lang REPL Commands:");
        println!("  help      Show this help message");
        println!("  history   Show command history");
        println!("  clear     Clear the screen");
        println!("  exit      Exit the REPL");
        println!();
        println!("Language Quick Reference:");
        println!("  Variables:  let x = 10;");
        println!("  Functions:  fn add(a, b) {{ return a + b; }}");
        println!("  If:         if x > 0 {{ println(\"positive\"); }}");
        println!("  While:      while x > 0 {{ x = x - 1; }}");
        println!("  Print:      println(\"hello\");");
        println!();
        println!("Standard Library:");
        println!("  Core:   print, println, len, type, to_string, to_number,");
        println!("          is_number, is_string, is_bool, input");
        println!("  String: str_upper, str_lower, str_trim, str_contains,");
        println!("          str_starts, str_ends, str_replace, str_split,");
        println!("          str_join, str_slice, str_repeat");
        println!("  Math:   math_floor, math_ceil, math_round, math_abs,");
        println!("          math_sqrt, math_pow, math_min, math_max, math_random");
        println!("  File:   file_read, file_write, file_append, file_exists");
        println!();
    }

    fn print_history(&self) {
        if self.history.is_empty() { println!("No history yet."); return; }
        println!();
        for (i, entry) in self.history.iter().enumerate() {
            println!("[{}] {}", i + 1, entry);
        }
        println!();
    }

    fn clear_screen(&self) {
        print!("\x1b[2J\x1b[1;1H");
        io::stdout().flush().ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_repl() -> Repl { Repl::new() }

    #[test]
    fn test_empty_input_is_empty() {
        let repl = make_repl();
        assert!(matches!(repl.is_complete(""), InputState::Empty));
        assert!(matches!(repl.is_complete("   "), InputState::Empty));
    }

    #[test]
    fn test_simple_statement_is_complete() {
        let repl = make_repl();
        assert!(matches!(repl.is_complete("let x = 10;"), InputState::Complete));
    }

    #[test]
    fn test_open_brace_is_incomplete() {
        let repl = make_repl();
        assert!(matches!(repl.is_complete("fn add(a, b) {"), InputState::Incomplete));
    }

    #[test]
    fn test_closed_braces_is_complete() {
        let repl = make_repl();
        assert!(matches!(
            repl.is_complete("fn add(a, b) { return a + b; }"),
            InputState::Complete
        ));
    }

    #[test]
    fn test_open_string_is_incomplete() {
        let repl = make_repl();
        assert!(matches!(repl.is_complete("let x = \"unclosed"), InputState::Incomplete));
    }

    #[test]
    fn test_brace_inside_string_not_counted() {
        let repl = make_repl();
        assert!(matches!(repl.is_complete(r#"let x = "{";"#), InputState::Complete));
    }

    #[test]
    fn test_format_number() {
        let repl = make_repl();
        assert_eq!(repl.format_value(&Value::Number(42.0)), "42");
    }

    #[test]
    fn test_format_string_has_quotes() {
        let repl = make_repl();
        assert_eq!(repl.format_value(&Value::StringValue(String::from("hello"))), "\"hello\"");
    }

    #[test]
    fn test_format_bool() {
        let repl = make_repl();
        assert_eq!(repl.format_value(&Value::Bool(true)), "true");
        assert_eq!(repl.format_value(&Value::Bool(false)), "false");
    }

    #[test]
    fn test_repl_state_persists() {
        let mut repl = make_repl();
        repl.execute_input("let x = 42;");
        let value = repl.interpreter.environment.borrow().get("x").expect("x should exist");
        assert_eq!(value, Value::Number(42.0));
        repl.execute_input("let y = x + 8;");
        let value = repl.interpreter.environment.borrow().get("y").expect("y should exist");
        assert_eq!(value, Value::Number(50.0));
    }

    #[test]
    fn test_repl_error_does_not_lose_state() {
        let mut repl = make_repl();
        repl.execute_input("let x = 10;");
        repl.execute_input("let y = undefined_variable;");
        let value = repl.interpreter.environment.borrow().get("x").expect("x should still exist");
        assert_eq!(value, Value::Number(10.0));
    }
}
