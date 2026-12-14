// src/ui.rs
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph},
    Frame,
    crossterm::event::{KeyCode, KeyEventKind, KeyModifiers},
};

use crate::model::Game;

/// State for the TUI application.
struct AppState {
    games: Vec<Game>,
    filtered: Vec<Game>,
    selected: usize,
    search_query: String,
    search_mode: bool,
    list_state: ListState,
    page_size: usize,
    status_message: Option<(String, bool)>, // (message, is_error)
    should_quit: bool,
}

impl AppState {
    fn new(games: Vec<Game>) -> Self {
        let filtered = games.clone();
        Self {
            games,
            filtered,
            selected: 0,
            search_query: String::new(),
            search_mode: false,
            list_state: ListState::default(),
            page_size: 10, // Dynamic page size can be adjusted based on terminal height
            status_message: None,
            should_quit: false,
        }
    }

    fn refilter(&mut self) {
        let query = self.search_query.to_lowercase();
        if query.is_empty() {
            self.filtered = self.games.clone();
        } else {
            self.filtered = self.games
                .iter()
                .filter(|g| g.title.to_lowercase().contains(&query))
                .cloned()
                .collect();
        }
        if self.filtered.is_empty() {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(self.filtered.len() - 1);
        }
        self.sync_list_state();
    }

    fn sync_list_state(&mut self) {
        self.list_state.select(Some(self.selected));
    }

    fn page_down(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        let len = self.filtered.len();
        self.selected = (self.selected + self.page_size).min(len - 1);
        self.sync_list_state();
    }

    fn page_up(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        self.selected = self.selected.saturating_sub(self.page_size);
        self.sync_list_state();
    }

    fn move_down(&mut self) {
        if !self.filtered.is_empty() {
            self.selected = (self.selected + 1).min(self.filtered.len() - 1);
            self.sync_list_state();
        }
    }

    fn move_up(&mut self) {
        if !self.filtered.is_empty() {
            self.selected = self.selected.saturating_sub(1);
            self.sync_list_state();
        }
    }

    fn go_home(&mut self) {
        self.selected = 0;
        self.sync_list_state();
    }

    fn go_end(&mut self) {
        if !self.filtered.is_empty() {
            self.selected = self.filtered.len() - 1;
            self.sync_list_state();
        }
    }
}

/// Entry point for the TUI launcher.
pub fn run(mut games: Vec<Game>, exit_on_launch: bool) -> std::io::Result<()> {
    // Sort games alphabetically by title (case-insensitive)
    games.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));

    // Initialize the terminal. ratatui::init() takes ownership of the terminal
    // and sets up the event loop. It returns a DefaultTerminal which we use for drawing.
    let mut terminal = ratatui::init();
    
    // Clear the screen immediately after initialization
    terminal.clear()?;

    // Run the main loop
    let result = run_loop(&mut terminal, games, exit_on_launch);

    // Restore terminal state
    ratatui::restore();

    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal, games: Vec<Game>, exit_on_launch: bool) -> std::io::Result<()> {
    let mut app = AppState::new(games);
    app.refilter(); // Initial filter

    loop {
        // Draw the UI
        terminal.draw(|f| draw_ui(f, &mut app))?;

        // Get an event
        let event = ratatui::crossterm::event::read()?;
        
        if let ratatui::crossterm::event::Event::Key(key) = event {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            // Check for Ctrl+C to quit
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                break;
            }

            if app.search_mode {
                handle_search_key_event(&mut app, key.code)?;
            } else {
                let should_quit = handle_normal_key_event(&mut app, key.code, exit_on_launch)?;
                if should_quit || app.should_quit {
                    break;
                }
            }
        }
    }
    
    Ok(())
}

