use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::config::Theme;

pub fn render_error(frame: &mut Frame, area: Rect, message: &str, _theme: &Theme) {
    let block = Block::default()
        .title(Span::styled(
            " ✖ Error ",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));

    let body = Paragraph::new(Line::from(vec![
        Span::styled(
            "⚠ ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            message,
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::ITALIC),
        ),
    ]))
    .block(block)
    .alignment(ratatui::layout::Alignment::Center)
    .wrap(ratatui::widgets::Wrap { trim: true });

    frame.render_widget(ratatui::widgets::Clear, area);
    frame.render_widget(body, area);
}
