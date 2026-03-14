use std::io;
use crate::application::service::TodoService;
use crate::domain::repository::TaskRepository;

pub fn handle_add_task<R: TaskRepository>(service: &mut TodoService<R>) -> io::Result<()> {
    println!("\nEnter task name:");
    let mut name = String::new();
    io::stdin().read_line(&mut name)?;
    let name = name.trim().to_string();
    service.add_task(name);
    Ok(())
}

pub fn handle_remove_task<R: TaskRepository>(service: &mut TodoService<R>) -> io::Result<()> {
    if service.get_tasks().is_empty() {
        return Ok(());
    }
    println!("\nEnter index number to remove:");
    let mut idx_str = String::new();
    io::stdin().read_line(&mut idx_str)?;
    if let Ok(idx) = idx_str.trim().parse::<usize>() {
        let _ = service.remove_task(idx);
    }
    Ok(())
}

pub fn handle_toggle_task<R: TaskRepository>(service: &mut TodoService<R>) -> io::Result<()> {
    if service.get_tasks().is_empty() {
        return Ok(());
    }
    println!("\nEnter index number to toggle status:");
    let mut idx_str = String::new();
    io::stdin().read_line(&mut idx_str)?;
    if let Ok(idx) = idx_str.trim().parse::<usize>() {
        let _ = service.toggle_task(idx);
    }
    Ok(())
}
