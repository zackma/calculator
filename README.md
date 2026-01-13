# Command Line Calculator (Rust)

A simple command-line tool written in Rust that performs basic arithmetic operations (`+`, `-`, `/`, `*`).

## Purpose

This project demonstrates how to build a basic CLI application in Rust. It takes two numbers and an operator as arguments and outputs the result.

## Usage

```bash
cargo run -- 1 + 2
cargo run -- 10 / 2
cargo run -- 5 - 3
```

### Multiplication (The Special Case)

You can perform multiplication directly without needing to quote the asterisk:

```bash
cargo run -- 4 * 2
```

## Rust Basics Covered

This project illustrates several fundamental concepts of the Rust programming language:

1.  **Command Line Arguments**: Using `std::env::args()` to access input passed to the program.
2.  **Pattern Matching**: Using the `match` statement to handle different operators cleanly.
3.  **Type Safety & Parsing**: converting string arguments into floating-point numbers (`f32`) using `.parse()`.
4.  **Error Handling**: Basic usage of `.unwrap()` to handle potential missing values or parsing errors (note: for production apps, more robust error handling is recommended).

## Key Takeaway: Handling Shell Expansion

A unique challenge in CLI tools is how shells (like Bash or Zsh) handle the `*` character.

### The Problem
When you type `1 * 2` in your terminal, the shell sees the `*` as a **wildcard**. Before your Rust program even runs, the shell expands `*` into a list of all files in the current directory.

Instead of receiving:
`["1", "*", "2"]`

Your program receives:
`["1", "Cargo.lock", "Cargo.toml", "src", ..., "2"]`

### The Solution
This implementation includes logic to detect this behavior.
- It checks the "operator" argument.
- If it sees a valid operator (`+`, `-`, etc.), it proceeds normally.
- If it sees something else (like a filename), it **infers** that a wildcard expansion occurred.
- It then treats the operation as multiplication (`*`) and retrieves the second number from the very end of the argument list.

This allows the user to have a natural experience (`1 * 2`) without needing to escape the character (`1 '*' 2`).
