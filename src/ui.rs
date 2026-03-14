use crate::app::{App, InputMode};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
};

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)].as_ref())
        .split(f.area());

    let tasks = app.service.get_tasks();
    let items: Vec<ListItem> = tasks
        .iter()
        .map(|task| {
            let status = if task.done { "✅" } else { "-" };
            let style = if task.done {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default()
            };
            ListItem::new(vec![Line::from(vec![
                Span::styled(format!(" {}  ", status), Style::default()),
                Span::styled(task.name.clone(), style),
            ])])
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Tasks "))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    f.render_stateful_widget(list, chunks[0], &mut app.list_state);

    let footer_text = match app.input_mode {
        InputMode::Normal => vec![
            Span::raw(" n: "),
            Span::styled("new", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" | d: "),
            Span::styled("toggle", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" | r: "),
            Span::styled("remove", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" | q: "),
            Span::styled("quit", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" | Arrows: "),
            Span::styled("navigate", Style::default().add_modifier(Modifier::BOLD)),
        ],
        InputMode::Editing => vec![
            Span::raw(" Enter: "),
            Span::styled("save", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" | Esc: "),
            Span::styled("cancel", Style::default().add_modifier(Modifier::BOLD)),
        ],
    };

    let footer =
        Paragraph::new(Line::from(footer_text)).block(Block::default().borders(Borders::ALL));

    f.render_widget(footer, chunks[1]);

    if let InputMode::Editing = app.input_mode {
        let area = centered_rect(60, 20, f.area());
        f.render_widget(Clear, area);
        let input = Paragraph::new(app.input.as_str())
            .style(Style::default().fg(Color::Yellow))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" New Task Name "),
            );
        f.render_widget(input, area);

        f.set_cursor_position((area.x + app.input.len() as u16 + 1, area.y + 1));
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}
