use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::config::Theme;

pub fn render_loading(frame: &mut Frame, area: Rect, _theme: &Theme) {
    // Simple animated spinner frames (caller is responsible for cycling the index)
    let spinner = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏";
    // Pick a frame based on the current time in milliseconds
    let frame_idx = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_millis()
        / 100) as usize
        % spinner.chars().count();

    let spinner_char = spinner.chars().nth(frame_idx).unwrap_or('…');

    let loading_text = Line::from(vec![
        Span::styled(
            format!("{} ", spinner_char),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "Loading…",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::ITALIC),
        ),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::DarkGray));

    let paragraph = Paragraph::new(loading_text)
        .block(block)
        .alignment(ratatui::layout::Alignment::Center);

    frame.render_widget(paragraph, area);
}
