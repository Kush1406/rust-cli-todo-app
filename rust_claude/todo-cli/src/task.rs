use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: usize,
    pub description: String,
    pub completed: bool,
}

impl Task {
    pub fn new(id: usize, description: String) -> Self {
        Self {
            id,
            description,
            completed: false,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskList {
    pub tasks: Vec<Task>,
    next_id: usize,
}
impl TaskList {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, description: String) -> &Task {
        let task = Task::new(self.next_id, description);
        self.tasks.push(task);
        self.next_id += 1;
        self.tasks.last().unwrap()
    }

    pub fn list(&self) -> &[Task] {
        &self.tasks
    }

    pub fn complete(&mut self, id: usize) -> anyhow::Result<()> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| anyhow::anyhow!("Task with id {} not found", id))?;

        task.completed = true;
        Ok(())
    }

    pub fn delete(&mut self, id: usize) -> anyhow::Result<()> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| anyhow::anyhow!("Tasks with id {} not found", id))?;

        self.tasks.remove(index);
        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {
        let mut list = TaskList::new();
        let task = list.add("Test task".to_string());
        assert_eq!(task.id, 1);
        assert_eq!(task.description, "Test task");
        assert!(!task.completed);
    }

    #[test]
    fn test_complete_task() {
        let mut list = TaskList::new();
        list.add("Test task".to_string());
        list.complete(1).unwrap();
        assert!(list.tasks[0].completed);
    }

    #[test]
    fn test_complete_nonexistent_task() {
        let mut list = TaskList::new();
        let result = list.complete(999);
        assert!(result.is_err());
    }
}