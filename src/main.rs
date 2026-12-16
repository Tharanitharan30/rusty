use chrono::{DateTime, Local};

use std::{
    fs,
    io::{self, Stdout},
    path::PathBuf,
};

use crossterm::{
    event::{self, Event, KeyCode, MouseEventKind, EnableMouseCapture, DisableMouseCapture},
    execute,
    terminal::{
        disable_raw_mode,
        enable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use std::time::{Duration, Instant};

use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Terminal,
};

use ratatui::text::Line;

#[derive(Clone, Copy, PartialEq)]
enum CreateMode {
    File,
    Directory,
    Rename,
}

struct App {
    current_dir: PathBuf,
    entries: Vec<PathBuf>,
    selected: usize,
    message: String,
    search_mode: bool,
    search_query: String,
    search_results: Vec<PathBuf>,
    input_mode: Option<CreateMode>,
    input_name: String,
    delete_target: Option<PathBuf>,
    copy_source: Option<PathBuf>,
    move_source: Option<PathBuf>,
    preview_mode: bool,
    preview_content: Vec<String>,
    preview_scroll: usize,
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
            input_mode: None,
            input_name: String::new(),
            delete_target: None,
            copy_source: None,
            move_source: None,
            preview_mode: false,
            preview_content: Vec::new(),
            preview_scroll: 0,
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

    fn start_create(&mut self, mode: CreateMode) {
        self.input_mode = Some(mode);
        self.input_name.clear();

        self.message = match mode {
            CreateMode::File => "Enter file name".into(),
            CreateMode::Directory => "Enter directory name".into(),
            CreateMode::Rename => "Enter the new name:".into(),
        };
    }

    fn finish_create(&mut self) {
        let Some(mode) = self.input_mode else {
            return;
        };

        let result = match mode {
            CreateMode::File => create_file(&self.current_dir, &self.input_name),
            CreateMode::Directory => {
                create_directory(&self.current_dir, &self.input_name)
            }
            CreateMode::Rename => {
                let entries = if self.search_mode {
                    &self.search_results
                } else {
                    &self.entries
                };

                if let Some(path) = entries.get(self.selected).cloned() {
                    match rename_path(&path, &self.input_name) {
                        Ok(_) => {
                            self.message = "Renamed successfully.".to_string();
                        }
                        Err(error) => {
                            self.message = format_io_error("rename", &error);
                        }
                    }

                    if self.search_mode {
                        self.update_search();
                    } else if let Err(error) = self.refresh() {
                        self.message = format_io_error("refresh directory", &error);
                    }
                }

                self.input_mode = None;
                self.input_name.clear();

                return;
            }
        };

        match result {
            Ok(path) => {
                self.message = format!("Created: {}", path.display());
                self.selected = 0;

                if let Err(error) = self.refresh() {
                    self.message = format_io_error("Refresh failed", &error);
                }
            }
            Err(error) => {
                self.message = format_io_error("Creation failed", &error);
            }
        }

        self.input_mode = None;
        self.input_name.clear();
    }

    fn cancel_create(&mut self) {
        self.input_mode = None;
        self.input_name.clear();
        self.message = "Creation cancelled".into();
    }

    fn start_delete(&mut self) {
        let entries = if self.search_mode {
            &self.search_results
        } else {
            &self.entries
        };

        if let Some(path) = entries.get(self.selected) {
            self.delete_target = Some(path.clone());
            self.message = format!(
                "Delete '{}'? Press Y to confirm, Esc to cancel.",
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
            );
        }
    }

    fn cancel_delete(&mut self) {
        self.delete_target = None;
        self.message = "Deletion cancelled.".to_string();
    }

    fn confirm_delete(&mut self) {
        if let Some(path) = self.delete_target.take() {
            match delete_path(&path) {
                Ok(()) => {
                    self.message = "Deleted successfully.".to_string();

                    if self.search_mode {
                        self.update_search();
                    } else if let Err(error) = self.refresh() {
                        self.message = format_io_error("refresh directory", &error);
                    }
                }
                Err(error) => {
                    self.message = format_io_error("delete", &error);
                }
            }
        }
    }

    fn start_rename(&mut self) {
        let entries = if self.search_mode {
            &self.search_results
        } else {
            &self.entries
        };

        if let Some(path) = entries.get(self.selected) {
            let current_name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            self.input_name = current_name;
            self.input_mode = Some(CreateMode::Rename);
            self.message = "Enter the new name:".to_string();
        }
    }

    fn start_copy(&mut self) {
        let entries = if self.search_mode {
            &self.search_results
        } else {
            &self.entries
        };

        if let Some(path) = entries.get(self.selected) {
            self.copy_source = Some(path.clone());
            self.message = format!(
                "Copied '{}' — navigate to destination and press P.",
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
            );
        }
    }

    fn start_move(&mut self) {
        let entries = if self.search_mode {
            &self.search_results
        } else {
            &self.entries
        };

        if let Some(path) = entries.get(self.selected) {
            self.move_source = Some(path.clone());

            self.copy_source = None;

            self.message = format!(
                "Cut '{}' — navigate to destination and press P.",
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
            );
        }
    }

    fn paste_copy(&mut self) {
        if let Some(source) = self.move_source.clone() {
            let Some(name) = source.file_name() else {
                self.message = "Invalid source path.".to_string();
                return;
            };

            let destination = self.current_dir.join(name);

            if source == destination {
                self.message = "Source and destination are identical.".to_string();
                return;
            }

            match move_path(&source, &destination) {
                Ok(()) => {
                    self.move_source = None;
                    self.message = "Moved successfully.".to_string();

                    if self.search_mode {
                        self.update_search();
                    } else if let Err(error) = self.refresh() {
                        self.message = format_io_error("refresh directory", &error);
                    }
                }
                Err(error) => {
                    self.message = format_io_error("move", &error);
                }
            }
        } else if let Some(source) = self.copy_source.clone() {
            let Some(name) = source.file_name() else {
                self.message = "Invalid source path.".to_string();
                return;
            };

            let destination = self.current_dir.join(name);

            if source == destination {
                self.message = "Cannot copy a file into itself.".to_string();
                return;
            }

            match copy_path(&source, &destination) {
                Ok(()) => {
                    self.message = "Copied successfully.".to_string();

                    if self.search_mode {
                        self.update_search();
                    } else if let Err(error) = self.refresh() {
                        self.message = format_io_error("refresh directory", &error);
                    }
                }
                Err(error) => {
                    self.message = format_io_error("copy", &error);
                }
            }
        } else {
            self.message = "Nothing to paste.".to_string();
        }
    }

    fn open_preview(&mut self) {
        let entries = if self.search_mode {
            &self.search_results
        } else {
            &self.entries
        };

        let Some(path) = entries.get(self.selected).cloned() else {
            self.message = "No file selected.".to_string();
            return;
        };

        if !path.is_file() {
            self.message = "Only files can be previewed.".to_string();
            return;
        }

        match fs::read_to_string(&path) {
            Ok(content) => {
                self.preview_content = content
                    .lines()
                    .map(String::from)
                    .collect();

                self.preview_scroll = 0;
                self.preview_mode = true;
            }
            Err(error) => {
                self.message = format_io_error("preview", &error);
            }
        }
    }

    fn close_preview(&mut self) {
        self.preview_mode = false;
        self.preview_content.clear();
        self.preview_scroll = 0;
    }

    fn scroll_preview(&mut self, amount: isize) {
        let max_scroll = self.preview_content.len().saturating_sub(1);

        self.preview_scroll = if amount < 0 {
            self.preview_scroll.saturating_sub(amount.unsigned_abs())
        } else {
            self.preview_scroll
                .saturating_add(amount as usize)
                .min(max_scroll)
        };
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

fn create_file(directory: &PathBuf, name: &str) -> io::Result<PathBuf> {
    let name = name.trim();

    if name.is_empty() || name.contains('/') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid file name",
        ));
    }

    let path = directory.join(name);

    fs::File::create_new(&path)?;

    Ok(path)
}

