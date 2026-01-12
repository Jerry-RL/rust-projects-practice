# Software Design Document: Task Tracker CLI

[English](DESIGN.md) | [中文](DESIGN.zh-CN.md)

## Table of Contents

1. [Overview](#overview)
2. [System Architecture](#system-architecture)
3. [Module Design](#module-design)
4. [Data Model](#data-model)
5. [Design Patterns](#design-patterns)
6. [Data Flow](#data-flow)
7. [Error Handling Strategy](#error-handling-strategy)
8. [File Organization](#file-organization)
9. [API Design](#api-design)
10. [Future Improvements](#future-improvements)

---

## Overview

The Task Tracker CLI is a command-line application built in Rust that allows users to manage tasks through a simple interface. The application follows a modular architecture with clear separation of concerns, using only Rust's standard library.

### Key Design Principles

- **Modularity**: Clear separation between CLI, business logic, and data persistence
- **Error Handling**: Comprehensive error handling using Rust's `Result` type
- **No External Dependencies**: Uses only standard library for maximum portability
- **Simplicity**: Straightforward design that's easy to understand and maintain

---

## System Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    User Interface                        │
│                  (Command Line Args)                     │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                      CLI Layer                           │
│                  (cli.rs module)                         │
│  - Command parsing                                       │
│  - Input validation                                      │
│  - User feedback                                        │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                   Business Logic Layer                    │
│                   (task.rs module)                       │
│  - Task model                                           │
│  - Task operations                                      │
│  - JSON serialization/deserialization                   │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                    Data Layer                           │
│                 (storage.rs module)                      │
│  - File I/O operations                                  │
│  - JSON parsing                                         │
│  - Data persistence                                     │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                  File System                            │
│                  (tasks.json)                           │
└─────────────────────────────────────────────────────────┘
```

### Component Interaction

1. **Entry Point** (`main.rs`): Parses command-line arguments and routes to appropriate handlers
2. **CLI Module** (`cli.rs`): Handles user commands and validates input
3. **Task Module** (`task.rs`): Defines task data structure and business logic
4. **Storage Module** (`storage.rs`): Manages file I/O and JSON operations

---

## Module Design

### 1. Main Module (`main.rs`)

**Responsibility**: Application entry point and command routing

**Key Functions**:
- `main()`: Entry point that parses arguments and routes commands

**Design Decisions**:
- Uses pattern matching for command routing
- Exits with appropriate error codes
- Delegates all logic to specialized modules

### 2. CLI Module (`cli.rs`)

**Responsibility**: Command-line interface handling

**Key Functions**:
- `print_usage()`: Displays help information
- `handle_add()`: Adds a new task
- `handle_update()`: Updates an existing task
- `handle_delete()`: Deletes a task
- `handle_mark_in_progress()`: Marks task as in progress
- `handle_mark_done()`: Marks task as done
- `handle_list()`: Lists tasks with optional filtering

**Design Pattern**: Command Pattern (each command is a separate handler function)

**Error Handling**:
- Validates input before processing
- Returns `Result<(), String>` for error propagation
- Provides user-friendly error messages

### 3. Task Module (`task.rs`)

**Responsibility**: Task data model and business logic

**Key Components**:

#### TaskStatus Enum
```rust
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}
```

**Methods**:
- `from_str()`: Converts string to TaskStatus
- `to_str()`: Converts TaskStatus to string

#### Task Struct
```rust
pub struct Task {
    pub id: u32,
    pub description: String,
    pub status: TaskStatus,
    pub created_at: u64,
    pub updated_at: u64,
}
```

**Methods**:
- `new()`: Creates a new task with auto-generated timestamps
- `update_description()`: Updates task description and timestamp
- `mark_in_progress()`: Changes status to in-progress
- `mark_done()`: Changes status to done
- `to_json()`: Serializes task to JSON string
- `from_json()`: Deserializes task from JSON string

**Design Decisions**:
- Manual JSON parsing (no external dependencies)
- Timestamps stored as Unix timestamps (u64)
- Immutable by default, mutable operations require `&mut self`

### 4. Storage Module (`storage.rs`)

**Responsibility**: Data persistence and file operations

**Key Functions**:
- `load_tasks()`: Loads all tasks from JSON file
- `save_tasks()`: Saves all tasks to JSON file
- `parse_tasks_json()`: Parses JSON array string
- `tasks_to_json()`: Converts task vector to JSON string
- `split_json_array()`: Splits JSON array into individual objects

**Design Pattern**: Repository Pattern (abstracts data access)

**Design Decisions**:
- Single file storage (`tasks.json`)
- Atomic writes (entire file rewritten on each save)
- Handles file creation automatically
- Manual JSON parsing for zero dependencies

---

## Data Model

### Task Entity

```
Task
├── id: u32                    # Unique identifier
├── description: String         # Task description
├── status: TaskStatus         # Current status
├── created_at: u64            # Creation timestamp
└── updated_at: u64            # Last update timestamp
```

### TaskStatus Enum

```
TaskStatus
├── Todo                       # Initial state
├── InProgress                 # Work in progress
└── Done                       # Completed
```

### JSON Representation

```json
[
  {
    "id": 1,
    "description": "Buy groceries",
    "status": "todo",
    "createdAt": 1234567890,
    "updatedAt": 1234567890
  }
]
```

### Data Flow

1. **Create**: User input → Task::new() → Storage::save_tasks()
2. **Read**: Storage::load_tasks() → Task::from_json() → Display
3. **Update**: Storage::load_tasks() → Modify → Storage::save_tasks()
4. **Delete**: Storage::load_tasks() → Filter → Storage::save_tasks()

---

## Design Patterns

### 1. Command Pattern

Each CLI command is implemented as a separate handler function:

```rust
match command.as_str() {
    "add" => cli::handle_add(&args),
    "update" => cli::handle_update(&args),
    // ...
}
```

**Benefits**:
- Clear separation of concerns
- Easy to add new commands
- Testable in isolation

### 2. Repository Pattern

The `Storage` struct abstracts data access:

```rust
pub struct Storage;

impl Storage {
    pub fn load_tasks() -> Result<Vec<Task>, String>;
    pub fn save_tasks(tasks: &[Task]) -> Result<(), String>;
}
```

**Benefits**:
- Decouples business logic from storage implementation
- Easy to swap storage backends
- Centralized error handling

### 3. Builder Pattern (Implicit)

Task creation uses a builder-like pattern:

```rust
let task = Task::new(id, description);
// Status defaults to Todo, timestamps auto-generated
```

### 4. Strategy Pattern (Implicit)

Different status transitions use different methods:

```rust
task.mark_in_progress();  // Strategy 1
task.mark_done();         // Strategy 2
```

---

## Data Flow

### Add Task Flow

```
User Input: "task-cli add 'Buy groceries'"
    │
    ▼
main.rs: Parse arguments
    │
    ▼
cli.rs: handle_add()
    │
    ├─► Validate input
    │
    ├─► Storage::load_tasks()
    │   │
    │   └─► Read tasks.json
    │       │
    │       └─► Parse JSON → Vec<Task>
    │
    ├─► Calculate next_id
    │
    ├─► Task::new(id, description)
    │
    ├─► Add to vector
    │
    └─► Storage::save_tasks()
        │
        └─► Serialize to JSON → Write to tasks.json
```

### List Tasks Flow

```
User Input: "task-cli list done"
    │
    ▼
main.rs: Parse arguments
    │
    ▼
cli.rs: handle_list()
    │
    ├─► Storage::load_tasks()
    │   │
    │   └─► Read and parse tasks.json
    │
    ├─► Filter by status (if specified)
    │
    └─► Format and display results
```

---

## Error Handling Strategy

### Error Propagation

The application uses Rust's `Result<T, E>` type for error handling:

```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    // Operations that can fail return Result
    let content = fs::read_to_string(TASKS_FILE)
        .map_err(|e| format!("Failed to read: {}", e))?;
    // ? operator propagates errors automatically
    Ok(tasks)
}
```

### Error Types

1. **Input Validation Errors**: Invalid arguments, empty descriptions
2. **File I/O Errors**: File read/write failures
3. **Parsing Errors**: Invalid JSON format, missing fields
4. **Business Logic Errors**: Task not found, invalid ID

### Error Handling Levels

1. **CLI Layer**: Validates user input, provides helpful error messages
2. **Business Logic Layer**: Validates business rules
3. **Storage Layer**: Handles file system errors

### Error Messages

All errors are user-friendly and actionable:

```rust
Err("Usage: task-cli add <description>".to_string())
Err(format!("Task with ID {} not found", id))
Err(format!("Failed to read tasks file: {}", e))
```

---

## File Organization

### Project Structure

```
TaskTracker/
├── Cargo.toml              # Project configuration
├── src/
│   ├── main.rs             # Entry point (37 lines)
│   ├── cli.rs              # CLI handlers (187 lines)
│   ├── task.rs             # Task model (272 lines)
│   └── storage.rs          # File I/O (160 lines)
├── README.md               # English documentation
├── README.zh-CN.md         # Chinese documentation
├── learning.md             # English learning guide
├── learning.zh-CN.md       # Chinese learning guide
├── DESIGN.md               # This file (English)
├── DESIGN.zh-CN.md         # Design document (Chinese)
└── requirements.md         # Project requirements
```

### Module Dependencies

```
main.rs
  ├─► cli.rs
  │     ├─► storage.rs
  │     └─► task.rs
  │
  └─► (indirect dependencies)
```

**Dependency Graph**:
- `main.rs` → `cli.rs`
- `cli.rs` → `storage.rs`, `task.rs`
- `storage.rs` → `task.rs`
- `task.rs` → (no dependencies)

---

## API Design

### Public API

#### Task Module

```rust
// Task creation
pub fn Task::new(id: u32, description: String) -> Task

// Task modification
pub fn Task::update_description(&mut self, description: String)
pub fn Task::mark_in_progress(&mut self)
pub fn Task::mark_done(&mut self)

// Serialization
pub fn Task::to_json(&self) -> String
pub fn Task::from_json(json: &str) -> Result<Task, String>

// Status conversion
pub fn TaskStatus::from_str(s: &str) -> Option<TaskStatus>
pub fn TaskStatus::to_str(&self) -> &str
```

#### Storage Module

```rust
pub fn Storage::load_tasks() -> Result<Vec<Task>, String>
pub fn Storage::save_tasks(tasks: &[Task]) -> Result<(), String>
```

#### CLI Module

```rust
pub fn print_usage()
pub fn handle_add(args: &[String]) -> Result<(), String>
pub fn handle_update(args: &[String]) -> Result<(), String>
pub fn handle_delete(args: &[String]) -> Result<(), String>
pub fn handle_mark_in_progress(args: &[String]) -> Result<(), String>
pub fn handle_mark_done(args: &[String]) -> Result<(), String>
pub fn handle_list(args: &[String]) -> Result<(), String>
```

### API Design Principles

1. **Consistency**: All handlers follow the same signature pattern
2. **Error Handling**: All operations return `Result` for error handling
3. **Immutability**: Functions don't mutate unless necessary (`&mut self`)
4. **Clarity**: Function names clearly indicate their purpose

---

## Future Improvements

### Potential Enhancements

1. **Better JSON Parsing**
   - Use `serde` and `serde_json` for robust JSON handling
   - Better error messages for malformed JSON

2. **Enhanced CLI**
   - Use `clap` for better argument parsing
   - Support for flags and options
   - Colored output

3. **Advanced Features**
   - Task priorities
   - Task tags/categories
   - Due dates
   - Task search functionality
   - Task sorting options

4. **Error Handling**
   - Custom error types instead of `String`
   - Error context and stack traces
   - Better error recovery

5. **Testing**
   - Integration tests
   - Mock file system for unit tests
   - Property-based testing

6. **Performance**
   - Incremental file updates
   - File locking for concurrent access
   - Compression for large task lists

7. **Configuration**
   - Configurable file location
   - Custom date formats
   - Output formatting options

### Architecture Improvements

1. **Trait-based Design**
   ```rust
   trait Storage {
       fn load(&self) -> Result<Vec<Task>, Error>;
       fn save(&self, tasks: &[Task]) -> Result<(), Error>;
   }
   ```

2. **Event-driven Architecture**
   - Task creation events
   - Status change events
   - Audit logging

3. **Plugin System**
   - Extensible command system
   - Custom formatters
   - Integration hooks

---

## Conclusion

The Task Tracker CLI demonstrates a clean, modular architecture that separates concerns effectively. The use of Rust's type system and error handling ensures robustness, while the simple design makes it easy to understand and extend. The manual JSON parsing, while more complex than using a library, demonstrates understanding of string manipulation and parsing techniques.

The architecture is scalable and can be extended with additional features while maintaining code clarity and maintainability.

