use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::Block;
use ratatui::widgets::Padding;
use ratatui::widgets::{Cell, Row, Table, TableState};
use transmission_rpc::types::TorrentSetArgs;
use transmission_rpc::types::{File, Priority};

use crate::config::Theme;
use crate::util::readable_size;

const MAX_BAR_WIDTH: usize = 20;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Column {
    Checkbox,
    Name,
    Size,
    Progress,
    Priority,
}

impl Column {
    fn header(self) -> &'static str {
        match self {
            Column::Checkbox => "  ",
            Column::Name => "Name",
            Column::Size => "Size",
            Column::Progress => "Progress",
            Column::Priority => "Priority",
        }
    }
}

pub struct FilesTable {
    pub files: Vec<File>,
    pub priorities: Vec<Priority>,
    pub wanted: Vec<bool>,
    state: TableState,
}

impl FilesTable {
    pub fn new() -> Self {
        Self {
            files: vec![],
            priorities: vec![],
            wanted: vec![],
            state: TableState::default(),
        }
    }

    // ── Navigation ────────────────────────────────────────────────────────────

    pub fn select_next(&mut self) {
        if self.files.is_empty() {
            return;
        }
        match self.state.selected() {
            Some(n) if n >= self.files.len() - 1 => self.state.select(Some(0)),
            _ => self.state.select_next(),
        }
    }

    pub fn select_prev(&mut self) {
        if self.files.is_empty() {
            return;
        }
        match self.state.selected() {
            Some(0) => self.state.select(Some(self.files.len() - 1)),
            _ => self.state.select_previous(),
        }
    }

    pub fn select_first(&mut self) {
        if !self.files.is_empty() {
            self.state.select(Some(0));
        }
    }

    pub fn select_last(&mut self) {
        if !self.files.is_empty() {
            self.state.select(Some(self.files.len() - 1));
        }
    }

    // ── Actions ───────────────────────────────────────────────────────────────

    pub fn toggle_wanted(&mut self) -> Option<TorrentSetArgs> {
        if let Some(i) = self.state.selected()
            && let Some(w) = self.wanted.get(i)
        {
            let tsa = TorrentSetArgs::new();
            if *w {
                return Some(tsa.files_unwanted(vec![i]));
            } else {
                return Some(tsa.files_wanted(vec![i]));
            }
        }
        None
    }

    pub fn cycle_priority(&mut self) -> Option<TorrentSetArgs> {
        if let Some(i) = self.state.selected()
            && let Some(p) = self.priorities.get_mut(i)
        {
            let tsa = TorrentSetArgs::new();
            let tsa = match p {
                Priority::Low => tsa.priority_normal(vec![i]),
                Priority::Normal => tsa.priority_high(vec![i]),
                Priority::High => tsa.priority_low(vec![i]),
            };
            return Some(tsa);
        }
        None
    }

    // ── Key handler ───────────────────────────────────────────────────────────

