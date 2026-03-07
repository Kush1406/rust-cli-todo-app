mod storage;
mod task;

use anyhow::Result;
use clap::{Parser, Subcommand};
use storage::Storage;

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A simple CLI todo application", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    // Add a new task
    Add {
        description: String,
    },
    // List all tasks
    List,
    // Mark a task as completed
    Complete {
        // Task ID to complete
        id: usize,
    },
    // Delete a task
    Delete {
        // Task ID to delete
        id: usize,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let storage = Storage::new()?;

    match cli.command {
        Commands::Add { description } => {
            let mut tasks = storage.load()?;
            let task = tasks.add(description);
            let id = task.id;
            let desc = task.description.clone();
            // `task` reference dropped here

            storage.save(&tasks)?;
            println!("✓ Added task #{}: {}", id, desc);
        }

        Commands::List => {
            let tasks = storage.load()?;
            if tasks.list().is_empty() {
                println!("No tasks yet. Add one with: todo add \"your task\"");
                return Ok(());
            }

            for task in tasks.list() {
                let status = if task.completed { "✓" } else { " " };
                println!("{}. [{}] {}", task.id, status, task.description);
            }
        }
        Commands::Complete { id } => {
            let mut tasks = storage.load()?;
            tasks.complete(id)?;
            storage.save(&tasks)?;
            println!("Completed task with id {}", id);
        }
        Commands::Delete { id } => {
            let mut tasks = storage.load()?;
            tasks.delete(id)?;
            storage.save(&tasks)?;
            println!("Deleted task with id {}", id);
        }
    }

    Ok(())
}
