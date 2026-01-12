use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

impl TaskStatus {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "todo" => Some(TaskStatus::Todo),
            "in-progress" => Some(TaskStatus::InProgress),
            "done" => Some(TaskStatus::Done),
            _ => None,
        }
    }

    pub fn to_str(&self) -> &str {
        match self {
            TaskStatus::Todo => "todo",
            TaskStatus::InProgress => "in-progress",
            TaskStatus::Done => "done",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub status: TaskStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Task {
    pub fn new(id: u32, description: String) -> Self {
        let now = Self::current_timestamp();
        Task {
            id,
            description,
            status: TaskStatus::Todo,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update_description(&mut self, description: String) {
        self.description = description;
        self.updated_at = Self::current_timestamp();
    }

    pub fn mark_in_progress(&mut self) {
        self.status = TaskStatus::InProgress;
        self.updated_at = Self::current_timestamp();
    }

    pub fn mark_done(&mut self) {
        self.status = TaskStatus::Done;
        self.updated_at = Self::current_timestamp();
    }

    fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    // Convert Task to JSON string manually (no external dependencies)
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":{},"description":"{}","status":"{}","createdAt":{},"updatedAt":{}}}"#,
            self.id,
            escape_json_string(&self.description),
            self.status.to_str(),
            self.created_at,
            self.updated_at
        )
    }

    // Parse Task from JSON string manually
    pub fn from_json(json: &str) -> Result<Self, String> {
        let json = json.trim();
        if !json.starts_with('{') || !json.ends_with('}') {
            return Err("Invalid JSON format".to_string());
        }

        let content = &json[1..json.len() - 1];
        let mut id: Option<u32> = None;
        let mut description: Option<String> = None;
        let mut status: Option<TaskStatus> = None;
        let mut created_at: Option<u64> = None;
        let mut updated_at: Option<u64> = None;

        for pair in split_json_pairs(content) {
            let (key, value) = parse_json_pair(pair)?;
            match key {
                "id" => id = Some(value.parse().map_err(|_| "Invalid id")?),
                "description" => description = Some(unescape_json_string(&value)),
                "status" => {
                    status = Some(
                        TaskStatus::from_str(&value)
                            .ok_or_else(|| "Invalid status".to_string())?,
                    )
                }
                "createdAt" => {
                    created_at = Some(value.parse().map_err(|_| "Invalid createdAt")?)
                }
                "updatedAt" => {
                    updated_at = Some(value.parse().map_err(|_| "Invalid updatedAt")?)
                }
                _ => {}
            }
        }

        Ok(Task {
            id: id.ok_or_else(|| "Missing id".to_string())?,
            description: description.ok_or_else(|| "Missing description".to_string())?,
            status: status.ok_or_else(|| "Missing status".to_string())?,
            created_at: created_at.ok_or_else(|| "Missing createdAt".to_string())?,
            updated_at: updated_at.ok_or_else(|| "Missing updatedAt".to_string())?,
        })
    }
}

// Helper function to escape JSON strings
fn escape_json_string(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'],
            '\r' => vec!['\\', 'r'],
            '\t' => vec!['\\', 't'],
            _ => vec![c],
        })
        .collect()
}

// Helper function to unescape JSON strings
fn unescape_json_string(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => result.push('"'),
                Some('\\') => result.push('\\'),
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some(other) => {
                    result.push('\\');
                    result.push(other);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }
    result
}

// Split JSON object into key-value pairs
fn split_json_pairs(content: &str) -> Vec<String> {
    let mut pairs = Vec::new();
    let mut current = String::new();
    let mut depth = 0;
    let mut in_string = false;
    let mut escape_next = false;

    for c in content.chars() {
        if escape_next {
            current.push(c);
            escape_next = false;
            continue;
        }

        if c == '\\' && in_string {
            escape_next = true;
            current.push(c);
            continue;
        }

        if c == '"' {
            in_string = !in_string;
            current.push(c);
            continue;
        }

        if !in_string {
            match c {
                '{' | '[' => {
                    depth += 1;
                    current.push(c);
                }
                '}' | ']' => {
                    depth -= 1;
                    current.push(c);
                }
                ',' if depth == 0 => {
                    if !current.trim().is_empty() {
                        pairs.push(current.trim().to_string());
                    }
                    current.clear();
                }
                _ => current.push(c),
            }
        } else {
            current.push(c);
        }
    }

    if !current.trim().is_empty() {
        pairs.push(current.trim().to_string());
    }

    pairs
}

// Parse a key-value pair from JSON
fn parse_json_pair(pair: &str) -> Result<(&str, String), String> {
    let parts: Vec<&str> = pair.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err("Invalid JSON pair format".to_string());
    }

    let key = parts[0].trim();
    let value = parts[1].trim();

    // Remove quotes from key
    let key = key.strip_prefix('"').and_then(|s| s.strip_suffix('"')).ok_or_else(|| "Invalid key format".to_string())?;

    // Parse value (remove quotes if string, keep as-is if number)
    let value = if value.starts_with('"') && value.ends_with('"') {
        value[1..value.len() - 1].to_string()
    } else {
        value.to_string()
    };

    Ok((key, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(1, "Test task".to_string());
        assert_eq!(task.id, 1);
        assert_eq!(task.description, "Test task");
        assert_eq!(task.status, TaskStatus::Todo);
    }

    #[test]
    fn test_task_json_roundtrip() {
        let task = Task::new(1, "Test task".to_string());
        let json = task.to_json();
        let parsed = Task::from_json(&json).unwrap();
        assert_eq!(task.id, parsed.id);
        assert_eq!(task.description, parsed.description);
        assert_eq!(task.status.to_str(), parsed.status.to_str());
    }
}