fn create_directory(directory: &PathBuf, name: &str) -> io::Result<PathBuf> {
    let name = name.trim();

    if name.is_empty() || name.contains('/') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid directory name",
        ));
    }

    let path = directory.join(name);

    fs::create_dir(&path)?;

    Ok(path)
}

fn delete_path(path: &PathBuf) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;

    if metadata.file_type().is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }

    Ok(())
}

fn rename_path(path: &PathBuf, new_name: &str) -> io::Result<PathBuf> {
    let new_name = new_name.trim();

    if new_name.is_empty() || new_name.contains('/') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid file name",
        ));
    }

    let new_path = path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join(new_name);

    if new_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "A file or directory with this name already exists",
        ));
    }

    fs::rename(path, &new_path)?;

    Ok(new_path)
}

fn copy_path(source: &PathBuf, destination: &PathBuf) -> io::Result<()> {
    if destination.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Destination already exists",
        ));
    }

    let metadata = fs::symlink_metadata(source)?;

    if metadata.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Symbolic links are not supported yet",
        ));
    }

    if metadata.is_dir() {
        fs::create_dir(destination)?;

        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let source_path = entry.path();
            let destination_path = destination.join(entry.file_name());

            copy_path(&source_path, &destination_path)?;
        }
    } else {
        fs::copy(source, destination)?;
    }

    Ok(())
}

