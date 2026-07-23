mod error;
mod lexer;
mod ast;
mod parser;
mod environment;
mod interpreter;
mod builtins;
mod repl;
mod vm;

use std::env;
use std::fs;
use lexer::Lexer;
use parser::Parser;
use interpreter::Interpreter;
use repl::Repl;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => {
            let mut repl = Repl::new();
            repl.run();
        }
        2 => {
            run_file(&args[1]);
        }
        _ => {
            eprintln!("Usage: ferris-lang [script]");
            eprintln!("  ferris-lang          Start the interactive REPL");
            eprintln!("  ferris-lang <file>   Run a Ferris-Lang script file");
            std::process::exit(1);
        }
    }
}

fn run_file(path: &str) {
    let source = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", path, e);
            std::process::exit(1);
        }
    };

    let mut lexer = Lexer::new(&source);
    let tokens = match lexer.tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("{}", error);
            std::process::exit(1);
        }
    };

    let mut parser = Parser::new(tokens);
    let statements = match parser.parse() {
        Ok(stmts) => stmts,
        Err(errors) => {
            for error in &errors {
                eprintln!("{}", error);
            }
            std::process::exit(1);
        }
    };

    let mut interpreter = Interpreter::new();
    if let Err(error) = interpreter.run(&statements) {
        eprintln!("{}", error);
        std::process::exit(1);
    }
}
