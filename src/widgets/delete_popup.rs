use ratatui::Frame;
use ratatui::layout::Alignment;
use ratatui::style::Style;
use ratatui::widgets::Block;
use ratatui::widgets::BorderType;
use ratatui::widgets::Borders;
use ratatui::widgets::Clear;
use ratatui::widgets::Paragraph;
use transmission_rpc::types::Id;

use crate::{config::Theme, util::centered_rect_fixed};

pub struct DeletePopup {
    pub id: Id,
    pub name: String,
    pub with_data: bool,
}

impl DeletePopup {
    pub fn new(id: Id, name: String, with_data: bool) -> Self {
        Self {
            id,
            name,
            with_data,
        }
    }

    pub fn render(&mut self, frame: &mut Frame, theme: &Theme) {
        let content_width = "Delete Without Data"
            .chars()
            .count()
            .max("[Y]es    [N]o".chars().count())
            .max(self.name.chars().count());
        let width = (content_width + 4).clamp(36, 80) as u16;
        let area = centered_rect_fixed(width, 7, frame.area());

        frame.render_widget(Clear, area);

        let text = if self.with_data {
            "Delete With Data"
        } else {
            "Delete Without Data"
        };

        let paragraph = Paragraph::new(format!("\n\n{}\n\n[Y]es    [N]o", text))
            .alignment(Alignment::Center)
            .style(Style::default().fg(Theme::color(&theme.general.foreground)))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(self.name.clone())
                    .border_type(BorderType::Rounded),
            );

        frame.render_widget(paragraph, area);
    }
}
