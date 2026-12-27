use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Gauge, Padding, Paragraph, Row, Table, Wrap};
use transmission_rpc::types::{Torrent, TorrentStatus};

use crate::config::Theme;
use crate::util::{readabl_eta, readable_size, readable_time, readble_speed, status_to_string};

#[derive(Copy, Clone, PartialEq, Eq)]
enum Section {
    Name,
    Status,
    Spacer,
    Gauge,
    Bytes,
    Cards,
    Rows,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum CardMode {
    Bordered,
    Compact,
    Hidden,
}

pub struct Details {
    pub torrent: Option<Torrent>,
}

impl Details {
    pub fn new() -> Self {
        Self { torrent: None }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let bg = Theme::color(&theme.general.background);
        let fg = Theme::color(&theme.general.foreground);
        let muted = Theme::color(&theme.details.muted_fg);
        let accent = Theme::color(&theme.details.accent_fg);
        let card_bg = Theme::color(&theme.details.card_bg);
        let border_c = Theme::color(&theme.details.border_color);
        let filled = Theme::color(&theme.progress_bar.filled);
        let empty_c = Theme::color(&theme.progress_bar.empty);

        let base_style = Style::default().fg(fg).bg(bg);
        let muted_style = Style::default().fg(muted).bg(bg);
        let border_style = Style::default().fg(border_c).bg(bg);

        let vertical_padding = if area.height >= 14 { 1 } else { 0 };
        let outer_block = Block::default()
            .borders(Borders::ALL)
            .title(Span::styled(" Torrent Details ", border_style))
            .border_style(border_style)
            .padding(Padding::new(1, 1, vertical_padding, vertical_padding));

        let Some(torrent) = &self.torrent else {
            let p =
                Paragraph::new(Span::styled("No torrent selected", muted_style)).block(outer_block);
            frame.render_widget(p, area);
            return;
        };

        let inner = outer_block.inner(area);
        frame.render_widget(outer_block, area);
        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let name = torrent.name.clone().unwrap_or_default();
        let total_size_bytes = torrent.total_size.unwrap_or(0) as u64;
        let downloaded_bytes = torrent.downloaded_ever.unwrap_or(0);
        let total_size = readable_size(total_size_bytes);
        let downloaded = readable_size(downloaded_bytes);
        let uploaded = readable_size(torrent.uploaded_ever.unwrap_or(0) as u64);
        let status = status_to_string(torrent.status.unwrap());
        let progress = torrent.percent_done.unwrap_or(0.0).clamp(0.0, 1.0) as f64;
        let down_speed = readble_speed(torrent.rate_download.unwrap_or(0));
        let up_speed = readble_speed(torrent.rate_upload.unwrap_or(0));
        let eta = readabl_eta(torrent.eta.unwrap_or(-1));
        let peers = torrent.peers_connected.unwrap_or(0).to_string();
        let seed_time = readable_time(torrent.seconds_seeding.unwrap_or(0));
        let remaining = readable_size(total_size_bytes.saturating_sub(downloaded_bytes));

        // status dot color: accent while downloading, success when seeding
        let status_str = torrent.status.unwrap();
        let dot_color = if status_str == TorrentStatus::Seeding {
            // seeding
            Theme::color(&theme.details.success_fg)
        } else {
            accent
        };

        let name_chars = name.chars().count();
        let mut name_lines = name_chars.div_ceil(inner.width as usize).clamp(1, 2) as u16;
        if inner.height < 10 {
            name_lines = 1;
        }

        if inner.height < name_lines + 3 {
            if inner.height < 4 {
                let summary = vec![
                    Line::from(Span::styled(
                        name.clone(),
                        Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
                    )),
                    Line::from(vec![
                        Span::styled("● ", Style::default().fg(dot_color).bg(bg)),
                        Span::styled(
                            format!("{status}  "),
                            Style::default()
                                .fg(dot_color)
                                .bg(bg)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!("{:.1}%  {down_speed}", progress * 100.0),
                            muted_style,
                        ),
                    ]),
                ];
                frame.render_widget(Paragraph::new(summary), inner);
                return;
            }
            name_lines = 1;
        }

        let (fourth_label, fourth_short, fourth_value) = if status_str == TorrentStatus::Downloading
        {
            ("time remaining", "ETA", eta.as_str())
        } else {
            ("Seed time", "Seed", seed_time.as_str())
        };
        let cards: [(&str, &str, &str); 4] = [
            ("↓ Download", "↓", down_speed.as_str()),
            ("↑ Upload", "↑", up_speed.as_str()),
            ("Uploaded", "Up", uploaded.as_str()),
            (fourth_label, fourth_short, fourth_value),
        ];

        let card_cols: usize = if inner.width >= 72 {
            4
        } else if inner.width >= 30 {
            2
        } else {
            1
        };
        let card_rows = 4usize.div_ceil(card_cols) as u16;
        let rows_two_col = inner.width >= 52;
        let rows_height: u16 = if rows_two_col { 2 } else { 4 };

        let base_height = name_lines + 3; // filename, status, gauge, bytes
        let remaining_height = inner.height.saturating_sub(base_height);
        let bordered_cards_height = card_rows * 3;
        let compact_cards_height = card_rows;

        let (card_mode, show_rows, cards_height) =
            if remaining_height >= bordered_cards_height + rows_height {
                (CardMode::Bordered, true, bordered_cards_height)
            } else if remaining_height >= compact_cards_height + rows_height {
                (CardMode::Compact, true, compact_cards_height)
            } else if remaining_height >= rows_height {
                (CardMode::Hidden, true, 0)
            } else if remaining_height >= compact_cards_height {
                (CardMode::Compact, false, compact_cards_height)
            } else {
                (CardMode::Hidden, false, 0)
            };

        let show_cards = card_mode != CardMode::Hidden;
        let used_height = base_height + cards_height + if show_rows { rows_height } else { 0 };
        let max_spacers =
            1 + u16::from(show_cards || show_rows) + u16::from(show_cards && show_rows);
        let use_spacers = used_height + max_spacers <= inner.height;

        let mut sections = vec![Section::Name, Section::Status];
        if use_spacers {
            sections.push(Section::Spacer);
        }
        sections.push(Section::Gauge);
        sections.push(Section::Bytes);
        if show_cards {
            if use_spacers {
                sections.push(Section::Spacer);
            }
            sections.push(Section::Cards);
        }
        if show_rows {
            if use_spacers {
                sections.push(Section::Spacer);
            }
            sections.push(Section::Rows);
        }

        let constraints: Vec<Constraint> = sections
            .iter()
            .map(|section| {
                let height = match section {
                    Section::Name => name_lines,
                    Section::Status | Section::Spacer | Section::Gauge | Section::Bytes => 1,
                    Section::Cards => cards_height,
                    Section::Rows => rows_height,
                };
                Constraint::Length(height)
            })
            .collect();

        let rects = Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(inner);

        for (section, rect) in sections.iter().zip(rects.iter()) {
            match section {
                Section::Name => {
                    frame.render_widget(
                        Paragraph::new(name.as_str())
                            .style(Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD))
                            .wrap(Wrap { trim: true }),
                        *rect,
                    );
                }
                Section::Status => {
                    let peers_text = format!("{peers} peers connected");
                    let full_len = 2 + status.chars().count() + 2 + peers_text.chars().count();
                    let mut spans = vec![
                        Span::styled("● ", Style::default().fg(dot_color).bg(bg)),
                        Span::styled(
                            status.clone(),
                            Style::default()
                                .fg(dot_color)
                                .bg(bg)
                                .add_modifier(Modifier::BOLD),
                        ),
                    ];
                    if inner.width as usize >= full_len {
                        spans.push(Span::styled(format!("  {peers_text}"), muted_style));
                    }
                    frame.render_widget(Paragraph::new(Line::from(spans)), *rect);
                }
                Section::Spacer => {}
                Section::Gauge => {
                    frame.render_widget(
                        Gauge::default()
                            .gauge_style(Style::default().fg(filled).bg(empty_c))
                            .ratio(progress)
                            .label(format!("{:.1}%", progress * 100.0))
                            .use_unicode(true),
                        *rect,
                    );
                }
                Section::Bytes => {
                    let detail = format!("  of {total_size} downloaded");
                    let line = if inner.width as usize
                        >= downloaded.chars().count() + detail.chars().count()
                    {
                        Line::from(vec![
                            Span::styled(
                                downloaded.clone(),
                                Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(detail, muted_style),
                        ])
                    } else {
                        Line::from(vec![
                            Span::styled(
                                downloaded.clone(),
                                Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(format!(" / {total_size}"), muted_style),
                        ])
                    };
                    frame.render_widget(Paragraph::new(line), *rect);
                }
                Section::Cards => match card_mode {
                    CardMode::Bordered => {
                        let row_rects = Layout::default()
                            .direction(Direction::Vertical)
                            .constraints(vec![Constraint::Length(3); card_rows as usize])
                            .split(*rect);
                        for (row_idx, row_rect) in row_rects.iter().enumerate() {
                            let col_rects = Layout::default()
                                .direction(Direction::Horizontal)
                                .constraints(vec![Constraint::Fill(1); card_cols])
                                .split(*row_rect);
                            for (col_idx, col_rect) in col_rects.iter().enumerate() {
                                let idx = row_idx * card_cols + col_idx;
                                let Some(&(label, _, value)) = cards.get(idx) else {
                                    continue;
                                };
                                let title = if col_rect.width as usize >= label.chars().count() + 4
                                {
                                    format!(" {label} ")
                                } else {
                                    label.to_string()
                                };
                                let card_block = Block::default()
                                    .borders(Borders::ALL)
                                    .border_style(Style::default().fg(border_c).bg(card_bg))
                                    .title(Span::styled(
                                        title,
                                        Style::default().fg(muted).bg(card_bg),
                                    ))
                                    .style(Style::default().bg(card_bg));

                                let card_inner = card_block.inner(*col_rect);
                                frame.render_widget(card_block, *col_rect);
                                frame.render_widget(
                                    Paragraph::new(Span::styled(
                                        value,
                                        Style::default()
                                            .fg(accent)
                                            .bg(card_bg)
                                            .add_modifier(Modifier::BOLD),
                                    )),
                                    card_inner,
                                );
                            }
                        }
                    }
                    CardMode::Compact => {
                        let row_rects = Layout::default()
                            .direction(Direction::Vertical)
                            .constraints(vec![Constraint::Length(1); card_rows as usize])
                            .split(*rect);
                        for (row_idx, row_rect) in row_rects.iter().enumerate() {
                            let col_rects = Layout::default()
                                .direction(Direction::Horizontal)
                                .constraints(vec![Constraint::Fill(1); card_cols])
                                .split(*row_rect);
                            for (col_idx, col_rect) in col_rects.iter().enumerate() {
                                let idx = row_idx * card_cols + col_idx;
                                let Some(&(label, short_label, value)) = cards.get(idx) else {
                                    continue;
                                };
                                let cell_width = col_rect.width as usize;
                                let use_full_label =
                                    cell_width >= label.chars().count() + value.chars().count() + 2;
                                let shown_label = if use_full_label { label } else { short_label };
                                let line = Line::from(vec![
                                    Span::styled(format!("{shown_label}: "), muted_style),
                                    Span::styled(
                                        value,
                                        Style::default()
                                            .fg(accent)
                                            .bg(bg)
                                            .add_modifier(Modifier::BOLD),
                                    ),
                                ]);
                                frame.render_widget(Paragraph::new(line), *col_rect);
                            }
                        }
                    }
                    CardMode::Hidden => {}
                },
                Section::Rows => {
                    let label_width = if rows_two_col {
                        (inner.width / 2).saturating_sub(12).clamp(8, 16)
                    } else {
                        inner.width.saturating_sub(14).clamp(8, 16)
                    };
                    let col_w = [Constraint::Length(label_width), Constraint::Fill(1)];
                    let val_style = Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD);

                    let left_rows = vec![
                        Row::new(vec![
                            Cell::from(Span::styled("Total size", muted_style)),
                            Cell::from(Span::styled(total_size.clone(), val_style)),
                        ]),
                        Row::new(vec![
                            Cell::from(Span::styled("Downloaded", muted_style)),
                            Cell::from(Span::styled(downloaded.clone(), val_style)),
                        ]),
                    ];

                    let right_rows = vec![
                        Row::new(vec![
                            Cell::from(Span::styled("Connected peers", muted_style)),
                            Cell::from(Span::styled(peers.clone(), val_style)),
                        ]),
                        Row::new(vec![
                            Cell::from(Span::styled("Remaining", muted_style)),
                            Cell::from(Span::styled(remaining.clone(), val_style)),
                        ]),
                    ];

                    if rows_two_col {
                        let detail_cols = Layout::default()
                            .direction(Direction::Horizontal)
                            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                            .split(*rect);
                        frame.render_widget(
                            Table::new(left_rows, col_w).style(base_style),
                            detail_cols[0],
                        );
                        frame.render_widget(
                            Table::new(right_rows, col_w).style(base_style),
                            detail_cols[1],
                        );
                    } else {
                        let all_rows: Vec<Row> = left_rows.into_iter().chain(right_rows).collect();
                        frame.render_widget(Table::new(all_rows, col_w).style(base_style), *rect);
                    }
                }
            }
        }
    }
}
