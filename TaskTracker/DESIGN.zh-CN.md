# 软件设计文档：任务追踪器 CLI

[English](DESIGN.md) | [中文](DESIGN.zh-CN.md)

## 目录

1. [概述](#概述)
2. [系统架构](#系统架构)
3. [模块设计](#模块设计)
4. [数据模型](#数据模型)
5. [设计模式](#设计模式)
6. [数据流](#数据流)
7. [错误处理策略](#错误处理策略)
8. [文件组织](#文件组织)
9. [API 设计](#api-设计)
10. [未来改进](#未来改进)

---

## 概述

任务追踪器 CLI 是一个使用 Rust 构建的命令行应用程序，允许用户通过简单的界面管理任务。应用程序采用模块化架构，职责清晰，仅使用 Rust 标准库。

### 关键设计原则

- **模块化**：CLI、业务逻辑和数据持久化之间的清晰分离
- **错误处理**：使用 Rust 的 `Result` 类型进行全面错误处理
- **无外部依赖**：仅使用标准库，最大化可移植性
- **简洁性**：简单直接的设计，易于理解和维护

---

## 系统架构

### 高层架构

```
┌─────────────────────────────────────────────────────────┐
│                    用户界面                               │
│                  (命令行参数)                              │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                     CLI 层                               │
│                  (cli.rs 模块)                           │
│  - 命令解析                                               │
│  - 输入验证                                               │
│  - 用户反馈                                               │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                   业务逻辑层                              │
│                   (task.rs 模块)                          │
│  - 任务模型                                               │
│  - 任务操作                                               │
│  - JSON 序列化/反序列化                                   │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                    数据层                                │
│                 (storage.rs 模块)                        │
│  - 文件 I/O 操作                                         │
│  - JSON 解析                                             │
│  - 数据持久化                                             │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│                   文件系统                               │
│                  (tasks.json)                            │
└─────────────────────────────────────────────────────────┘
```

### 组件交互

1. **入口点** (`main.rs`): 解析命令行参数并路由到相应的处理程序
2. **CLI 模块** (`cli.rs`): 处理用户命令并验证输入
3. **任务模块** (`task.rs`): 定义任务数据结构和业务逻辑
4. **存储模块** (`storage.rs`): 管理文件 I/O 和 JSON 操作

---

## 模块设计

### 1. 主模块 (`main.rs`)

**职责**：应用程序入口点和命令路由

**关键函数**：
- `main()`: 解析参数并路由命令的入口点

**设计决策**：
- 使用模式匹配进行命令路由
- 以适当的错误代码退出
- 将所有逻辑委托给专门的模块

### 2. CLI 模块 (`cli.rs`)

**职责**：命令行界面处理

**关键函数**：
- `print_usage()`: 显示帮助信息
- `handle_add()`: 添加新任务
- `handle_update()`: 更新现有任务
- `handle_delete()`: 删除任务
- `handle_mark_in_progress()`: 将任务标记为进行中
- `handle_mark_done()`: 将任务标记为已完成
- `handle_list()`: 列出任务（可选过滤）

**设计模式**：命令模式（每个命令是一个独立的处理函数）

**错误处理**：
- 在处理前验证输入
- 返回 `Result<(), String>` 进行错误传播
- 提供用户友好的错误消息

### 3. 任务模块 (`task.rs`)

**职责**：任务数据模型和业务逻辑

**关键组件**：

#### TaskStatus 枚举
```rust
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}
```

**方法**：
- `from_str()`: 将字符串转换为 TaskStatus
- `to_str()`: 将 TaskStatus 转换为字符串

#### Task 结构体
```rust
pub struct Task {
    pub id: u32,
    pub description: String,
    pub status: TaskStatus,
    pub created_at: u64,
    pub updated_at: u64,
}
```

**方法**：
- `new()`: 创建新任务，自动生成时间戳
- `update_description()`: 更新任务描述和时间戳
- `mark_in_progress()`: 将状态更改为进行中
- `mark_done()`: 将状态更改为已完成
- `to_json()`: 将任务序列化为 JSON 字符串
- `from_json()`: 从 JSON 字符串反序列化任务

**设计决策**：
- 手动 JSON 解析（无外部依赖）
- 时间戳存储为 Unix 时间戳（u64）
- 默认不可变，可变操作需要 `&mut self`

### 4. 存储模块 (`storage.rs`)

**职责**：数据持久化和文件操作

**关键函数**：
- `load_tasks()`: 从 JSON 文件加载所有任务
- `save_tasks()`: 将所有任务保存到 JSON 文件
- `parse_tasks_json()`: 解析 JSON 数组字符串
- `tasks_to_json()`: 将任务向量转换为 JSON 字符串
- `split_json_array()`: 将 JSON 数组拆分为单个对象

**设计模式**：仓库模式（抽象数据访问）

**设计决策**：
- 单文件存储（`tasks.json`）
- 原子写入（每次保存时重写整个文件）
- 自动处理文件创建
- 手动 JSON 解析以实现零依赖

---

## 数据模型

### Task 实体

```
Task
├── id: u32                    # 唯一标识符
├── description: String         # 任务描述
├── status: TaskStatus         # 当前状态
├── created_at: u64            # 创建时间戳
└── updated_at: u64            # 最后更新时间戳
```

### TaskStatus 枚举

```
TaskStatus
├── Todo                       # 初始状态
├── InProgress                 # 进行中
└── Done                       # 已完成
```

### JSON 表示

```json
[
  {
    "id": 1,
    "description": "购买 groceries",
    "status": "todo",
    "createdAt": 1234567890,
    "updatedAt": 1234567890
  }
]
```

### 数据流

1. **创建**：用户输入 → Task::new() → Storage::save_tasks()
2. **读取**：Storage::load_tasks() → Task::from_json() → 显示
3. **更新**：Storage::load_tasks() → 修改 → Storage::save_tasks()
4. **删除**：Storage::load_tasks() → 过滤 → Storage::save_tasks()

---

## 设计模式

### 1. 命令模式

每个 CLI 命令都实现为独立的处理函数：

```rust
match command.as_str() {
    "add" => cli::handle_add(&args),
    "update" => cli::handle_update(&args),
    // ...
}
```

**优点**：
- 职责清晰分离
- 易于添加新命令
- 可独立测试

### 2. 仓库模式

`Storage` 结构体抽象了数据访问：

```rust
pub struct Storage;

impl Storage {
    pub fn load_tasks() -> Result<Vec<Task>, String>;
    pub fn save_tasks(tasks: &[Task]) -> Result<(), String>;
}
```

**优点**：
- 将业务逻辑与存储实现解耦
- 易于交换存储后端
- 集中错误处理

### 3. 建造者模式（隐式）

任务创建使用类似建造者的模式：

```rust
let task = Task::new(id, description);
// 状态默认为 Todo，时间戳自动生成
```

### 4. 策略模式（隐式）

不同的状态转换使用不同的方法：

```rust
task.mark_in_progress();  // 策略 1
task.mark_done();         // 策略 2
```

---

## 数据流

### 添加任务流程

```
用户输入: "task-cli add '购买 groceries'"
    │
    ▼
main.rs: 解析参数
    │
    ▼
cli.rs: handle_add()
    │
    ├─► 验证输入
    │
    ├─► Storage::load_tasks()
    │   │
    │   └─► 读取 tasks.json
    │       │
    │       └─► 解析 JSON → Vec<Task>
    │
    ├─► 计算 next_id
    │
    ├─► Task::new(id, description)
    │
    ├─► 添加到向量
    │
    └─► Storage::save_tasks()
        │
        └─► 序列化为 JSON → 写入 tasks.json
```

### 列出任务流程

```
用户输入: "task-cli list done"
    │
    ▼
main.rs: 解析参数
    │
    ▼
cli.rs: handle_list()
    │
    ├─► Storage::load_tasks()
    │   │
    │   └─► 读取并解析 tasks.json
    │
    ├─► 按状态过滤（如果指定）
    │
    └─► 格式化并显示结果
```

---

## 错误处理策略

### 错误传播

应用程序使用 Rust 的 `Result<T, E>` 类型进行错误处理：

```rust
pub fn load_tasks() -> Result<Vec<Task>, String> {
    // 可能失败的操作返回 Result
    let content = fs::read_to_string(TASKS_FILE)
        .map_err(|e| format!("读取失败: {}", e))?;
    // ? 运算符自动传播错误
    Ok(tasks)
}
```

### 错误类型

1. **输入验证错误**：无效参数、空描述
2. **文件 I/O 错误**：文件读写失败
3. **解析错误**：无效 JSON 格式、缺少字段
4. **业务逻辑错误**：任务未找到、无效 ID

### 错误处理层级

1. **CLI 层**：验证用户输入，提供有用的错误消息
2. **业务逻辑层**：验证业务规则
3. **存储层**：处理文件系统错误

### 错误消息

所有错误都是用户友好且可操作的：

```rust
Err("Usage: task-cli add <description>".to_string())
Err(format!("未找到 ID 为 {} 的任务", id))
Err(format!("读取任务文件失败: {}", e))
```

---

## 文件组织

### 项目结构

```
TaskTracker/
├── Cargo.toml              # 项目配置
├── src/
│   ├── main.rs             # 入口点 (37 行)
│   ├── cli.rs              # CLI 处理程序 (187 行)
│   ├── task.rs             # 任务模型 (272 行)
│   └── storage.rs          # 文件 I/O (160 行)
├── README.md               # 英文文档
├── README.zh-CN.md         # 中文文档
├── learning.md             # 英文学习指南
├── learning.zh-CN.md       # 中文学习指南
├── DESIGN.md               # 本文档（英文）
├── DESIGN.zh-CN.md         # 设计文档（中文）
└── requirements.md         # 项目需求
```

### 模块依赖

```
main.rs
  ├─► cli.rs
  │     ├─► storage.rs
  │     └─► task.rs
  │
  └─► (间接依赖)
```

**依赖图**：
- `main.rs` → `cli.rs`
- `cli.rs` → `storage.rs`, `task.rs`
- `storage.rs` → `task.rs`
- `task.rs` → (无依赖)

---

## API 设计

### 公共 API

#### Task 模块

```rust
// 任务创建
pub fn Task::new(id: u32, description: String) -> Task

// 任务修改
pub fn Task::update_description(&mut self, description: String)
pub fn Task::mark_in_progress(&mut self)
pub fn Task::mark_done(&mut self)

// 序列化
pub fn Task::to_json(&self) -> String
pub fn Task::from_json(json: &str) -> Result<Task, String>

// 状态转换
pub fn TaskStatus::from_str(s: &str) -> Option<TaskStatus>
pub fn TaskStatus::to_str(&self) -> &str
```

#### Storage 模块

```rust
pub fn Storage::load_tasks() -> Result<Vec<Task>, String>
pub fn Storage::save_tasks(tasks: &[Task]) -> Result<(), String>
```

#### CLI 模块

```rust
pub fn print_usage()
pub fn handle_add(args: &[String]) -> Result<(), String>
pub fn handle_update(args: &[String]) -> Result<(), String>
pub fn handle_delete(args: &[String]) -> Result<(), String>
pub fn handle_mark_in_progress(args: &[String]) -> Result<(), String>
pub fn handle_mark_done(args: &[String]) -> Result<(), String>
pub fn handle_list(args: &[String]) -> Result<(), String>
```

### API 设计原则

1. **一致性**：所有处理程序遵循相同的签名模式
2. **错误处理**：所有操作返回 `Result` 进行错误处理
3. **不可变性**：函数不进行不必要的可变操作（`&mut self`）
4. **清晰性**：函数名称清楚地表明其目的

---

## 未来改进

### 潜在增强

1. **更好的 JSON 解析**
   - 使用 `serde` 和 `serde_json` 进行健壮的 JSON 处理
   - 对格式错误的 JSON 提供更好的错误消息

2. **增强的 CLI**
   - 使用 `clap` 进行更好的参数解析
   - 支持标志和选项
   - 彩色输出

3. **高级功能**
   - 任务优先级
   - 任务标签/分类
   - 截止日期
   - 任务搜索功能
   - 任务排序选项

4. **错误处理**
   - 自定义错误类型而不是 `String`
   - 错误上下文和堆栈跟踪
   - 更好的错误恢复

5. **测试**
   - 集成测试
   - 用于单元测试的模拟文件系统
   - 基于属性的测试

6. **性能**
   - 增量文件更新
   - 并发访问的文件锁定
   - 大型任务列表的压缩

7. **配置**
   - 可配置的文件位置
   - 自定义日期格式
   - 输出格式化选项

### 架构改进

1. **基于特征的设计**
   ```rust
   trait Storage {
       fn load(&self) -> Result<Vec<Task>, Error>;
       fn save(&self, tasks: &[Task]) -> Result<(), Error>;
   }
   ```

2. **事件驱动架构**
   - 任务创建事件
   - 状态更改事件
   - 审计日志

3. **插件系统**
   - 可扩展的命令系统
   - 自定义格式化器
   - 集成钩子

---

## 结论

任务追踪器 CLI 展示了一个清晰、模块化的架构，有效分离了职责。使用 Rust 的类型系统和错误处理确保了健壮性，而简单的设计使其易于理解和扩展。手动 JSON 解析虽然比使用库更复杂，但展示了字符串操作和解析技术的理解。

该架构是可扩展的，可以在保持代码清晰度和可维护性的同时添加其他功能。