    pub fn handler(&mut self, key: KeyEvent) -> Option<TorrentSetArgs> {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.select_next();
                None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.select_prev();
                None
            }
            KeyCode::Home | KeyCode::Char('g') => {
                self.select_first();
                None
            }
            KeyCode::End | KeyCode::Char('G') => {
                self.select_last();
                None
            }
            KeyCode::Char(' ') => self.toggle_wanted(),
            KeyCode::Char('p') => self.cycle_priority(),
            _ => None,
        }
    }

    // ── Render ────────────────────────────────────────────────────────────────

    /// Returns the columns that fit into `width` and the width of the progress bar.
    fn columns_for_width(width: u16) -> (Vec<Column>, usize) {
        let inner = width.saturating_sub(2);
        if inner >= 61 {
            (
                vec![
                    Column::Checkbox,
                    Column::Name,
                    Column::Size,
                    Column::Progress,
                    Column::Priority,
                ],
                MAX_BAR_WIDTH,
            )
        } else if inner >= 34 {
            let bar_width = (inner as usize).saturating_sub(29).clamp(8, MAX_BAR_WIDTH);
            (
                vec![
                    Column::Checkbox,
                    Column::Name,
                    Column::Size,
                    Column::Progress,
                ],
                bar_width,
            )
        } else if inner >= 26 {
            (vec![Column::Checkbox, Column::Name, Column::Size], 0)
        } else if inner >= 10 {
            (vec![Column::Checkbox, Column::Name], 0)
        } else {
            (vec![Column::Name], 0)
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let (columns, bar_width) = Self::columns_for_width(area.width);
        let header = Row::new(columns.iter().map(|c| c.header())).style(Style::new().bold());
        let selected_bg = Theme::color(&theme.table.row_highlight_bg);
        let selected_fg = Theme::color(&theme.table.row_highlight_fg);
        let selected = self.state.selected();

        let rows: Vec<Row> = self
            .files
            .iter()
            .enumerate()
            .map(|(i, file)| {
                let wanted = self.wanted.get(i).copied().unwrap_or(true);
                let checkbox = if wanted { "" } else { "" };
                let size = readable_size(file.length as u64);
                let priority = self
                    .priorities
                    .get(i)
                    .map(|p| match p {
                        Priority::Low => "Low",
                        Priority::Normal => "Normal",
                        Priority::High => "High",
                    })
                    .unwrap_or("N/A");
                let name = file
                    .name
                    .split_terminator('/')
                    .next_back()
                    .unwrap_or(&file.name)
                    .to_string();

                let cells: Vec<Cell> = columns
                    .iter()
                    .map(|column| {
                        let cell = match column {
                            Column::Checkbox => Cell::from(checkbox),
                            Column::Name => Cell::from(name.clone()),
                            Column::Size => Cell::from(size.clone()),
                            Column::Progress => Cell::from(progress_bar(
                                file.bytes_completed as u64,
                                file.length as u64,
                                bar_width,
                                Theme::color(&theme.progress_bar.filled),
                                Theme::color(&theme.progress_bar.empty),
                            )),
                            Column::Priority => Cell::from(priority),
                        };

                        // The progress bar carries its own background colors.
                        match column {
                            Column::Progress => cell,
                            _ if selected == Some(i) => cell.bg(selected_bg).fg(selected_fg),
                            _ => cell,
                        }
                    })
                    .collect();

                let row = Row::new(cells);

                if wanted {
                    row
                } else {
                    row.style(Style::default().dim())
                }
            })
            .collect();

        let widths: Vec<Constraint> = columns
            .iter()
            .map(|column| match column {
                Column::Checkbox => Constraint::Length(3),
                Column::Name => Constraint::Fill(1),
                Column::Size => Constraint::Length(10),
                Column::Progress => Constraint::Length(bar_width as u16),
                Column::Priority => Constraint::Length(8),
            })
            .collect();

        let block = Block::default().padding(Padding::new(1, 1, 0, 0));
        let table = Table::new(rows, widths)
            .header(header)
            .column_spacing(0)
            .block(block)
            .style(Theme::color(&theme.general.foreground));

        frame.render_stateful_widget(table, area, &mut self.state);
    }
}

// ── Progress bar ──────────────────────────────────────────────────────────────
//
// Returns a `Line` made of two `Span`s:
//
//   [  filled bg  |  label chars  |  empty bg  ]
//
// The label (e.g. " 57%") is centered across the full bar width.
// Characters that fall inside the filled region get the filled background;
// characters that fall inside the empty region get the empty background.
// This means the label text itself "bleeds through" the color boundary —
// exactly like ratatui's own Gauge widget.
//
// Visual example (width = 20, 57%):
//   ████████████ 57%░░░░░   (blue bg left, dark bg right)

fn progress_bar(
    completed: u64,
    total: u64,
    width: usize,
    filled_bg: Color,
    empty_bg: Color,
) -> Line<'static> {
    let width = width.max(1);
    let pct = if total > 0 {
        ((completed as f64 / total as f64) * 100.0).round() as usize
    } else {
        0
    }
    .min(100);

    let filled_chars = pct * width / 100;

    // Center the label inside the bar.
    let label = format!("{pct}%");
    // Full-width string: spaces + label + spaces, exactly `width` chars.
    let bar_text: String = format!("{:^width$}", label, width = width);

    let filled_style = Style::reset().fg(Color::White).bg(filled_bg);
    let empty_style = Style::reset().fg(Color::DarkGray).bg(empty_bg);

    if filled_chars == 0 {
        // Entirely empty.
        Line::from(Span::styled(bar_text, empty_style))
    } else if filled_chars >= width {
        // Entirely filled.
        Line::from(Span::styled(bar_text, filled_style))
    } else {
        // Split: first `filled_chars` chars use filled_style, the rest empty_style.
        let filled_str: String = bar_text.chars().take(filled_chars).collect();
        let empty_str: String = bar_text.chars().skip(filled_chars).collect();
        Line::from(vec![
            Span::styled(filled_str, filled_style),
            Span::styled(empty_str, empty_style),
        ])
    }
}
