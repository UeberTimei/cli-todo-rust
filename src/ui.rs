use std::io::{self, Write};
use crate::domain::task::Task;
use crossterm::{
    ExecutableCommand,
    event::{self, Event},
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

pub fn clear_screen(stdout: &mut io::Stdout) -> io::Result<()> {
    stdout.execute(Clear(ClearType::All))?;
    print!("{}[1;1H", 27 as char);
    stdout.flush()
}

pub fn draw_tasks(stdout: &mut io::Stdout, tasks: &[&Task]) -> io::Result<()> {
    if tasks.is_empty() {
        println!("No tasks");
    } else {
        for (i, task) in tasks.iter().enumerate() {
            let status = if task.done { "✅" } else { "-" };
            println!("{}. {} | {}", i + 1, task.name, status);
        }
    }
    stdout.flush()
}

pub fn draw_footer(stdout: &mut io::Stdout) -> io::Result<()> {
    println!("\n----------------------------------------------------------------");
    println!("n - new task | r - remove task | d - mark done/undone | q - quit");
    stdout.flush()
}

pub fn get_instant_input() -> io::Result<event::KeyEvent> {
    enable_raw_mode()?;
    let key_event = loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Press {
                break key;
            }
        }
    };
    disable_raw_mode()?;
    Ok(key_event)
}
