use chrono::{DateTime, Local};

use std::{
    fs,
    io::{self, Stdout},
    path::PathBuf,
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{
        disable_raw_mode,
        enable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Terminal,
};

struct App {
    current_dir: PathBuf,
    entries: Vec<PathBuf>,
    selected: usize,
    message: String,
    search_mode: bool,
    search_query: String,
    search_results: Vec<PathBuf>,
}

impl App {
    fn new() -> io::Result<Self> {
        let mut app = Self {
            current_dir: std::env::current_dir()?,
            entries: Vec::new(),
            selected: 0,
            message: String::from("Welcome to Rusty!"),
            search_mode: false,
            search_query: String::new(),
            search_results: Vec::new(),
        };

        app.refresh()?;
        Ok(app)
    }

    fn refresh(&mut self) -> io::Result<()> {
        self.entries.clear();

        for entry in fs::read_dir(&self.current_dir)? {
            self.entries.push(entry?.path());
        }

        self.entries.sort_by_key(|path| {
            (
                !path.is_dir(),
                path.file_name()
                    .unwrap_or_default()
                    .to_os_string(),
            )
        });

        self.selected = if self.entries.is_empty() {
            0
        } else {
            self.selected.min(self.entries.len() - 1)
        };

        Ok(())
    }

    fn move_selection(&mut self, down: bool) {
        let len = if self.search_mode {
            self.search_results.len()
        } else {
            self.entries.len()
        };

        if len == 0 {
            return;
        }

        if down {
            self.selected = (self.selected + 1) % len;
        } else {
            self.selected = if self.selected == 0 {
                len - 1
            } else {
                self.selected - 1
            };
        }
    }

    fn open_selected(&mut self) {
        if let Some(path) = self.entries.get(self.selected).cloned() {
            if path.is_dir() {
                self.current_dir = path;
                self.selected = 0;

                match self.refresh() {
                    Ok(()) => self.message = "Directory opened".into(),
                    Err(error) => self.message = format_io_error("Open directory failed", &error),
                }
            } else {
                self.message = format!("Selected file: {}", path.display());
            }
        }
    }

    fn go_back(&mut self) {
        if self.current_dir.pop() {
            self.selected = 0;

            match self.refresh() {
                Ok(()) => self.message = "Returned to parent directory".into(),
                Err(error) => self.message = format_io_error("Navigation failed", &error),
            }
        }
    }

    fn start_search(&mut self) {
        self.search_mode = true;
        self.search_query.clear();
        self.search_results.clear();
        self.selected = 0;
        self.message = "Type a filename to search".into();
    }

    fn update_search(&mut self) {
        self.search_results.clear();
        self.selected = 0;

        if let Err(error) = search_files(
            &self.current_dir,
            &self.search_query,
            &mut self.search_results,
        ) {
            self.message = format_io_error("Search failed", &error);
        }
    }

    fn stop_search(&mut self) {
        self.search_mode = false;
        self.search_query.clear();
        self.search_results.clear();
        self.selected = 0;
    }

    fn select_search_result(&mut self) {
        if let Some(path) = self.search_results.get(self.selected).cloned() {
            if path.is_dir() {
                self.current_dir = path;
                self.stop_search();

                match self.refresh() {
                    Ok(()) => self.message = "Directory opened".into(),
                    Err(error) => self.message = format_io_error("Open search result failed", &error),
                }
            } else {
                self.message = format!("Selected file: {}", path.display());
            }
        }
    }
}

fn get_file_metadata(path: &PathBuf) -> io::Result<String> {
    let metadata = fs::metadata(path)?;

    let file_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();

    let file_type = if metadata.is_dir() {
        "Directory"
    } else {
        "File"
    };

    let extension = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy();

    let size = metadata.len();

    let modified = metadata.modified()?;
    let modified_time: DateTime<Local> = modified.into();

    #[cfg(unix)]
    let permissions = {
        use std::os::unix::fs::PermissionsExt;

        let mode = metadata.permissions().mode();

        format!(
            "{}{}{}{}{}{}{}{}{}",
            if mode & 0o400 != 0 { "r" } else { "-" },
            if mode & 0o200 != 0 { "w" } else { "-" },
            if mode & 0o100 != 0 { "x" } else { "-" },
            if mode & 0o040 != 0 { "r" } else { "-" },
            if mode & 0o020 != 0 { "w" } else { "-" },
            if mode & 0o010 != 0 { "x" } else { "-" },
            if mode & 0o004 != 0 { "r" } else { "-" },
            if mode & 0o002 != 0 { "w" } else { "-" },
            if mode & 0o001 != 0 { "x" } else { "-" },
        )
    };

    Ok(format!(
        "Name: {}\nType: {}\nExtension: {}\nSize: {} bytes\nModified: {}\nPermissions: {}",
        file_name,
        file_type,
        if extension.is_empty() { "None" } else { &extension },
        size,
        modified_time.format("%d-%m-%Y %H:%M:%S"),
        permissions,
    ))
}

fn format_io_error(action: &str, error: &io::Error) -> String {
    let reason = match error.kind() {
        io::ErrorKind::PermissionDenied => {
            "Access denied. Check file permissions."
        }
        io::ErrorKind::NotFound => {
            "The requested file or directory no longer exists."
        }
        io::ErrorKind::AlreadyExists => {
            "A file or directory with this name already exists."
        }
        io::ErrorKind::InvalidInput => {
            "The provided input is invalid."
        }
        io::ErrorKind::Interrupted => {
            "The operation was interrupted. Please try again."
        }
        io::ErrorKind::NotADirectory => {
            "The specified path is not a directory."
        }
        _ => "An unexpected filesystem error occurred.",
    };

    format!("{action}: {reason} ({error})")
}

fn search_files(
    directory: &PathBuf,
    query: &str,
    results: &mut Vec<PathBuf>,
) -> io::Result<()> {
    if query.is_empty() {
        return Ok(());
    }

    let query = query.to_lowercase();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();

        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();

        if name.contains(&query) {
            results.push(path.clone());
        }

        if entry.file_type()?.is_dir() {
            match search_files(&path, &query, results) {
                Ok(()) => {}

                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                    continue;
                }

                Err(error) => return Err(error),
            }
        }
    }

    Ok(())
}

