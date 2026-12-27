use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::style::Stylize;
use ratatui::widgets::Block;
use ratatui::widgets::Padding;
use ratatui::widgets::Row;
use ratatui::widgets::Table;
use ratatui::widgets::TableState;
use transmission_rpc::types::Peer;

use crate::config::Theme;
use crate::util::readble_speed;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Column {
    Address,
    Client,
    Download,
    Upload,
}

impl Column {
    fn header(self) -> &'static str {
        match self {
            Column::Address => "Address",
            Column::Client => "Client",
            Column::Download => "Download Speed",
            Column::Upload => "Upload Speed",
        }
    }

    fn width(self) -> Constraint {
        match self {
            Column::Address => Constraint::Fill(1),
            Column::Client => Constraint::Fill(1),
            Column::Download => Constraint::Length(14),
            Column::Upload => Constraint::Length(12),
        }
    }
}

pub struct PeersTable {
    pub peers: Vec<Peer>,
    state: TableState,
}

impl PeersTable {
    pub fn new() -> Self {
        Self {
            peers: vec![],
            state: TableState::default(),
        }
    }

    fn columns_for_width(width: u16) -> Vec<Column> {
        let width = width.saturating_sub(2);
        if width >= 68 {
            vec![
                Column::Address,
                Column::Client,
                Column::Download,
                Column::Upload,
            ]
        } else if width >= 48 {
            vec![Column::Address, Column::Client, Column::Download]
        } else if width >= 32 {
            vec![Column::Address, Column::Download]
        } else {
            vec![Column::Address]
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let columns = Self::columns_for_width(area.width);
        let header = Row::new(columns.iter().map(|c| c.header())).style(Style::new().bold());

        let rows: Vec<Row> = self
            .peers
            .iter()
            .map(|peer| {
                let cells: Vec<String> = columns
                    .iter()
                    .map(|column| match column {
                        Column::Address => peer.address.to_string(),
                        Column::Client => peer.client_name.clone(),
                        Column::Download => readble_speed(peer.rate_to_client as i64),
                        Column::Upload => readble_speed(peer.rate_to_peer as i64),
                    })
                    .collect();
                Row::new(cells)
            })
            .collect();
        let widths: Vec<Constraint> = columns.iter().map(|c| c.width()).collect();

        let block = Block::default().padding(Padding::new(1, 1, 0, 0));
        let table = Table::new(rows, widths)
            .header(header)
            .column_spacing(2)
            .block(block)
            .style(Theme::color(&theme.general.foreground))
            .row_highlight_style(
                Style::default()
                    .fg(Theme::color(&theme.table.row_highlight_fg))
                    .bg(Theme::color(&theme.table.row_highlight_bg))
                    .add_modifier(ratatui::style::Modifier::BOLD),
            );

        frame.render_stateful_widget(table, area, &mut self.state);
    }
}
