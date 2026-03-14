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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::memory_repository::InMemoryTaskRepository;

    #[test]
    fn should_add_task_with_valid_name() {
        let repo = InMemoryTaskRepository::new();
        let mut service = TodoService::new(repo);

        service.add_task("Valid Task".to_string());

        let tasks = service.get_tasks();
        assert_eq!(tasks.len(), 1, "Service should add task with valid name");
        assert_eq!(tasks[0].name, "Valid Task");
    }

    #[test]
    fn should_ignore_requests_to_add_task_with_empty_name() {
        let repo = InMemoryTaskRepository::new();
        let mut service = TodoService::new(repo);

        service.add_task("".to_string());

        let tasks = service.get_tasks();
        assert_eq!(
            tasks.len(),
            0,
            "Service should not add task with empty name"
        );
    }

    #[test]
    fn should_forward_removal_and_toggle_requests_to_repository() {
        let repo = InMemoryTaskRepository::new();
        let mut service = TodoService::new(repo);
        service.add_task("Task 1".to_string());

        let result = service.toggle_task(1);
        assert!(result.is_ok());
        assert!(
            service.get_tasks()[0].done,
            "Toggle should be forwarded and applied"
        );

        let result = service.remove_task(1);
        assert!(result.is_ok());
        assert_eq!(
            service.get_tasks().len(),
            0,
            "Removal should be forwarded and applied"
        );
    }
}
