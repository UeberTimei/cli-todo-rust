use super::task::Task;

pub trait TaskRepository {
    fn add(&mut self, task: Task);
    fn remove(&mut self, index: usize) -> Result<(), String>;
    fn get_all(&self) -> Vec<&Task>;
    fn toggle_status(&mut self, index: usize) -> Result<(), String>;
}
