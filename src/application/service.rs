use crate::domain::repository::TaskRepository;
use crate::domain::task::Task;

pub struct TodoService<R: TaskRepository> {
    repository: R,
}

impl<R: TaskRepository> TodoService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn add_task(&mut self, name: String) {
        if !name.is_empty() {
            let task = Task::new(name);
            self.repository.add(task);
        }
    }

    pub fn remove_task(&mut self, index: usize) -> Result<(), String> {
        self.repository.remove(index)
    }

    pub fn toggle_task(&mut self, index: usize) -> Result<(), String> {
        self.repository.toggle_status(index)
    }

    pub fn get_tasks(&self) -> Vec<&Task> {
        self.repository.get_all()
    }
}
