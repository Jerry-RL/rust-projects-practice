# Task Tracker CLI

A simple command-line interface (CLI) application built in Rust to track and manage your tasks. This project uses only Rust's standard library - no external dependencies.

[English](README.md) | [中文](README.zh-CN.md)

## Features

- ✅ Add, update, and delete tasks
- ✅ Mark tasks as in progress or done
- ✅ List all tasks or filter by status (todo, in-progress, done)
- ✅ Persistent storage using JSON file
- ✅ Automatic task ID generation
- ✅ Timestamp tracking (createdAt, updatedAt)

## Installation

Make sure you have Rust installed. If not, install it from [rustup.rs](https://rustup.rs/).

Build the project:

```bash
cargo build --release
```

The executable will be located at `target/release/task-cli` (or `target/release/task-cli.exe` on Windows).

## Usage

### Adding a Task

```bash
task-cli add "Buy groceries"
# Output: Task added successfully (ID: 1)
```

### Updating a Task

```bash
task-cli update 1 "Buy groceries and cook dinner"
# Output: Task 1 updated successfully
```

### Deleting a Task

```bash
task-cli delete 1
# Output: Task 1 deleted successfully
```

### Marking Tasks

```bash
task-cli mark-in-progress 1
# Output: Task 1 marked as in progress

task-cli mark-done 1
# Output: Task 1 marked as done
```

### Listing Tasks

```bash
# List all tasks
task-cli list

# List tasks by status
task-cli list done
task-cli list todo
task-cli list in-progress
```

## Task Properties

Each task has the following properties:

- **id**: Unique identifier (auto-generated)
- **description**: Task description
- **status**: One of `todo`, `in-progress`, or `done`
- **createdAt**: Unix timestamp when task was created
- **updatedAt**: Unix timestamp when task was last updated

## Data Storage

Tasks are stored in a `tasks.json` file in the current directory. The file is automatically created when you add your first task.

## Project Structure

```
TaskTracker/
├── Cargo.toml          # Project configuration
├── src/
│   ├── main.rs         # Entry point
│   ├── task.rs         # Task model and JSON parsing
│   ├── storage.rs      # File I/O operations
│   └── cli.rs          # CLI command handlers
├── README.md           # English documentation (this file)
├── README.zh-CN.md     # Chinese documentation
├── learning.md         # Learning guide for Rust beginners (English)
├── learning.zh-CN.md   # Learning guide for Rust beginners (Chinese)
├── DESIGN.md           # Software design document (English)
└── DESIGN.zh-CN.md     # Software design document (Chinese)
```

## Error Handling

The application handles various error cases:

- Invalid command arguments
- Missing or invalid task IDs
- File I/O errors
- JSON parsing errors
- Empty descriptions

All errors are displayed with helpful error messages.

## Development

Run tests:

```bash
cargo test
```

Run the application in development mode:

```bash
cargo run -- add "Test task"
```

## License

This project is for educational purposes.

