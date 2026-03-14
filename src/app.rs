use crate::application::service::TodoService;
use crate::infrastructure::memory_repository::InMemoryTaskRepository;
use ratatui::widgets::ListState;

pub enum InputMode {
    Normal,
    Editing,
}

pub struct App {
    pub service: TodoService<InMemoryTaskRepository>,
    pub list_state: ListState,
    pub input: String,
    pub input_mode: InputMode,
}

impl App {
    pub fn init() -> Self {
        let repository = InMemoryTaskRepository::new();
        let service = TodoService::new(repository);
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            service,
            list_state,
            input: String::new(),
            input_mode: InputMode::Normal,
        }
    }

    pub fn next(&mut self) {
        let count = self.service.get_tasks().len();
        if count == 0 {
            return;
        }

        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= count - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        let count = self.service.get_tasks().len();
        if count == 0 {
            return;
        }

        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    count - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }
}
