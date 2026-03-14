pub struct Task {
    pub name: String,
    pub done: bool,
}

impl Task {
    pub fn new(name: String) -> Self {
        Self { name, done: false }
    }

    pub fn toggle_status(&mut self) {
        self.done = !self.done;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_initialize_task_as_not_done() {
        let task = Task::new("Test Task".to_string());
        assert_eq!(task.name, "Test Task");
        assert!(!task.done, "Task should be initialized as not done");
    }

    #[test]
    fn should_toggle_task_status() {
        let mut task = Task::new("Test Task".to_string());
        
        task.toggle_status();
        assert!(task.done, "Task status should be toggled to done");

        task.toggle_status();
        assert!(!task.done, "Task status should be toggled back to not done");
    }
}
