# Learning Guide: Task Tracker CLI in Rust

This document summarizes the key Rust concepts and patterns you'll learn by building this Task Tracker CLI project. It's designed for Rust beginners who want to understand how the code works and what concepts are being demonstrated.

[English](learning.md) | [中文](learning.zh-CN.md)

## Table of Contents

1. [Project Overview](#project-overview)
2. [Core Rust Concepts](#core-rust-concepts)
3. [Module System](#module-system)
4. [Error Handling](#error-handling)
5. [Ownership and Borrowing](#ownership-and-borrowing)
6. [Pattern Matching](#pattern-matching)
7. [File I/O](#file-io)
8. [String Manipulation](#string-manipulation)
9. [Collections](#collections)
10. [Testing](#testing)
11. [Best Practices](#best-practices)

---

## Project Overview

This project demonstrates building a complete CLI application using only Rust's standard library. You'll learn how to:
- Parse command-line arguments
- Read and write files
- Handle JSON data manually (without external libraries)
- Structure a multi-module Rust project
- Handle errors gracefully

---

## Core Rust Concepts

### 1. Variables and Mutability

```rust
let mut tasks = Storage::load_tasks()?;  // 'mut' allows modification
let id: u32 = args[2].parse()?;          // Type annotation
```

**Key Learning Points:**
- Variables are immutable by default in Rust
- Use `mut` keyword to make variables mutable
- Type annotations help with clarity and compiler checks

### 2. Functions and Return Types

```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    // Function returns Result type for error handling
}
```

**Key Learning Points:**
- Functions can return `Result<T, E>` for error handling
- `Result` has two variants: `Ok(value)` and `Err(error)`
- The `?` operator propagates errors automatically

### 3. Structs and Enums

```rust
pub struct Task {
    pub id: u32,
    pub description: String,
    pub status: TaskStatus,
    // ...
}

pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}
```

**Key Learning Points:**
- Structs group related data together
- Enums represent a fixed set of variants
- Both can have methods implemented with `impl` blocks

---

## Module System

### Module Organization

```
src/
├── main.rs      # Entry point, imports other modules
├── task.rs      # Task-related code
├── storage.rs   # File I/O code
└── cli.rs       # CLI command handling
```

**Key Learning Points:**
- Rust uses modules to organize code
- Each file can be a module
- Use `mod` keyword to declare modules
- Use `pub` to make items public across modules
- `use` keyword imports items from modules

### Example Module Declaration

```rust
// In main.rs
mod task;
mod storage;
mod cli;

// In other files
use crate::task::Task;  // Absolute path from crate root
```

---

## Error Handling

### Result Type

Rust uses `Result<T, E>` for functions that can fail:

```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    let content = fs::read_to_string(TASKS_FILE)
        .map_err(|e| format!("Failed to read: {}", e))?;
    // If read_to_string fails, ? returns early with error
    Ok(tasks)  // Success case
}
```

**Key Learning Points:**
- `Result<T, E>` has two variants: `Ok(T)` and `Err(E)`
- `?` operator propagates errors automatically
- `map_err()` converts error types
- Always handle both success and error cases

### Error Propagation

```rust
let id: u32 = args[2]
    .parse()
    .map_err(|_| "Invalid task ID".to_string())?;
```

**Key Learning Points:**
- `parse()` returns `Result<T, ParseIntError>`
- `map_err()` converts the error to our error type (`String`)
- `?` propagates the error if parsing fails

---

## Ownership and Borrowing

### Ownership Rules

```rust
pub fn update_description(&mut self, description: String) {
    self.description = description;  // Moves ownership
    self.updated_at = Self::current_timestamp();
}
```

**Key Learning Points:**
- `&self` - immutable borrow (read-only)
- `&mut self` - mutable borrow (can modify)
- `self` - takes ownership (moves value)
- Rust's borrow checker ensures memory safety

### Borrowing in Collections

```rust
let task = tasks
    .iter_mut()           // Get mutable iterator
    .find(|t| t.id == id) // Borrow each task to check
    .ok_or_else(|| format!("Task {} not found", id))?;
// task is a mutable reference to an element in tasks
```

**Key Learning Points:**
- `iter()` - immutable iterator
- `iter_mut()` - mutable iterator
- `find()` borrows elements temporarily
- References don't take ownership

---

## Pattern Matching

### Match Expressions

```rust
match command.as_str() {
    "add" => cli::handle_add(&args),
    "update" => cli::handle_update(&args),
    "delete" => cli::handle_delete(&args),
    _ => {
        eprintln!("Unknown command: {}", command);
        Err("Invalid command".to_string())
    }
}
```

**Key Learning Points:**
- `match` is exhaustive - must handle all cases
- `_` is a catch-all pattern
- Pattern matching is powerful and safe

### If Let Pattern

```rust
let key = key.strip_prefix('"')
    .and_then(|s| s.strip_suffix('"'))
    .ok_or_else(|| "Invalid key format".to_string())?;
```

**Key Learning Points:**
- `Option<T>` has `Some(T)` and `None` variants
- `and_then()` chains `Option` operations
- `ok_or_else()` converts `Option` to `Result`

---

## File I/O

### Reading Files

```rust
use std::fs;

let content = fs::read_to_string(TASKS_FILE)
    .map_err(|e| format!("Failed to read: {}", e))?;
```

**Key Learning Points:**
- `fs::read_to_string()` reads entire file as String
- Returns `Result<String, io::Error>`
- File is automatically closed when function returns

### Writing Files

```rust
fs::write(TASKS_FILE, json)
    .map_err(|e| format!("Failed to write: {}", e))?;
```

**Key Learning Points:**
- `fs::write()` writes entire file atomically
- Creates file if it doesn't exist
- Overwrites existing file

### File Existence Check

```rust
use std::path::Path;

if !Path::new(TASKS_FILE).exists() {
    return Ok(Vec::new());
}
```

**Key Learning Points:**
- `Path` type represents file system paths
- Platform-independent path handling
- `exists()` checks if path exists

---

## String Manipulation

### String vs &str

```rust
let description: String = args[2].clone();  // Owned String
let status_filter = args[2].as_str();       // String slice &str
```

**Key Learning Points:**
- `String` - owned, growable string
- `&str` - string slice, borrowed reference
- `as_str()` converts `String` to `&str`
- `clone()` creates owned copy

### String Methods

```rust
// Escaping JSON strings
fn escape_json_string(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            // ...
        })
        .collect()  // Collect iterator into String
}
```

**Key Learning Points:**
- `chars()` - iterator over characters
- `flat_map()` - flatten nested iterators
- `collect()` - convert iterator to collection
- String manipulation often uses iterators

---

## Collections

### Vectors

```rust
let mut tasks = Vec::new();        // Create empty vector
tasks.push(task);                  // Add element
tasks.retain(|t| t.id != id);     // Remove matching elements
let max_id = tasks.iter().map(|t| t.id).max();  // Find maximum
```

**Key Learning Points:**
- `Vec<T>` - growable array
- `push()` - add to end
- `retain()` - keep elements matching predicate
- Iterator methods: `iter()`, `map()`, `filter()`, `find()`

### Iterator Methods

```rust
tasks.iter()                    // Immutable iterator
    .filter(|t| matches!(t.status, TaskStatus::Done))  // Filter
    .collect()                   // Collect into Vec
```

**Key Learning Points:**
- Iterators are lazy (don't execute until consumed)
- Chain multiple operations
- `collect()` consumes iterator
- Very efficient and idiomatic Rust

---

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(1, "Test task".to_string());
        assert_eq!(task.id, 1);
        assert_eq!(task.description, "Test task");
    }
}
```

**Key Learning Points:**
- `#[cfg(test)]` - compile tests only in test mode
- `#[test]` - marks test function
- `assert_eq!()` - assertion macro
- Tests in same file as code (common pattern)

### Running Tests

```bash
cargo test              # Run all tests
cargo test -- --nocapture  # Show println! output
```

---

## Best Practices

### 1. Error Handling

✅ **Good:**
```rust
let id: u32 = args[2]
    .parse()
    .map_err(|_| "Invalid task ID".to_string())?;
```

❌ **Bad:**
```rust
let id: u32 = args[2].parse().unwrap();  // Panics on error!
```

**Why:** Always handle errors gracefully. `unwrap()` causes panic.

### 2. Function Signatures

✅ **Good:**
```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    // Clear return type
}
```

**Why:** Makes error handling explicit and composable.

### 3. Immutability by Default

✅ **Good:**
```rust
let tasks = Storage::load_tasks()?;  // Immutable
let mut tasks = Storage::load_tasks()?;  // Mutable only when needed
```

**Why:** Prevents accidental mutations, safer code.

### 4. Pattern Matching

✅ **Good:**
```rust
match status_filter {
    "done" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::Done)),
    "todo" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::Todo)),
    _ => return Err("Invalid status".to_string()),
}
```

**Why:** Exhaustive and clear, compiler ensures all cases handled.

### 5. Documentation

✅ **Good:**
```rust
// Load all tasks from JSON file
pub fn load_tasks() -> Result<Vec<Task>, String> {
```

**Why:** Comments explain "why", code explains "what".

---

## Common Patterns in This Project

### 1. Result Propagation

```rust
fn do_something() -> Result<(), String> {
    let data = read_file()?;      // ? propagates error
    let parsed = parse(data)?;    // ? propagates error
    save(parsed)?;                 // ? propagates error
    Ok(())                         // Success
}
```

### 2. Option Handling

```rust
let task = tasks.iter().find(|t| t.id == id)
    .ok_or_else(|| format!("Task {} not found", id))?;
```

### 3. Iterator Chains

```rust
let next_id = tasks.iter()
    .map(|t| t.id)
    .max()
    .unwrap_or(0) + 1;
```

### 4. String Formatting

```rust
format!("Task {} updated successfully", id)
eprintln!("Error: {}", e);  // Error output
println!("Task added successfully (ID: {})", task.id);
```

---

## What You've Learned

By completing this project, you've learned:

1. ✅ **Rust basics**: variables, functions, types, ownership
2. ✅ **Error handling**: `Result` type, `?` operator, error propagation
3. ✅ **Collections**: `Vec`, iterators, common methods
4. ✅ **File I/O**: reading/writing files, path handling
5. ✅ **String manipulation**: `String` vs `&str`, common methods
6. ✅ **Pattern matching**: `match`, `if let`, `Option` handling
7. ✅ **Module system**: organizing code, visibility, imports
8. ✅ **CLI programming**: argument parsing, user interaction
9. ✅ **Testing**: writing and running unit tests
10. ✅ **Best practices**: error handling, immutability, documentation

---

## Next Steps

Now that you've completed this project, consider:

1. **Add more features:**
   - Search tasks by description
   - Sort tasks by date or status
   - Export/import tasks
   - Task priorities

2. **Learn more Rust:**
   - Traits and generics
   - Lifetimes (advanced)
   - Async programming
   - External crates (serde, clap, etc.)

3. **Improve the project:**
   - Better JSON parsing (use serde_json)
   - Better CLI (use clap)
   - Better error types (custom Error enum)
   - Better date formatting

4. **Build more projects:**
   - Web server
   - Database client
   - Game
   - System tool

---

## Resources

- [The Rust Book](https://doc.rust-lang.org/book/) - Comprehensive Rust guide
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Learn by example
- [Rustlings](https://github.com/rust-lang/rustlings) - Interactive exercises
- [Rust API Documentation](https://doc.rust-lang.org/std/) - Standard library docs

---

Happy Rusting! 🦀