fn draw_ui(frame: &mut ratatui::Frame<'_>, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(8),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(frame.area());

    let header = Paragraph::new(" RUSTY FILE MANAGER ")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, layout[0]);

    let path = Paragraph::new(app.current_dir.display().to_string())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Current Path"),
        );

    frame.render_widget(path, layout[1]);

    let entries = if app.search_mode {
        &app.search_results
    } else {
        &app.entries
    };

    let items: Vec<ListItem> = entries
        .iter()
        .map(|path| {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();

            let label = if path.is_dir() {
                format!("[DIR]  {name}/")
            } else {
                format!("[FILE] {name}")
            };

            ListItem::new(label)
        })
        .collect();

    let title = if app.search_mode {
        format!(" Search Results ({}) ", entries.len())
    } else {
        " Files and Directories ".to_string()
    };

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );

    let mut state = ListState::default();

    state.select(if entries.is_empty() {
        None
    } else {
        Some(app.selected)
    });

    frame.render_stateful_widget(list, layout[2], &mut state);

    let metadata_text = entries
        .get(app.selected)
        .map(|path| {
            get_file_metadata(path)
                .unwrap_or_else(|error| format!("Unable to read metadata: {error}"))
        })
        .unwrap_or_else(|| "No item selected".to_string());

    let metadata = Paragraph::new(metadata_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("File Metadata"),
        );

    frame.render_widget(metadata, layout[3]);

    let status_text = if app.search_mode {
        format!("Search: {}_", app.search_query)
    } else {
        app.message.clone()
    };

    let status = Paragraph::new(status_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Status"),
        );

    frame.render_widget(status, layout[4]);

    let help_text = if app.search_mode {
        " TYPE to Search | UP/DOWN Navigate | ENTER Select | ESC Cancel "
    } else {
        " UP/DOWN Navigate | ENTER Open | / Search | BACKSPACE Back | Q Quit "
    };

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(help, layout[5]);
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|frame| draw_ui(frame, app))?;

        if let Event::Key(key) = event::read()? {
            if app.search_mode {
                match key.code {
                    KeyCode::Esc => app.stop_search(),

                    KeyCode::Enter => app.select_search_result(),

                    KeyCode::Backspace => {
                        app.search_query.pop();
                        app.update_search();
                    }

                    KeyCode::Char(c) => {
                        app.search_query.push(c);
                        app.update_search();
                    }

                    KeyCode::Up => app.move_selection(false),

                    KeyCode::Down => app.move_selection(true),

                    _ => {}
                }
            } else {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') => {
                        return Ok(());
                    }

                    KeyCode::Char('/') => app.start_search(),

                    KeyCode::Down => app.move_selection(true),

                    KeyCode::Up => app.move_selection(false),

                    KeyCode::Enter => app.open_selected(),

                    KeyCode::Backspace => app.go_back(),

                    _ => {}
                }
            }
        }
    }
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();

        let mut stdout = io::stdout();

        let _ = execute!(stdout, LeaveAlternateScreen);
        let _ = execute!(stdout, crossterm::cursor::Show);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;

    let _guard = TerminalGuard;

    let mut stdout = io::stdout();

    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = match App::new() {
        Ok(mut app) => run_app(&mut terminal, &mut app),
        Err(error) => Err(error),
    };

    result?;

    Ok(())
}