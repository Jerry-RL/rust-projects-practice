# 学习指南：Rust 任务追踪器 CLI

本文档总结了通过构建此任务追踪器 CLI 项目您将学到的关键 Rust 概念和模式。它专为想要理解代码工作原理以及演示了哪些概念的 Rust 初学者设计。

[English](learning.md) | [中文](learning.zh-CN.md)

## 目录

1. [项目概述](#项目概述)
2. [核心 Rust 概念](#核心-rust-概念)
3. [模块系统](#模块系统)
4. [错误处理](#错误处理)
5. [所有权和借用](#所有权和借用)
6. [模式匹配](#模式匹配)
7. [文件 I/O](#文件-io)
8. [字符串操作](#字符串操作)
9. [集合](#集合)
10. [测试](#测试)
11. [最佳实践](#最佳实践)

---

## 项目概述

本项目演示了仅使用 Rust 标准库构建完整的 CLI 应用程序。您将学习如何：
- 解析命令行参数
- 读写文件
- 手动处理 JSON 数据（无需外部库）
- 构建多模块 Rust 项目
- 优雅地处理错误

---

## 核心 Rust 概念

### 1. 变量和可变性

```rust
let mut tasks = Storage::load_tasks()?;  // 'mut' 允许修改
let id: u32 = args[2].parse()?;          // 类型注解
```

**关键学习点：**
- Rust 中变量默认是不可变的
- 使用 `mut` 关键字使变量可变
- 类型注解有助于清晰性和编译器检查

### 2. 函数和返回类型

```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    // 函数返回 Result 类型用于错误处理
}
```

**关键学习点：**
- 函数可以返回 `Result<T, E>` 进行错误处理
- `Result` 有两个变体：`Ok(value)` 和 `Err(error)`
- `?` 运算符自动传播错误

### 3. 结构体和枚举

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

**关键学习点：**
- 结构体将相关数据组合在一起
- 枚举表示一组固定的变体
- 两者都可以使用 `impl` 块实现方法

---

## 模块系统

### 模块组织

```
src/
├── main.rs      # 入口点，导入其他模块
├── task.rs      # 任务相关代码
├── storage.rs   # 文件 I/O 代码
└── cli.rs       # CLI 命令处理
```

**关键学习点：**
- Rust 使用模块来组织代码
- 每个文件可以是一个模块
- 使用 `mod` 关键字声明模块
- 使用 `pub` 使项目在模块间公开
- `use` 关键字从模块导入项目

### 模块声明示例

```rust
// 在 main.rs 中
mod task;
mod storage;
mod cli;

// 在其他文件中
use crate::task::Task;  // 从 crate 根目录的绝对路径
```

---

## 错误处理

### Result 类型

Rust 使用 `Result<T, E>` 处理可能失败的函数：

```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    let content = fs::read_to_string(TASKS_FILE)
        .map_err(|e| format!("读取失败: {}", e))?;
    // 如果 read_to_string 失败，? 会提前返回错误
    Ok(tasks)  // 成功情况
}
```

**关键学习点：**
- `Result<T, E>` 有两个变体：`Ok(T)` 和 `Err(E)`
- `?` 运算符自动传播错误
- `map_err()` 转换错误类型
- 始终处理成功和错误两种情况

### 错误传播

```rust
let id: u32 = args[2]
    .parse()
    .map_err(|_| "无效的任务 ID".to_string())?;
```

**关键学习点：**
- `parse()` 返回 `Result<T, ParseIntError>`
- `map_err()` 将错误转换为我们的错误类型（`String`）
- 如果解析失败，`?` 会传播错误

---

## 所有权和借用

### 所有权规则

```rust
pub fn update_description(&mut self, description: String) {
    self.description = description;  // 移动所有权
    self.updated_at = Self::current_timestamp();
}
```

**关键学习点：**
- `&self` - 不可变借用（只读）
- `&mut self` - 可变借用（可以修改）
- `self` - 获取所有权（移动值）
- Rust 的借用检查器确保内存安全

### 集合中的借用

```rust
let task = tasks
    .iter_mut()           // 获取可变迭代器
    .find(|t| t.id == id) // 借用每个任务进行检查
    .ok_or_else(|| format!("未找到 ID 为 {} 的任务", id))?;
// task 是对 tasks 中元素的可变引用
```

**关键学习点：**
- `iter()` - 不可变迭代器
- `iter_mut()` - 可变迭代器
- `find()` 临时借用元素
- 引用不获取所有权

---

## 模式匹配

### Match 表达式

```rust
match command.as_str() {
    "add" => cli::handle_add(&args),
    "update" => cli::handle_update(&args),
    "delete" => cli::handle_delete(&args),
    _ => {
        eprintln!("未知命令: {}", command);
        Err("无效命令".to_string())
    }
}
```

**关键学习点：**
- `match` 是穷尽的 - 必须处理所有情况
- `_` 是通配符模式
- 模式匹配功能强大且安全

### If Let 模式

```rust
let key = key.strip_prefix('"')
    .and_then(|s| s.strip_suffix('"'))
    .ok_or_else(|| "无效的键格式".to_string())?;
```

**关键学习点：**
- `Option<T>` 有 `Some(T)` 和 `None` 两个变体
- `and_then()` 链接 `Option` 操作
- `ok_or_else()` 将 `Option` 转换为 `Result`

---

## 文件 I/O

### 读取文件

```rust
use std::fs;

let content = fs::read_to_string(TASKS_FILE)
    .map_err(|e| format!("读取失败: {}", e))?;
```

**关键学习点：**
- `fs::read_to_string()` 将整个文件读取为 String
- 返回 `Result<String, io::Error>`
- 函数返回时文件会自动关闭

### 写入文件

```rust
fs::write(TASKS_FILE, json)
    .map_err(|e| format!("写入失败: {}", e))?;
```

**关键学习点：**
- `fs::write()` 原子性地写入整个文件
- 如果文件不存在则创建
- 覆盖现有文件

### 文件存在性检查

```rust
use std::path::Path;

if !Path::new(TASKS_FILE).exists() {
    return Ok(Vec::new());
}
```

**关键学习点：**
- `Path` 类型表示文件系统路径
- 跨平台路径处理
- `exists()` 检查路径是否存在

---

## 字符串操作

### String vs &str

```rust
let description: String = args[2].clone();  // 拥有的 String
let status_filter = args[2].as_str();       // 字符串切片 &str
```

**关键学习点：**
- `String` - 拥有的、可增长的字符串
- `&str` - 字符串切片，借用的引用
- `as_str()` 将 `String` 转换为 `&str`
- `clone()` 创建拥有的副本

### 字符串方法

```rust
// 转义 JSON 字符串
fn escape_json_string(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            // ...
        })
        .collect()  // 将迭代器收集为 String
}
```

**关键学习点：**
- `chars()` - 字符迭代器
- `flat_map()` - 展平嵌套迭代器
- `collect()` - 将迭代器转换为集合
- 字符串操作经常使用迭代器

---

## 集合

### 向量

```rust
let mut tasks = Vec::new();        // 创建空向量
tasks.push(task);                  // 添加元素
tasks.retain(|t| t.id != id);     // 移除匹配的元素
let max_id = tasks.iter().map(|t| t.id).max();  // 查找最大值
```

**关键学习点：**
- `Vec<T>` - 可增长的数组
- `push()` - 添加到末尾
- `retain()` - 保留匹配谓词的元素
- 迭代器方法：`iter()`、`map()`、`filter()`、`find()`

### 迭代器方法

```rust
tasks.iter()                    // 不可变迭代器
    .filter(|t| matches!(t.status, TaskStatus::Done))  // 过滤
    .collect()                   // 收集到 Vec
```

**关键学习点：**
- 迭代器是惰性的（直到消费时才执行）
- 链接多个操作
- `collect()` 消费迭代器
- 非常高效且符合 Rust 习惯用法

---

## 测试

### 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(1, "测试任务".to_string());
        assert_eq!(task.id, 1);
        assert_eq!(task.description, "测试任务");
    }
}
```

**关键学习点：**
- `#[cfg(test)]` - 仅在测试模式下编译测试
- `#[test]` - 标记测试函数
- `assert_eq!()` - 断言宏
- 测试与代码在同一文件中（常见模式）

### 运行测试

```bash
cargo test              # 运行所有测试
cargo test -- --nocapture  # 显示 println! 输出
```

---

## 最佳实践

### 1. 错误处理

✅ **好的做法：**
```rust
let id: u32 = args[2]
    .parse()
    .map_err(|_| "无效的任务 ID".to_string())?;
```

❌ **不好的做法：**
```rust
let id: u32 = args[2].parse().unwrap();  // 错误时 panic！
```

**原因：** 始终优雅地处理错误。`unwrap()` 会导致 panic。

### 2. 函数签名

✅ **好的做法：**
```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    // 清晰的返回类型
}
```

**原因：** 使错误处理明确且可组合。

### 3. 默认不可变性

✅ **好的做法：**
```rust
let tasks = Storage::load_tasks()?;  // 不可变
let mut tasks = Storage::load_tasks()?;  // 仅在需要时可变
```

**原因：** 防止意外修改，代码更安全。

### 4. 模式匹配

✅ **好的做法：**
```rust
match status_filter {
    "done" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::Done)),
    "todo" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::Todo)),
    _ => return Err("无效的状态".to_string()),
}
```

**原因：** 穷尽且清晰，编译器确保处理所有情况。

### 5. 文档

✅ **好的做法：**
```rust
// 从 JSON 文件加载所有任务
pub fn load_tasks() -> Result<Vec<Task>, String> {
```

**原因：** 注释解释"为什么"，代码解释"是什么"。

---

## 本项目中的常见模式

### 1. Result 传播

```rust
fn do_something() -> Result<(), String> {
    let data = read_file()?;      // ? 传播错误
    let parsed = parse(data)?;    // ? 传播错误
    save(parsed)?;                 // ? 传播错误
    Ok(())                         // 成功
}
```

### 2. Option 处理

```rust
let task = tasks.iter().find(|t| t.id == id)
    .ok_or_else(|| format!("未找到 ID 为 {} 的任务", id))?;
```

### 3. 迭代器链

```rust
let next_id = tasks.iter()
    .map(|t| t.id)
    .max()
    .unwrap_or(0) + 1;
```

### 4. 字符串格式化

```rust
format!("任务 {} 更新成功", id)
eprintln!("错误: {}", e);  // 错误输出
println!("任务添加成功 (ID: {})", task.id);
```

---

## 您学到了什么

通过完成本项目，您已经学习了：

1. ✅ **Rust 基础**：变量、函数、类型、所有权
2. ✅ **错误处理**：`Result` 类型、`?` 运算符、错误传播
3. ✅ **集合**：`Vec`、迭代器、常用方法
4. ✅ **文件 I/O**：读写文件、路径处理
5. ✅ **字符串操作**：`String` vs `&str`、常用方法
6. ✅ **模式匹配**：`match`、`if let`、`Option` 处理
7. ✅ **模块系统**：组织代码、可见性、导入
8. ✅ **CLI 编程**：参数解析、用户交互
9. ✅ **测试**：编写和运行单元测试
10. ✅ **最佳实践**：错误处理、不可变性、文档

---

## 下一步

现在您已经完成了本项目，可以考虑：

1. **添加更多功能：**
   - 按描述搜索任务
   - 按日期或状态排序任务
   - 导出/导入任务
   - 任务优先级

2. **学习更多 Rust：**
   - 特征（Traits）和泛型
   - 生命周期（高级）
   - 异步编程
   - 外部 crate（serde、clap 等）

3. **改进项目：**
   - 更好的 JSON 解析（使用 serde_json）
   - 更好的 CLI（使用 clap）
   - 更好的错误类型（自定义 Error 枚举）
   - 更好的日期格式化

4. **构建更多项目：**
   - Web 服务器
   - 数据库客户端
   - 游戏
   - 系统工具

---

## 资源

- [Rust 官方教程](https://doc.rust-lang.org/book/) - 全面的 Rust 指南
- [Rust 示例](https://doc.rust-lang.org/rust-by-example/) - 通过示例学习
- [Rustlings](https://github.com/rust-lang/rustlings) - 交互式练习
- [Rust API 文档](https://doc.rust-lang.org/std/) - 标准库文档

---

祝您 Rust 学习愉快！🦀