fn draw_ui(f: &mut Frame, app: &mut AppState) {
    let (top_constraint, search_constraint) = if app.search_mode || !app.search_query.is_empty() {
        // If search is active or filter is applied, we need space for the search bar
        (Constraint::Length(1), Constraint::Length(1))
    } else {
        // Otherwise, just the header
        (Constraint::Length(1), Constraint::Length(0))
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            top_constraint,    // Top bar (Header)
            search_constraint, // Search/Filter bar (if visible)
            Constraint::Min(1),// List
            Constraint::Length(1), // Bottom bar
        ])
        .split(f.area());

    // Determine which chunks correspond to what
    let header_chunk = chunks[0];
    let search_chunk = chunks[1];
    let list_chunk = chunks[2];
    let bottom_chunk = chunks[3];

    // Top Bar (Header)
    let top_bar_text = format!("Lutris | {} games", app.filtered.len());
    let top_bar = Paragraph::new(Line::from(vec![
        Span::styled(
            top_bar_text,
            Style::default().add_modifier(Modifier::BOLD),
        ),
    ]));
    f.render_widget(top_bar, header_chunk);

    // Search/Filter Bar
    if app.search_mode || !app.search_query.is_empty() {
        let (search_text, style) = if app.search_mode {
            // Actively typing
            (
                format!("/{}_", app.search_query),
                Style::default().fg(Color::Yellow),
            )
        } else {
            // Filter applied but not typing
            (
                format!("[Filter: {}]", app.search_query),
                Style::default().fg(Color::Cyan),
            )
        };

        let search_bar = Paragraph::new(Line::from(vec![
            Span::styled(search_text, style),
        ]));
        f.render_widget(search_bar, search_chunk);
    }

    // List
    let items: Vec<ListItem> = app
        .filtered
        .iter()
        .map(|game| {
            ListItem::new(Line::from(Span::raw(game.title.as_str())))
        })
        .collect();

    let list = List::new(items)
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");

    f.render_stateful_widget(list, list_chunk, &mut app.list_state);

    // Bottom Bar
    let bottom_bar_text = "j/k ↑/↓ Move | PgUp/PgDn | Home/End | / Search | Esc Clear | Enter Launch | q Quit";
    let bottom_bar = Paragraph::new(bottom_bar_text);
    f.render_widget(bottom_bar, bottom_chunk);
}

fn handle_normal_key_event(app: &mut AppState, key: KeyCode, exit_on_launch: bool) -> std::io::Result<bool> {
    match key {
        KeyCode::Char('q') => Ok(true),
        KeyCode::Char('j') | KeyCode::Down => {
            app.move_down();
            Ok(false)
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.move_up();
            Ok(false)
        }
        KeyCode::PageDown => {
            app.page_down();
            Ok(false)
        }
        KeyCode::PageUp => {
            app.page_up();
            Ok(false)
        }
        KeyCode::Home => {
            app.go_home();
            Ok(false)
        }
        KeyCode::End => {
            app.go_end();
            Ok(false)
        }
        KeyCode::Char('/') => {
            app.search_mode = true;
            app.search_query.clear();
            Ok(false)
        }
        KeyCode::Enter => {
            if let Some(game) = app.filtered.get(app.selected).cloned() {
                match crate::launcher::launch_game(&game) {
                    Ok(()) => {
                        app.status_message = Some((format!("Launched: {}", game.title), false));
                        if exit_on_launch {
                            app.should_quit = true;
                        }
                    }
                    Err(e) => {
                        app.status_message = Some((format!("Error: {}", e), true));
                    }
                }
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}

fn handle_search_key_event(app: &mut AppState, key: KeyCode) -> std::io::Result<bool> {
    match key {
        KeyCode::Char(c) => {
            app.search_query.push(c);
            app.refilter();
            Ok(false)
        }
        KeyCode::Backspace => {
            app.search_query.pop();
            app.refilter();
            Ok(false)
        }
        KeyCode::Esc => {
            app.search_mode = false;
            app.search_query.clear();
            app.refilter();
            Ok(false)
        }
        KeyCode::Enter => {
            // Enter in search mode could launch the first result or just exit search mode
            app.search_mode = false;
            Ok(false)
        }
        _ => Ok(false),
    }
}

