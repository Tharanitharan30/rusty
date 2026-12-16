# 🦀 Rusty

**A lightweight terminal-based file manager built with Rust.**

Rusty is a terminal-based file manager with an interactive Terminal User Interface (TUI), powered by [Ratatui](https://github.com/ratatui/ratatui) and [Crossterm](https://github.com/crossterm-rs/crossterm).

The goal is to build a simple, fast, and efficient file manager that makes navigating and managing files directly from the terminal easier.

## ✨ Features

### Implemented

- 📁 Browse files and directories.
- ⬆️ Navigate between directories.
- ⬇️ Navigate through file listings using keyboard controls.
- 🔍 Search for files and folders recursively.
- 🔎 Case-insensitive filename search.
- 📂 Open directories from search results.
- 🖥️ Interactive terminal interface.
- 📋 View file metadata (size, extension, modified date, permissions).
- 🛡️ Improved filesystem error handling.
- ➕ Create files and directories.
- 🗑️ Delete files and directories with confirmation.
- 📋 Copy and move files.
- 👁️ Preview text files.
- 🖱️ Mouse-supported preview scrolling.

### Planned

- [ ] ↕️ File sorting options.
- [ ] 🎨 Improved TUI design.
- [ ] 📄 Better handling of large files.
- [ ] 🔐 Binary file detection.
- [ ] ⚡ Performance optimizations.

## 🛠️ Built With

| Technology | Purpose |
|---|---|
| Rust | Core programming language |
| Ratatui | Terminal User Interface |
| Crossterm | Terminal input and control |
| Chrono | Date and time formatting |

## 📋 Requirements

Before running Rusty, make sure you have:

- Rust
- Cargo
- A terminal that supports interactive TUI applications

Install Rust using [rustup](https://rustup.rs/).

Verify your installation:

```bash
rustc --version
cargo --version
```

## 🚀 Getting Started

### 1. Clone the repository

```bash
git clone https://github.com/Tharanitharan30/rusty
cd rusty
```

### 2. Build the project

```bash
cargo build
```

### 3. Run Rusty

```bash
cargo run
```

## ⌨️ Keyboard Shortcuts

### File Browser

| Key | Action |
|---|---|
| `↑` | Move selection up |
| `↓` | Move selection down |
| `Enter` | Open selected directory |
| `Backspace` | Navigate to parent directory |
| `/` | Activate file search |
| `Q` | Quit Rusty |

### File Search

| Key | Action |
|---|---|
| Type | Search by filename |
| `↑` / `↓` | Navigate search results |
| `Enter` | Select result / open directory |
| `Backspace` | Remove last search character |
| `Esc` | Exit search mode |

*Additional shortcuts for file operations and preview may vary depending on the current implementation.*

## 📂 Project Structure

```text
rusty/
│
├── Cargo.toml
├── Cargo.lock
│
└── src/
    ├── main.rs
    ├── explorer.rs
    └── operations.rs
```

> **Note:** The current TUI implementation is primarily in `main.rs`. The older `explorer.rs` and `operations.rs` modules are retained from the initial CLI implementation.

## 🔍 File Search

Rusty's search functionality recursively scans the current directory and its subdirectories.

For example, searching for:

```text
main
```

Can return matching entries such as:

```text
src/main.rs
examples/main.rs
tests/main_test.rs
```

Search is case-insensitive and matches partial filenames.

## 🗺️ Development Roadmap

Rusty is actively being developed.

| Feature | Status |
|---|---|
| Terminal UI | ✅ Completed |
| Directory browsing | ✅ Completed |
| Keyboard navigation | ✅ Completed |
| Recursive file search | ✅ Completed |
| File metadata | ✅ Completed |
| Improved error handling | ✅ Completed |
| File operations | ✅ Implemented |
| File preview | ✅ Completed |
| Mouse scrolling | ✅ Completed |
| File sorting | ⏳ Planned |
| UI improvements | ⏳ Planned |

## 🤝 Contributing

Contributions, suggestions, and feedback are welcome!

If you find a bug or have an idea for improvement, feel free to open an issue or submit a pull request.

## 📜 License

License not yet specified.

---

**Built with ❤️ and Rust.**

*Rusty — Explore your filesystem, right from your terminal.*
