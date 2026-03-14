mod action;
mod app;
mod application;
mod domain;
mod handlers;
mod infrastructure;
mod ui;

use crate::app::App;
use crate::handlers::EventHandler;
use crate::ui::render;
use crossterm::{
    ExecutableCommand,
    event::{self, Event},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::init();

    loop {
        terminal.draw(|f| render(f, &mut app))?;

        let Event::Key(key) = event::read()? else {
            continue;
        };

        if key.kind != event::KeyEventKind::Press {
            continue;
        }

        if app.handle_input(key) {
            break;
        }
    }

    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
