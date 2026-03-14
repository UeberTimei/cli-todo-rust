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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_store_and_retrieve_tasks() {
        let mut repo = InMemoryTaskRepository::new();
        repo.add(Task::new("Task 1".to_string()));
        repo.add(Task::new("Task 2".to_string()));

        let tasks = repo.get_all();
        assert_eq!(tasks.len(), 2, "Repository should contain two tasks");
        assert_eq!(tasks[0].name, "Task 1");
        assert_eq!(tasks[1].name, "Task 2");
    }

    #[test]
    fn should_remove_task_by_1_based_index() {
        let mut repo = InMemoryTaskRepository::new();
        repo.add(Task::new("Task 1".to_string()));
        repo.add(Task::new("Task 2".to_string()));

        let result = repo.remove(1);
        assert!(result.is_ok(), "Removal should be successful");

        let tasks = repo.get_all();
        assert_eq!(tasks.len(), 1, "Repository should contain one task after removal");
        assert_eq!(tasks[0].name, "Task 2", "Remaining task should be 'Task 2'");
    }

    #[test]
    fn should_fail_to_remove_task_with_invalid_index() {
        let mut repo = InMemoryTaskRepository::new();
        repo.add(Task::new("Task 1".to_string()));

        let result = repo.remove(2);
        assert!(result.is_err(), "Removal should fail with invalid index");
        assert_eq!(result.err().unwrap(), "Invalid index");

        let result = repo.remove(0);
        assert!(result.is_err(), "Removal should fail with index 0 (1-based)");
    }

    #[test]
    fn should_toggle_task_status_by_index() {
        let mut repo = InMemoryTaskRepository::new();
        repo.add(Task::new("Task 1".to_string()));

        let result = repo.toggle_status(1);
        assert!(result.is_ok(), "Toggle should be successful");

        let tasks = repo.get_all();
        assert!(tasks[0].done, "Task status should be toggled to done");

        repo.toggle_status(1).unwrap();
        let tasks = repo.get_all();
        assert!(!tasks[0].done, "Task status should be toggled back to not done");
    }

    #[test]
    fn should_fail_to_toggle_status_with_invalid_index() {
        let mut repo = InMemoryTaskRepository::new();
        repo.add(Task::new("Task 1".to_string()));

        let result = repo.toggle_status(2);
        assert!(result.is_err(), "Toggle should fail with invalid index");
    }
}
