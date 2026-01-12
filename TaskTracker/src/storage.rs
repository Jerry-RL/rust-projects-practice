use crate::task::Task;
use std::fs;
use std::path::Path;

const TASKS_FILE: &str = "tasks.json";

pub struct Storage;

impl Storage {
    // Load all tasks from JSON file
    pub fn load_tasks() -> Result<Vec<Task>, String> {
        if !Path::new(TASKS_FILE).exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(TASKS_FILE)
            .map_err(|e| format!("Failed to read tasks file: {}", e))?;

        if content.trim().is_empty() {
            return Ok(Vec::new());
        }

        Self::parse_tasks_json(&content)
    }

    // Save all tasks to JSON file
    pub fn save_tasks(tasks: &[Task]) -> Result<(), String> {
        let json = Self::tasks_to_json(tasks);
        fs::write(TASKS_FILE, json)
            .map_err(|e| format!("Failed to write tasks file: {}", e))?;
        Ok(())
    }

    // Parse tasks array from JSON string
    fn parse_tasks_json(json: &str) -> Result<Vec<Task>, String> {
        let json = json.trim();
        
        // Handle empty array
        if json == "[]" {
            return Ok(Vec::new());
        }

        if !json.starts_with('[') || !json.ends_with(']') {
            return Err("Invalid JSON array format".to_string());
        }

        let content = &json[1..json.len() - 1];
        if content.trim().is_empty() {
            return Ok(Vec::new());
        }

        let mut tasks = Vec::new();
        let task_strings = Self::split_json_array(content)?;

        for task_str in task_strings {
            let task = Task::from_json(&task_str)?;
            tasks.push(task);
        }

        Ok(tasks)
    }

    // Convert tasks array to JSON string
    fn tasks_to_json(tasks: &[Task]) -> String {
        if tasks.is_empty() {
            return "[]".to_string();
        }

        let mut json = String::from("[");
        for (i, task) in tasks.iter().enumerate() {
            if i > 0 {
                json.push(',');
            }
            json.push_str(&task.to_json());
        }
        json.push(']');
        json
    }

    // Split JSON array into individual object strings
    fn split_json_array(content: &str) -> Result<Vec<String>, String> {
        let mut objects = Vec::new();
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
                    '{' => {
                        depth += 1;
                        current.push(c);
                    }
                    '}' => {
                        depth -= 1;
                        current.push(c);
                        if depth == 0 {
                            objects.push(current.trim().to_string());
                            current.clear();
                        }
                    }
                    ',' if depth == 0 => {
                        // Skip commas at top level
                    }
                    _ => {
                        if depth > 0 {
                            current.push(c);
                        }
                    }
                }
            } else {
                current.push(c);
            }
        }

        if !current.trim().is_empty() {
            objects.push(current.trim().to_string());
        }

        Ok(objects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tasks_json_roundtrip() {
        let tasks = vec![
            Task::new(1, "Task 1".to_string()),
            Task::new(2, "Task 2".to_string()),
        ];
        let json = Storage::tasks_to_json(&tasks);
        let parsed = Storage::parse_tasks_json(&json).unwrap();
        assert_eq!(tasks.len(), parsed.len());
        assert_eq!(tasks[0].id, parsed[0].id);
    }
}

