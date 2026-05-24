use crate::config::Theme;
use crate::widgets::custome_tab::CustomeTabs;
use crate::widgets::delete_popup::DeletePopup;
use crate::widgets::error::render_error;
use crate::widgets::file_picker::FilePicker;
use crate::widgets::files_table::FilesTable;
use crate::widgets::loading::render_loading;
use crate::widgets::magnet::Magnet;
use crate::widgets::peers_table::PeersTable;
use crate::widgets::torrent_actions::TorrentActions;
use crate::widgets::torrent_adder::TorrentAdder;
use crate::widgets::torrent_details::Details;
use crate::widgets::torrent_table::TorrentTable;

use client_core::Status;
use client_core::Torrent;
use client_core::TorrentClient;
use color_eyre::Result;
use crossterm::event;
use crossterm::event::Event;
use crossterm::event::KeyCode;
use crossterm::event::KeyEvent;
use crossterm::event::KeyEventKind;
use crossterm::event::KeyModifiers;
use dirs::home_dir;
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::layout::Constraint::Length;
use ratatui::layout::Constraint::Percentage;
use ratatui::layout::Direction;
use ratatui::layout::Layout;
use ratatui::style::Style;
use ratatui::widgets::Block;
use ratatui::widgets::ScrollbarState;
use ratatui::widgets::TableState;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Pane {
    Top,
    Bottom,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum TopTab {
    All,
    Completed,
    Downloading,
    Seeding,
}

impl fmt::Display for TopTab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TopTab::All => "All",
            TopTab::Completed => "Completed",
            TopTab::Downloading => "Downloading",
            TopTab::Seeding => "Seeding",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for TopTab {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "All" => Ok(TopTab::All),
            "Completed" => Ok(TopTab::Completed),
            "Downloading" => Ok(TopTab::Downloading),
            "Seeding" => Ok(TopTab::Seeding),
            _ => Err(()),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum BottomTab {
    Details,
    Peers,
    Files,
}

impl fmt::Display for BottomTab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BottomTab::Details => "Details",
            BottomTab::Peers => "Peers",
            BottomTab::Files => "Files",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for BottomTab {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Details" => Ok(BottomTab::Details),
            "Peers" => Ok(BottomTab::Peers),
            "Files" => Ok(BottomTab::Files),
            _ => Err(()),
        }
    }
}

pub enum PopUp {
    TorrentAction(TorrentActions),
    DeleteConfirmation(DeletePopup),
    FilePicker,
    TorrentAdder(TorrentAdder),
    AddMagnet(Magnet),
}

pub enum BottomPane {
    DetailsBlock(Details),
    PeersTable(PeersTable),
    FilesTable(FilesTable),
}

pub enum LoadState {
    Loading,
    Error,
    Ready,
}

pub struct App {
    running: bool,

    client: Arc<dyn TorrentClient>,

    active_pane: Pane,

    top_tab: CustomeTabs,
    top_table: TorrentTable,
    top_table_state: LoadState,

    bottom_tab: CustomeTabs,
    bottom_pane: BottomPane,
    bottom_pane_state: LoadState,

    popup: Option<PopUp>,

    file_picker: FilePicker,

    theme: Theme,
}

