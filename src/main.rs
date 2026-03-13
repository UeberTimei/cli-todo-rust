use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
    ExecutableCommand,
};
use std::io::{self, Write};

struct Task {
    name: String,
    done: bool,
}

fn main() -> io::Result<()> {
    let mut tasks: Vec<Task> = Vec::new();
    let mut stdout = io::stdout();

    loop {
        stdout.execute(Clear(ClearType::All))?;
        print!("{}[1;1H", 27 as char);
        stdout.flush()?;

        if tasks.is_empty() {
            println!("No tasks");
        } else {
            for (i, task) in tasks.iter().enumerate() {
                let status = if task.done { "Done" } else { "-" };
                println!("{}. {} | {}", i + 1, task.name, status);
            }
        }
        println!("\n----------------------------------------------------------------");
        println!("n - new task | r - remove task | d - mark done/undone | q - quit");
        stdout.flush()?;

        enable_raw_mode()?;
        let key_event = loop {
            if let Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    break key;
                }
            }
        };
        disable_raw_mode()?;

        match key_event.code {
            KeyCode::Char('n') => {
                println!("\nEnter task name:");
                let mut name = String::new();
                io::stdin().read_line(&mut name)?;
                let name = name.trim().to_string();
                if !name.is_empty() {
                    tasks.push(Task { name, done: false });
                }
            }
            KeyCode::Char('r') => {
                if tasks.is_empty() {
                    continue;
                }
                println!("\nEnter index number to remove:");
                let mut idx_str = String::new();
                io::stdin().read_line(&mut idx_str)?;
                if let Ok(idx) = idx_str.trim().parse::<usize>() {
                    if idx > 0 && idx <= tasks.len() {
                        tasks.remove(idx - 1);
                    }
                }
            }
            // Logic for 'd' (toggle) and 'q' (quit) remains as useful additions
            KeyCode::Char('d') => {
                if tasks.is_empty() {
                    continue;
                }
                println!("\nEnter index number to toggle status:");
                let mut idx_str = String::new();
                io::stdin().read_line(&mut idx_str)?;
                if let Ok(idx) = idx_str.trim().parse::<usize>() {
                    if idx > 0 && idx <= tasks.len() {
                        tasks[idx - 1].done = !tasks[idx - 1].done;
                    }
                }
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                break;
            }
            _ => {}
        }
    }

    Ok(())
}
