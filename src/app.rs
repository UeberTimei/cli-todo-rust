use std::io;
use crate::application::service::TodoService;
use crate::infrastructure::memory_repository::InMemoryTaskRepository;

pub struct App {
    pub service: TodoService<InMemoryTaskRepository>,
    pub stdout: io::Stdout,
}

impl App {
    pub fn init() -> Self {
        let repository = InMemoryTaskRepository::new();
        let service = TodoService::new(repository);
        let stdout = io::stdout();
        Self { service, stdout }
    }
}
