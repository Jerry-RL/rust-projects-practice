mod task;
mod storage;
mod cli;

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        cli::print_usage();
        process::exit(1);
    }

    let command = &args[1];
    let result = match command.as_str() {
        "add" => cli::handle_add(&args),
        "update" => cli::handle_update(&args),
        "delete" => cli::handle_delete(&args),
        "mark-in-progress" => cli::handle_mark_in_progress(&args),
        "mark-done" => cli::handle_mark_done(&args),
        "list" => cli::handle_list(&args),
        _ => {
            eprintln!("Unknown command: {}", command);
            cli::print_usage();
            Err("Invalid command".to_string())
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

