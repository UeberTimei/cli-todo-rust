use crossterm::event::KeyCode;

pub enum AppAction {
    AddTask,
    RemoveTask,
    ToggleTask,
    Quit,
}

impl TryFrom<KeyCode> for AppAction {
    type Error = ();

    fn try_from(code: KeyCode) -> Result<Self, Self::Error> {
        match code {
            KeyCode::Char('n') => Ok(AppAction::AddTask),
            KeyCode::Char('r') => Ok(AppAction::RemoveTask),
            KeyCode::Char('d') => Ok(AppAction::ToggleTask),
            KeyCode::Char('q') | KeyCode::Esc => Ok(AppAction::Quit),
            _ => Err(()),
        }
    }
}
