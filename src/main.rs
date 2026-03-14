mod application;
mod domain;
mod infrastructure;
mod handlers;
mod ui;
mod action;
mod app;

use crate::handlers::{handle_add_task, handle_remove_task, handle_toggle_task};
use crate::ui::{clear_screen, draw_tasks, draw_footer, get_instant_input};
use crate::action::AppAction;
use crate::app::App;
use std::io;

fn main() -> io::Result<()> {
    let mut app = App::init();

    loop {
        let tasks = app.service.get_tasks();

        clear_screen(&mut app.stdout)?;
        draw_tasks(&mut app.stdout, &tasks)?;
        draw_footer(&mut app.stdout)?;

        let key_event = get_instant_input()?;

        if let Ok(action) = AppAction::try_from(key_event.code) {
            match action {
                AppAction::AddTask => handle_add_task(&mut app.service)?,
                AppAction::RemoveTask => handle_remove_task(&mut app.service)?,
                AppAction::ToggleTask => handle_toggle_task(&mut app.service)?,
                AppAction::Quit => break,
            }
        }
    }

    Ok(())
}
