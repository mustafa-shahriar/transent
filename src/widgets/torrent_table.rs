use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui::layout::Direction;
use ratatui::layout::Layout;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::style::Stylize;
use ratatui::widgets::Block;
use ratatui::widgets::Padding;
use ratatui::widgets::Row;
use ratatui::widgets::Scrollbar;
use ratatui::widgets::ScrollbarOrientation;
use ratatui::widgets::ScrollbarState;
use ratatui::widgets::Table;
use ratatui::widgets::TableState;
use transmission_rpc::types::Torrent;

use crate::config::Theme;
use crate::util::readabl_eta;
use crate::util::readble_speed;
use crate::util::status_to_string;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Column {
    Name,
    Status,
    Progress,
    Download,
    Upload,
    Eta,
}

impl Column {
    fn header(self) -> &'static str {
        match self {
            Column::Name => "Name",
            Column::Status => "Status",
            Column::Progress => "Progress",
            Column::Download => "Download Speed",
            Column::Upload => "Upload Speed",
            Column::Eta => "ETA",
        }
    }

    fn width(self) -> Constraint {
        match self {
            Column::Name => Constraint::Fill(1),
            Column::Status => Constraint::Length(16),
            Column::Progress => Constraint::Length(9),
            Column::Download => Constraint::Length(14),
            Column::Upload => Constraint::Length(12),
            Column::Eta => Constraint::Length(8),
        }
    }
}

pub struct TorrentTable {
    pub torrents: Vec<Torrent>,
    pub state: TableState,
    pub scrollbar_state: ScrollbarState,
}

impl TorrentTable {
    pub fn select_next(&mut self) {
        if self.torrents.is_empty() {
            return;
        }
        match self.state.selected() {
            Some(n) if n >= self.torrents.len() - 1 => self.state.select(Some(0)),
            _ => self.state.select_next(),
        }
    }

    pub fn select_prev(&mut self) {
        if self.torrents.is_empty() {
            return;
        }
        match self.state.selected() {
            Some(0) => self.state.select(Some(self.torrents.len() - 1)),
            _ => self.state.select_previous(),
        }
    }

    /// Pick the columns that fit into `width` without squeezing the torrent name.
    /// Less important columns are dropped as the terminal gets narrower.
    fn columns_for_width(width: u16) -> Vec<Column> {
        // Inner width available to columns (block has 1 cell of horizontal padding).
        let width = width.saturating_sub(2);
        if width >= 89 {
            vec![
                Column::Name,
                Column::Status,
                Column::Progress,
                Column::Download,
                Column::Upload,
                Column::Eta,
            ]
        } else if width >= 79 {
            vec![
                Column::Name,
                Column::Status,
                Column::Progress,
                Column::Download,
                Column::Upload,
            ]
        } else if width >= 63 {
            vec![
                Column::Name,
                Column::Status,
                Column::Progress,
                Column::Download,
            ]
        } else if width >= 43 {
            vec![Column::Name, Column::Status, Column::Progress]
        } else if width >= 26 {
            vec![Column::Name, Column::Progress]
        } else {
            vec![Column::Name]
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let container = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(area);
        let columns = Self::columns_for_width(container[0].width);

        let header = Row::new(columns.iter().map(|c| c.header())).style(Style::new().bold());

        let rows: Vec<Row> = self
            .torrents
            .iter()
            .map(|torrent| {
                let status = status_to_string(torrent.status.unwrap());
                let progress = torrent.percent_done.unwrap_or(0.0) * 100.0;
                let down = torrent.rate_download.unwrap_or(0);
                let up = torrent.rate_upload.unwrap_or(0);
                let eta = torrent.eta.unwrap_or(0);

                let cells: Vec<String> = columns
                    .iter()
                    .map(|column| match column {
                        Column::Name => torrent.name.clone().unwrap_or_default(),
                        Column::Status => status.clone(),
                        Column::Progress => format!("{:.1}%", progress),
                        Column::Download => readble_speed(down),
                        Column::Upload => readble_speed(up),
                        Column::Eta => readabl_eta(eta),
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

        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("▲"))
            .end_symbol(Some("▼"));

        self.scrollbar_state = self
            .scrollbar_state
            .content_length(self.torrents.len())
            .position(self.state.selected().unwrap_or(0));

        frame.render_stateful_widget(table, container[0], &mut self.state);
        frame.render_stateful_widget(scrollbar, container[1], &mut self.scrollbar_state);
    }
}