fn move_path(source: &PathBuf, destination: &PathBuf) -> io::Result<()> {
    if !source.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Source does not exist",
        ));
    }

    if destination.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Destination already exists",
        ));
    }

    if source == destination {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Source and destination are the same",
        ));
    }

    fs::rename(source, destination)?;

    Ok(())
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

    let status_text = if let Some(mode) = app.input_mode {
        let prompt = match mode {
            CreateMode::File => "New file name",
            CreateMode::Directory => "New directory name",
            CreateMode::Rename => "New name",
        };

        format!("{}: {}_", prompt, app.input_name)
    } else if app.search_mode {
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

    let help_text = if app.input_mode.is_some() {
        if matches!(app.input_mode, Some(CreateMode::Rename)) {
            " TYPE Name | ENTER Rename | ESC Cancel "
        } else {
            " TYPE Name | ENTER Create | ESC Cancel "
        }
    } else if app.search_mode {
        " TYPE to Search | UP/DOWN Navigate | ENTER Select | ESC Cancel "
    } else {
        " UP/DOWN Navigate | ENTER Open | / Search | N New File | D New Directory | R Rename | C Copy | X Cut | P Paste | V Preview | DELETE Delete Selected | BACKSPACE Back | Q Quit "
    };

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(help, layout[5]);

    if app.preview_mode {
        let area = centered_rect(80, 80, frame.area());

        let preview_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(1),
            ])
            .split(area);

        let title = Paragraph::new(" File Preview | ESC: Close | ↑↓: Scroll ")
            .style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL));

        let visible_content: Vec<Line> = app
            .preview_content
            .iter()
            .skip(app.preview_scroll)
            .map(|line| Line::from(line.as_str()))
            .collect();

        let content = Paragraph::new(visible_content)
            .block(Block::default().borders(Borders::ALL).title(" Content "))
            .wrap(Wrap { trim: false });

        frame.render_widget(Clear, area);
        frame.render_widget(title, preview_chunks[0]);
        frame.render_widget(content, preview_chunks[1]);
    }
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    let mut last_mouse_scroll = Instant::now();
    let scroll_delay = Duration::from_millis(150);

    loop {
        terminal.draw(|frame| draw_ui(frame, app))?;

        match event::read()? {
            Event::Mouse(mouse) if app.preview_mode => {
                let now = Instant::now();

                if now.duration_since(last_mouse_scroll) >= scroll_delay {
                    match mouse.kind {
                        MouseEventKind::ScrollUp => {
                            app.scroll_preview(-1);
                            last_mouse_scroll = now;
                        }
                        MouseEventKind::ScrollDown => {
                            app.scroll_preview(1);
                            last_mouse_scroll = now;
                        }
                        _ => {}
                    }
                }
            }

            Event::Key(key) => {
                if app.preview_mode {
                    match key.code {
                        KeyCode::Esc => app.close_preview(),
                        KeyCode::Up => app.scroll_preview(-1),
                        KeyCode::Down => app.scroll_preview(1),
                        KeyCode::PageUp => app.scroll_preview(-10),
                        KeyCode::PageDown => app.scroll_preview(10),
                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                            return Ok(());
                        }
                        _ => {}
                    }

                    continue;
                }

                if app.delete_target.is_some() {
                    match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            app.confirm_delete();
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                            app.cancel_delete();
                        }
                        _ => {}
                    }

                    continue;
                }

                if app.input_mode.is_some() {
                    match key.code {
                        KeyCode::Esc => app.cancel_create(),
                        KeyCode::Enter => app.finish_create(),
                        KeyCode::Backspace => {
                            app.input_name.pop();
                        }
                        KeyCode::Char(c) => {
                            if !c.is_control() {
                                app.input_name.push(c);
                            }
                        }
                        _ => {}
                    }
                } else if app.search_mode {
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
                        KeyCode::Char('n') | KeyCode::Char('N') => {
                            app.start_create(CreateMode::File);
                        }
                        KeyCode::Char('d') | KeyCode::Char('D') => {
                            app.start_create(CreateMode::Directory);
                        }
                        KeyCode::Delete => {
                            app.start_delete();
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            app.start_rename();
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            app.start_copy();
                        }
                        KeyCode::Char('p') | KeyCode::Char('P') => {
                            app.paste_copy();
                        }
                        KeyCode::Char('x') | KeyCode::Char('X') => {
                            app.start_move();
                        }
                        KeyCode::Char('v') | KeyCode::Char('V') => {
                            app.open_preview();
                        }
                        KeyCode::Down => app.move_selection(true),
                        KeyCode::Up => app.move_selection(false),
                        KeyCode::Enter => app.open_selected(),
                        KeyCode::Backspace => app.go_back(),
                        _ => {}
                    }
                }
            }

            _ => {}
        }
    }
}
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();

        let mut stdout = io::stdout();

        let _ = execute!(
            stdout,
            DisableMouseCapture,
            LeaveAlternateScreen,
            crossterm::cursor::Show
        );
    }
}

fn centered_rect(
    percent_x: u16,
    percent_y: u16,
    area: ratatui::layout::Rect,
) -> ratatui::layout::Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;

    let _guard = TerminalGuard;

    let mut stdout = io::stdout();

    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = match App::new() {
        Ok(mut app) => run_app(&mut terminal, &mut app),
        Err(error) => Err(error),
    };

    result?;

    Ok(())
}