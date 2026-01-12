# 任务追踪器 CLI

一个使用 Rust 构建的简单命令行界面（CLI）应用程序，用于追踪和管理您的任务。本项目仅使用 Rust 标准库，无需外部依赖。

[English](README.md) | [中文](README.zh-CN.md)

## 功能特性

- ✅ 添加、更新和删除任务
- ✅ 将任务标记为进行中或已完成
- ✅ 列出所有任务或按状态筛选（待办、进行中、已完成）
- ✅ 使用 JSON 文件进行持久化存储
- ✅ 自动生成任务 ID
- ✅ 时间戳追踪（createdAt, updatedAt）

## 安装

确保您已安装 Rust。如果尚未安装，请从 [rustup.rs](https://rustup.rs/) 安装。

构建项目：

```bash
cargo build --release
```

可执行文件将位于 `target/release/task-cli`（Windows 上为 `target/release/task-cli.exe`）。

## 使用方法

### 添加任务

```bash
task-cli add "购买 groceries"
# 输出: Task added successfully (ID: 1)
```

### 更新任务

```bash
task-cli update 1 "购买 groceries 并做晚餐"
# 输出: Task 1 updated successfully
```

### 删除任务

```bash
task-cli delete 1
# 输出: Task 1 deleted successfully
```

### 标记任务

```bash
task-cli mark-in-progress 1
# 输出: Task 1 marked as in progress

task-cli mark-done 1
# 输出: Task 1 marked as done
```

### 列出任务

```bash
# 列出所有任务
task-cli list

# 按状态列出任务
task-cli list done
task-cli list todo
task-cli list in-progress
```

## 任务属性

每个任务具有以下属性：

- **id**: 唯一标识符（自动生成）
- **description**: 任务描述
- **status**: 状态之一：`todo`、`in-progress` 或 `done`
- **createdAt**: 任务创建时的 Unix 时间戳
- **updatedAt**: 任务最后更新时的 Unix 时间戳

## 数据存储

任务存储在当前目录的 `tasks.json` 文件中。当您添加第一个任务时，文件会自动创建。

## 项目结构

```
TaskTracker/
├── Cargo.toml          # 项目配置
├── src/
│   ├── main.rs         # 入口点
│   ├── task.rs         # 任务模型和 JSON 解析
│   ├── storage.rs      # 文件 I/O 操作
│   └── cli.rs          # CLI 命令处理程序
├── README.md           # 英文文档
├── README.zh-CN.md     # 中文文档（本文件）
├── learning.md         # Rust 初学者学习指南（英文）
├── learning.zh-CN.md   # Rust 初学者学习指南（中文）
├── DESIGN.md           # 软件设计文档（英文）
└── DESIGN.zh-CN.md     # 软件设计文档（中文）
```

## 错误处理

应用程序处理各种错误情况：

- 无效的命令参数
- 缺失或无效的任务 ID
- 文件 I/O 错误
- JSON 解析错误
- 空描述

所有错误都会显示有用的错误消息。

## 开发

运行测试：

```bash
cargo test
```

在开发模式下运行应用程序：

```bash
cargo run -- add "测试任务"
```

## 许可证

本项目仅用于教育目的。

