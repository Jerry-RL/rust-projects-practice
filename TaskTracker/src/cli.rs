use crate::storage::Storage;
use crate::task::{Task, TaskStatus};

pub fn print_usage() {
    println!("Usage: task-cli <command> [arguments]");
    println!("\nCommands:");
    println!("  add <description>                    Add a new task");
    println!("  update <id> <description>            Update a task");
    println!("  delete <id>                         Delete a task");
    println!("  mark-in-progress <id>                Mark a task as in progress");
    println!("  mark-done <id>                       Mark a task as done");
    println!("  list [status]                        List tasks (all, done, todo, in-progress)");
}

pub fn handle_add(args: &[String]) -> Result<(), String> {
    if args.len() < 3 {
        return Err("Usage: task-cli add <description>".to_string());
    }

    let description = args[2].clone();
    if description.is_empty() {
        return Err("Description cannot be empty".to_string());
    }

    let mut tasks = Storage::load_tasks()?;
    
    // Find the next available ID
    let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    
    let task = Task::new(next_id, description);
    tasks.push(task.clone());
    
    Storage::save_tasks(&tasks)?;
    println!("Task added successfully (ID: {})", task.id);
    Ok(())
}

pub fn handle_update(args: &[String]) -> Result<(), String> {
    if args.len() < 4 {
        return Err("Usage: task-cli update <id> <description>".to_string());
    }

    let id: u32 = args[2]
        .parse()
        .map_err(|_| "Invalid task ID".to_string())?;
    let description = args[3].clone();

    if description.is_empty() {
        return Err("Description cannot be empty".to_string());
    }

    let mut tasks = Storage::load_tasks()?;
    
    let task = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("Task with ID {} not found", id))?;
    
    task.update_description(description);
    Storage::save_tasks(&tasks)?;
    println!("Task {} updated successfully", id);
    Ok(())
}

pub fn handle_delete(args: &[String]) -> Result<(), String> {
    if args.len() < 3 {
        return Err("Usage: task-cli delete <id>".to_string());
    }

    let id: u32 = args[2]
        .parse()
        .map_err(|_| "Invalid task ID".to_string())?;

    let mut tasks = Storage::load_tasks()?;
    let initial_len = tasks.len();
    tasks.retain(|t| t.id != id);

    if tasks.len() == initial_len {
        return Err(format!("Task with ID {} not found", id));
    }

    Storage::save_tasks(&tasks)?;
    println!("Task {} deleted successfully", id);
    Ok(())
}

pub fn handle_mark_in_progress(args: &[String]) -> Result<(), String> {
    if args.len() < 3 {
        return Err("Usage: task-cli mark-in-progress <id>".to_string());
    }

    let id: u32 = args[2]
        .parse()
        .map_err(|_| "Invalid task ID".to_string())?;

    let mut tasks = Storage::load_tasks()?;
    let task = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("Task with ID {} not found", id))?;
    
    task.mark_in_progress();
    Storage::save_tasks(&tasks)?;
    println!("Task {} marked as in progress", id);
    Ok(())
}

pub fn handle_mark_done(args: &[String]) -> Result<(), String> {
    if args.len() < 3 {
        return Err("Usage: task-cli mark-done <id>".to_string());
    }

    let id: u32 = args[2]
        .parse()
        .map_err(|_| "Invalid task ID".to_string())?;

    let mut tasks = Storage::load_tasks()?;
    let task = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("Task with ID {} not found", id))?;
    
    task.mark_done();
    Storage::save_tasks(&tasks)?;
    println!("Task {} marked as done", id);
    Ok(())
}

pub fn handle_list(args: &[String]) -> Result<(), String> {
    let tasks = Storage::load_tasks()?;

    let filtered_tasks: Vec<&Task> = if args.len() >= 3 {
        let status_filter = args[2].as_str();
        match status_filter {
            "done" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::Done)).collect(),
            "todo" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::Todo)).collect(),
            "in-progress" => tasks.iter().filter(|t| matches!(t.status, TaskStatus::InProgress)).collect(),
            _ => {
                return Err(format!("Invalid status filter: {}. Use: done, todo, or in-progress", status_filter));
            }
        }
    } else {
        tasks.iter().collect()
    };

    if filtered_tasks.is_empty() {
        println!("No tasks found.");
        return Ok(());
    }

    println!("{:-<80}", "");
    println!("{:<5} {:<15} {:<40} {:<20}", "ID", "Status", "Description", "Updated At");
    println!("{:-<80}", "");

    for task in filtered_tasks {
        let updated_at = format_timestamp(task.updated_at);
        let description = if task.description.len() > 38 {
            format!("{}...", &task.description[..38])
        } else {
            task.description.clone()
        };
        println!(
            "{:<5} {:<15} {:<40} {:<20}",
            task.id,
            task.status.to_str(),
            description,
            updated_at
        );
    }

    println!("{:-<80}", "");
    Ok(())
}

fn format_timestamp(ts: u64) -> String {
    use std::time::{SystemTime, UNIX_EPOCH, Duration};
    
    let datetime = UNIX_EPOCH + Duration::from_secs(ts);
    let system_time = SystemTime::from(datetime);
    
    // Format as readable date-time (simplified)
    // In a real application, you might want to use a date formatting library
    // For now, we'll use a simple format
    format!("{}", ts)
}