impl App {
    pub fn new(client: Arc<dyn TorrentClient>, theme: Theme) -> Self {
        App {
            running: true,

            client,

            active_pane: Pane::Top,

            top_tab: CustomeTabs::new(
                vec![
                    TopTab::All.to_string(),
                    TopTab::Completed.to_string(),
                    TopTab::Downloading.to_string(),
                    TopTab::Seeding.to_string(),
                ],
                true,
            ),
            top_table: TorrentTable::new(),
            top_table_state: LoadState::Loading,

            bottom_tab: CustomeTabs::new(
                vec![
                    BottomTab::Details.to_string(),
                    BottomTab::Peers.to_string(),
                    BottomTab::Files.to_string(),
                ],
                false,
            ),
            bottom_pane: BottomPane::DetailsBlock(Details::new(None)),
            bottom_pane_state: LoadState::Loading,

            popup: None,

            file_picker: FilePicker::new(home_dir().unwrap().to_str().unwrap().to_string(), false),

            theme,
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        self.running = true;
        while self.running {
            self.filter_torrents().await;
            self.set_data_bottom_pane().await;
            terminal.draw(|frame| {
                frame.render_widget(
                    Block::default()
                        .style(Style::default().bg(Theme::color(&self.theme.general.background))),
                    frame.area(),
                );
                self.render(frame);
            })?;
            self.handle_crossterm_events().await?;
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints(vec![Length(3), Percentage(47), Length(3), Percentage(47)])
            .split(frame.area());

        self.top_tab.render(frame, chunks[0], &self.theme);
        match &self.top_table_state {
            LoadState::Loading => render_loading(frame, chunks[1], &self.theme),
            LoadState::Error => render_error(frame, chunks[1], "", &self.theme),
            LoadState::Ready => self.top_table.render(frame, chunks[1], &self.theme),
        }

        self.bottom_tab.render(frame, chunks[2], &self.theme);
        match &self.bottom_pane_state {
            LoadState::Loading => render_loading(frame, chunks[3], &self.theme),
            LoadState::Error => render_error(frame, chunks[3], "", &self.theme),
            LoadState::Ready => match &mut self.bottom_pane {
                BottomPane::DetailsBlock(d) => d.render(frame, chunks[3], &self.theme),
                BottomPane::PeersTable(p) => p.render(frame, chunks[3], &self.theme),
                BottomPane::FilesTable(f) => f.render(frame, chunks[3], &self.theme),
            },
        }

        if self.popup.is_none() {
            return;
        }
        match self.popup.as_mut().unwrap() {
            PopUp::TorrentAction(ta) => ta.render(frame, &self.theme),
            PopUp::DeleteConfirmation(dc) => dc.render(frame, &self.theme),
            PopUp::FilePicker => self.file_picker.render(frame, &self.theme),
            PopUp::TorrentAdder(ta) => ta.render(frame, &self.theme),
            PopUp::AddMagnet(am) => am.render(frame, &self.theme),
        }
    }

    async fn handle_crossterm_events(&mut self) -> Result<()> {
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Paste(_) => {}
                Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key).await,
                Event::Mouse(_) => {}
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        Ok(())
    }

    async fn on_key_event(&mut self, key: KeyEvent) {
        if self.popup.is_some() {
            match self.popup.as_ref().unwrap() {
                PopUp::DeleteConfirmation(_) => self.handle_popup_delete(key).await,
                PopUp::TorrentAction(_) => self.handle_actions_menu(key).await,
                PopUp::FilePicker => self.handle_filepicker(key).await,
                PopUp::TorrentAdder(_) => self.handle_torrent_adder(key).await,
                PopUp::AddMagnet(_) => self.handle_magnet_adder(key).await,
            }
            return;
        }
        if key.code == KeyCode::Char('q') {
            self.running = false;
            return;
        }
        if key.code == KeyCode::Char('a') {
            self.popup = Some(PopUp::FilePicker);
            return;
        }
        if key.code == KeyCode::Char('m') {
            self.popup = Some(PopUp::AddMagnet(Magnet::new()));
            return;
        }
        match self.active_pane {
            Pane::Top => self.handle_top_pane(key).await,
            Pane::Bottom => self.handle_bottom_pane(key).await,
        }
    }

    async fn handle_torrent_adder(&mut self, key: KeyEvent) {
        if let Some(PopUp::TorrentAdder(ta)) = self.popup.as_mut() {
            let (close, torrent) = ta.handler(key);

            if let Some(torrent) = torrent
                && let Err(e) = self.client.lock().await.torrent_add(torrent).await
            {
                eprintln!("Failed to add torrent: {:?}", e);
                std::process::exit(1);
            }

            if close {
                self.popup = None;
            }
        }
    }

    async fn handle_magnet_adder(&mut self, key: KeyEvent) {
        if let Some(PopUp::AddMagnet(am)) = self.popup.as_mut() {
            let (close, torrent) = am.handler(key);

            if let Some(torrent) = torrent
                && let Err(e) = self.client.lock().await.torrent_add(torrent).await
            {
                eprintln!("Failed to add torrent: {:?}", e);
                std::process::exit(1);
            }

            if close {
                self.popup = None;
            }
        }
    }

    async fn handle_popup_delete(&mut self, key: KeyEvent) {
        match (key.code, key.modifiers) {
            (KeyCode::Char('y'), _) | (KeyCode::Char('Y'), _) => {
                if let PopUp::DeleteConfirmation(p) = self.popup.as_ref().unwrap() {
                    self.delete_torrent(p.id.clone(), p.with_data).await;
                    self.popup = None;
                }
            }
            (KeyCode::Char('n'), _) | (KeyCode::Char('N'), _) | (KeyCode::Char('q'), _) => {
                self.popup = None
            }
            (KeyCode::Char('['), m) if m.contains(KeyModifiers::CONTROL) => self.popup = None,
            _ => {}
        }
    }

    async fn handle_actions_menu(&mut self, key: KeyEvent) {
        if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
            self.popup = None;
            return;
        }
        if matches!((key.code, key.modifiers), (KeyCode::Char('['), m) if m.contains(KeyModifiers::CONTROL))
        {
            self.popup = None;
            return;
        }

        let action = if let Some(PopUp::TorrentAction(a)) = self.popup.as_mut() {
            match key.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    a.select_next();
                    return;
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    a.select_prev();
                    return;
                }
                KeyCode::Enter => match a.get_selected() {
                    Some(s) => Some((s, a.id.clone())),
                    None => None,
                },
                _ => None,
            }
        } else {
            None
        };

        if let Some((selected, id)) = action {
            match selected {
                "Pause" => self.pause(id).await,
                "Resume" => self.resume(id).await,
                "Delete" => self.delete_torrent(id, false).await,
                "Delete including Data" => self.delete_torrent(id, true).await,
                _ => {}
            }
            self.popup = None;
        }
    }

    async fn handle_filepicker(&mut self, key: KeyEvent) {
        let (close, path) = self.file_picker.handler(key).await;
        if close {
            self.popup = None;
        }
        if let Some(path) = path {
            self.popup = Some(PopUp::TorrentAdder(TorrentAdder::new(path)));
        }
    }

    async fn handle_top_pane(&mut self, key: KeyEvent) {
        match (key.code, key.modifiers.contains(KeyModifiers::CONTROL)) {
            (KeyCode::Char('j'), true) => {
                self.active_pane = Pane::Bottom;
                self.top_tab.is_focused = false;
                self.bottom_tab.is_focused = true;
            }
            (KeyCode::Char('K'), _) => {
                let index = self.top_table.state.selected();
                if index.is_none() {
                    return;
                }
                let t = self.top_table.torrents.get(index.unwrap()).unwrap();
                let id = t.id().unwrap();
                let name = t.name.clone().unwrap();
                let popup = PopUp::TorrentAction(TorrentActions::new(id, name));
                self.popup = Some(popup);
            }
            (KeyCode::Char('D'), _) => {
                let index = self.top_table.state.selected();
                if index.is_none() {
                    return;
                }
                let t = self.top_table.torrents.get(index.unwrap()).unwrap();
                let id = t.id().unwrap();
                let name = t.name.clone().unwrap();
                let popup = PopUp::DeleteConfirmation(DeletePopup::new(id, name, true));
                self.popup = Some(popup);
            }
            (KeyCode::Char('d'), _) => {
                let index = self.top_table.state.selected();
                if index.is_none() {
                    return;
                }
                let t = self.top_table.torrents.get(index.unwrap()).unwrap();
                let id = t.id().unwrap();
                let name = t.name.clone().unwrap();
                let popup = PopUp::DeleteConfirmation(DeletePopup::new(id, name, false));
                self.popup = Some(popup);
            }
            (KeyCode::Char('p'), _) => {
                let index = self.top_table.state.selected();
                if index.is_none() {
                    return;
                }
                let t = self.top_table.torrents.get(index.unwrap()).unwrap();
                let id = t.id().unwrap();
                self.pause(id).await;
            }
            (KeyCode::Char('r'), _) => {
                let index = self.top_table.state.selected();
                if index.is_none() {
                    return;
                }
                let t = self.top_table.torrents.get(index.unwrap()).unwrap();
                let id = t.id().unwrap();
                self.resume(id).await;
            }
            (KeyCode::Char('j'), _) | (KeyCode::Down, _) => {
                self.top_table.select_next();
            }
            (KeyCode::Char('k'), _) | (KeyCode::Up, _) => {
                self.top_table.select_prev();
            }
            (KeyCode::Char('l'), _) | (KeyCode::Right, _) => {
                self.top_tab.select_next();
            }
            (KeyCode::Char('h'), _) | (KeyCode::Left, _) => {
                self.top_tab.select_prev();
            }
            _ => {}
        }
    }

    async fn handle_bottom_pane(&mut self, key: KeyEvent) {
        match (key.code, key.modifiers.contains(KeyModifiers::CONTROL)) {
            (KeyCode::Char('k'), true) => {
                self.active_pane = Pane::Top;
                self.bottom_tab.is_focused = false;
                self.top_tab.is_focused = true;
                return;
            }
            (KeyCode::Char('l'), _) | (KeyCode::Right, _) => {
                self.bottom_tab.select_next();
                return;
            }
            (KeyCode::Char('h'), _) | (KeyCode::Left, _) => {
                self.bottom_tab.select_prev();
                return;
            }
            _ => {}
        }

        if BottomTab::Files == self.bottom_tab.selected_tab().parse().unwrap()
            && let Some(tsa) = self.bottom_pane.files_table.handler(key)
        {
            let index = self.top_table.state.selected();
            if index.is_none() {
                return;
            }
            let t = self.top_table.torrents.get(index.unwrap()).unwrap();
            let id = t.id().unwrap();
            let client = self.client.clone();
            tokio::spawn(async move {
                let _ = client.lock().await.torrent_set(tsa, Some(vec![id])).await;
            });
        }
    }

    async fn filter_torrents(&mut self) {
        let all_torrents: &Vec<Torrent> = self.all_torrents.as_ref();
        let filtered_torrents: Vec<_> = match self.top_tab.selected_tab().parse().unwrap() {
            TopTab::All => all_torrents.clone(),
            TopTab::Completed => all_torrents
                .iter()
                .filter(|t| t.progress == 1.0)
                .cloned()
                .collect(),
            TopTab::Downloading => all_torrents
                .iter()
                .filter(|t| matches!(t.status, Status::Downloading))
                .cloned()
                .collect(),
            TopTab::Seeding => all_torrents
                .iter()
                .filter(|t| matches!(t.status, Status::Seeding))
                .cloned()
                .collect(),
        };
        self.top_table.torrents = filtered_torrents;
    }

    async fn set_data_bottom_pane(&mut self) {
        if self.top_table.state.selected().is_none() {
            self.clear_bottom_pane_data();
            return;
        };

        let selected_index = self.top_table.state.selected().unwrap();
        if selected_index >= self.top_table.torrents.len() {
            self.clear_bottom_pane_data();
            return;
        }

        let sel_tor = self.top_table.torrents.get(selected_index).unwrap();

        match self.bottom_tab.selected_tab().parse().unwrap() {
            BottomTab::Files => {
                let files = sel_tor.files.clone().unwrap();
                self.bottom_pane.files_table.files = files;
                self.bottom_pane.files_table.priorities = sel_tor.priorities.clone().unwrap();
                self.bottom_pane.files_table.wanted = sel_tor.wanted.clone().unwrap();
            }
            BottomTab::Peers => {
                let peers = sel_tor.peers.clone().unwrap();
                self.bottom_pane.peers_table.peers = peers;
            }
            BottomTab::Details => {
                self.bottom_pane.details_block.torrent = Some(sel_tor.clone());
            }
        }
    }

    fn clear_bottom_pane_data(&mut self) {
        match self.bottom_tab.selected_tab().parse().unwrap() {
            BottomTab::Files => {
                self.bottom_pane.files_table.files.clear();
                self.bottom_pane.files_table.priorities.clear();
                self.bottom_pane.files_table.wanted.clear();
            }
            BottomTab::Peers => {
                self.bottom_pane.peers_table.peers.clear();
            }
            BottomTab::Details => {
                self.bottom_pane.details_block.torrent = None;
            }
        }
    }

    async fn resume(&mut self, info_hash: &str) {
        self.client.resume_torrent(info_hash).await;
        // let mut client = self.client;
        // let _ = client.torrent_action(TorrentAction::Start, vec![id]).await;
    }
    async fn pause(&mut self, info_hash: &str) {
        self.client.pause_torrent(info_hash).await;
        // let mut client = self.client.lock().await;
        // let _ = client.torrent_action(TorrentAction::Stop, vec![id]).await;
    }

    async fn delete_torrent(&mut self, info_hash: &str, with_data: bool) {
        self.client.delete_torrent(info_hash, with_data).await;
        // let mut client = self.client.lock().await;
        // let _ = client.torrent_remove(vec![id], with_data).await;
    }
}
