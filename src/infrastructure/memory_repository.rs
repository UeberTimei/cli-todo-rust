use crate::domain::repository::TaskRepository;
use crate::domain::task::Task;

pub struct InMemoryTaskRepository {
    tasks: Vec<Task>,
}

impl InMemoryTaskRepository {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }
}

impl TaskRepository for InMemoryTaskRepository {
    fn add(&mut self, task: Task) {
        self.tasks.push(task);
    }

    fn remove(&mut self, index: usize) -> Result<(), String> {
        if index > 0 && index <= self.tasks.len() {
            self.tasks.remove(index - 1);
            Ok(())
        } else {
            Err("Invalid index".to_string())
        }
    }

    fn get_all(&self) -> Vec<&Task> {
        self.tasks.iter().collect()
    }

    fn toggle_status(&mut self, index: usize) -> Result<(), String> {
        if index > 0 && index <= self.tasks.len() {
            self.tasks[index - 1].toggle_status();
            Ok(())
        } else {
            Err("Invalid index".to_string())
        }
    }
}
