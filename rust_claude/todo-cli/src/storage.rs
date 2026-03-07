use anyhow::{Context, Ok, Result};
use std::fs;
use std::path::PathBuf;

use crate::task::TaskList;

pub struct Storage {
    file_path: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));

        let file_path = home.join(".todo.json");

        Ok(Self { file_path })
    }

    pub fn load(&self) -> Result<TaskList> {
        if !self.file_path.exists() {
            return Ok(TaskList::new());
        }

        let contents = fs::read_to_string(&self.file_path).context("Failed to read todos file")?;

        let task_list: TaskList =
            serde_json::from_str(&contents).context("Failed to parse todos file")?;

        Ok(task_list)
    }

    pub fn save(&self, task_list: &TaskList) -> Result<()> {
        let json = serde_json::to_string_pretty(task_list).context("Failed to serialize tasks")?;

        fs::write(&self.file_path, json).context("Failed to write todos file")?;
        Ok(())
    }
}
