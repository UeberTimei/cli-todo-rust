use crate::action::AppAction;
use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent};

pub trait EventHandler {
    fn handle_input(&mut self, key: KeyEvent) -> bool;
}

impl EventHandler for App {
    fn handle_input(&mut self, key: KeyEvent) -> bool {
        match self.input_mode {
            InputMode::Normal => handle_normal_mode(self, key.code),
            InputMode::Editing => {
                handle_editing_mode(self, key.code);
                false
            }
        }
    }
}

fn handle_normal_mode(app: &mut App, key_code: KeyCode) -> bool {
    let action = match AppAction::try_from(key_code) {
        Ok(action) => action,
        Err(_) => return false,
    };

    match action {
        AppAction::AddTask => enter_editing_mode(app),
        AppAction::RemoveTask => remove_selected_task(app),
        AppAction::ToggleTask => toggle_selected_task(app),
        AppAction::MoveUp => app.previous(),
        AppAction::MoveDown => app.next(),
        AppAction::Quit => return true,
    }
    false
}

fn handle_editing_mode(app: &mut App, key_code: KeyCode) {
    match key_code {
        KeyCode::Enter => finish_editing(app),
        KeyCode::Char(c) => input_char(app, c),
        KeyCode::Backspace => backspace(app),
        KeyCode::Esc => cancel_editing(app),
        _ => {}
    }
}

fn enter_editing_mode(app: &mut App) {
    app.input_mode = InputMode::Editing;
}

fn remove_selected_task(app: &mut App) {
    let Some(idx) = app.list_state.selected() else {
        return;
    };
    let tasks_len = app.service.get_tasks().len();
    if tasks_len == 0 {
        return;
    }

    let _ = app.service.remove_task(idx + 1);
    let new_len = tasks_len - 1;

    if new_len == 0 {
        app.list_state.select(None);
    } else if idx >= new_len {
        app.list_state.select(Some(new_len - 1));
    }
}

fn toggle_selected_task(app: &mut App) {
    if let Some(idx) = app.list_state.selected() {
        let _ = app.service.toggle_task(idx + 1);
    }
}

fn finish_editing(app: &mut App) {
    let name = app.input.trim().to_string();
    if !name.is_empty() {
        app.service.add_task(name);
        let tasks_len = app.service.get_tasks().len();
        app.list_state.select(Some(tasks_len - 1));
    }
    app.input.clear();
    app.input_mode = InputMode::Normal;
}

fn input_char(app: &mut App, c: char) {
    app.input.push(c);
}

fn backspace(app: &mut App) {
    app.input.pop();
}

fn cancel_editing(app: &mut App) {
    app.input.clear();
    app.input_mode = InputMode::Normal;
}
