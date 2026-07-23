# Ferris-Lang 🦀

A scripting language built from scratch in Rust, written as the companion
project for **"Build Your Own Programming Language in Rust."**

Ferris-Lang has:
- A hand-written lexer and recursive-descent parser
- A tree-walking interpreter with closures and first-class functions
- A structured error system with line/column info and hints
- A standard library (string, math, file I/O — 34 functions total)
- An interactive REPL with multiline input support
- The foundations of a bytecode virtual machine
- Over 100 automated tests

## Requirements

- Rust and Cargo (install via https://rustup.rs)

## Running it

```bash
# Build
cargo build

# Start the REPL
cargo run

# Run a script file
cargo run -- examples/fibonacci.fl

# Run the test suite
cargo test

# Build an optimized release binary
cargo build --release
./target/release/ferris-lang
```

## REPL quick example

```
ferris> let x = 10;
ferris> let y = 20;
ferris> x + y
30
ferris> fn double(n) {
    ...     return n * 2;
    ... }
ferris> double(x)
20
ferris> exit
Goodbye!
```

## Project layout

```
src/
├── main.rs          # Entry point — REPL or script runner
├── error.rs         # Structured error type (FerrisError)
├── lexer.rs         # Tokenizer
├── ast.rs            # AST node definitions
├── parser.rs         # Recursive descent parser
├── environment.rs    # Value type + scoped variable storage
├── interpreter.rs     # Tree-walking evaluator
├── builtins.rs        # Standard library (core/string/math/file)
├── repl.rs             # Interactive REPL
└── vm/                 # Bytecode compiler + VM (Chapter 14 foundations)
    ├── chunk.rs
    ├── compiler.rs
    └── vm.rs
```

## License

MIT — for educational use as companion code to the book.
