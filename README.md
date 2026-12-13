# e.d.i.t.h

A fast, terminal-based (TUI) text and code editor written in Rust, with **Windows Notepad–style keyboard shortcuts** and a collection of **Marvel-inspired color themes**.

Install it once and launch it anywhere with a single command: `edith`.

## Features

- **Familiar shortcuts** – no modes, no learning curve: `Ctrl+O` opens, `Ctrl+S` saves, `Shift+Arrow` selects, `Ctrl+Z` undoes.
- **Auto-closing brackets** – `(`, `[` and `{` insert their pair; typing the closing character steps over it; `Backspace` between a pair removes both; `Enter` between `{ }` creates an indented block; typing an opener over a selection wraps it.
- **11 Marvel themes** with a live-preview menu (the choice is remembered).
- **Lightweight syntax highlighting** – keywords, strings, numbers, `//` and `#` comments, function names, types and brackets.
- **System clipboard** support (X11, Wayland, Windows), with an internal fallback.
- **Undo / redo**, find (`F3` for next match), go to line, block indent/unindent.
- **Smart paste** – pasted text is inserted verbatim (auto-close and auto-indent are disabled during a paste).
- Cross-platform: Linux (Debian/Ubuntu/Fedora/…) and Windows.

## Installation

### Android

[Download the apk (latest version)](https://github.com/kenobiObi/x-sync/releases/download/v1.0.0/xsync-v1.0.0.apk)

### Requirements

- [Rust](https://rustup.rs) **1.85 or newer** (stable). The `apt`/`dnf` packaged Cargo is often too old (`feature edition2024 is required`); `install.sh` detects this and offers to install a current toolchain via rustup.

### Linux

```bash
git clone https://github.com/<your-user>/edith.git
cd edith
./install.sh
```

This builds the project and installs the `edith` command to `~/.local/bin` (and adds it to your `PATH` if needed). Open a new terminal afterwards.

| Command | Effect |
|---|---|
| `./install.sh` | Install for the current user (`~/.local/bin`) |
| `./install.sh --system` | Install for all users (`/usr/local/bin`, uses `sudo`) |
| `./install.sh --uninstall` | Uninstall (add `--system` if installed system-wide) |

> **Note:** the `x11-apps` package also ships a graphical editor called `edith`. The installer detects this and asks for confirmation before continuing. Edit the `CMD` variable at the top of `install.sh` to use another name.

### Windows (PowerShell)

```powershell
.\install.ps1
```

This installs `edith.exe` to `%LOCALAPPDATA%\edith` and adds it to your user `PATH`. Open a new terminal afterwards. Use `.\install.ps1 -Uninstall` to remove it.

If script execution is blocked:

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Windows Terminal is recommended (true-color support).

### Build manually

```bash
cargo build --release
./target/release/edith path/to/file.rs
```

## Usage

```bash
edith                 # new empty buffer
edith main.rs         # open (or create) a file
```

### Keyboard shortcuts

| Action | Shortcut |
|---|---|
| New / Open / Save | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` |
| Save as | `F12` or `Ctrl+Shift+S` |
| Quit | `Ctrl+Q` (asks to save if there are unsaved changes) |
| Select | `Shift+←/→/↑/↓`, `Shift+Home/End`, `Ctrl+Shift+←/→` (by word) |
| Select all | `Ctrl+A` |
| Cut / Copy / Paste | `Ctrl+X` / `Ctrl+C` / `Ctrl+V` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` (or `Ctrl+Shift+Z`) |
| Find / Find next | `Ctrl+F` / `F3` |
| Go to line | `Ctrl+G` |
| Theme menu | `Ctrl+T` or `F2` |
| Move by word | `Ctrl+←` / `Ctrl+→` |
| Start / end of line | `Home` / `End` |
| Start / end of file | `Ctrl+Home` / `Ctrl+End` |
| Page up / down | `PageUp` / `PageDown` |
| Delete previous / next word | `Ctrl+Backspace` / `Ctrl+Delete` |
| Indent / unindent (lines or selection) | `Tab` / `Shift+Tab` |
| Clear selection | `Esc` |

> On many Linux terminals `Ctrl+Shift+S` is not delivered to applications – use `F12` instead.

## Themes

Open the menu with `Ctrl+T`, move with `↑`/`↓`, confirm with `Enter`, cancel with `Esc`. The theme is previewed live and saved to your config directory.

| Theme | Inspiration |
|---|---|
| **Infinity Ultron** | Gunmetal black, crimson eye glow, the six Infinity Stones as syntax colors |
| **J.A.R.V.I.S.** | Iron Man's gold/yellow HUD with cyan accents |
| Iron Man | Red and gold armor |
| Captain America | Navy, red and white |
| Hulk | Green with purple accents |
| Thor | Storm blue, lightning and gold |
| Black Panther | Vibranium purple on black |
| Thanos | Purple with Infinity Gauntlet gold |
| Doctor Strange | Sling-ring orange and cloak red |
| Spider-Man | Red and blue |
| Loki | Green and gold on black |


<img width="904" height="582" alt="image" src="https://github.com/user-attachments/assets/54e0842f-1842-4043-9c3d-1ecbbff6de9b" />
<img width="904" height="582" alt="image" src="https://github.com/user-attachments/assets/c8e1f67e-0266-459d-b036-95fbd95b1f56" />
<img width="904" height="582" alt="image" src="https://github.com/user-attachments/assets/a72f840e-9c42-4dae-b3fc-47bfcf896d04" />
<img width="904" height="582" alt="image" src="https://github.com/user-attachments/assets/bc43f250-1af8-4844-9a9d-6668f3e07ae2" />


The selected theme is stored in `~/.config/edith/theme` (Linux) or `%APPDATA%\edith\theme` (Windows).

## Project structure

```
edith/
├── Cargo.toml
├── install.sh          # Linux installer (creates the `edith` command)
├── install.ps1         # Windows installer
└── src/
    ├── main.rs         # entry point and event loop
    ├── app.rs          # editor state, files, selection, undo/redo, clipboard
    ├── editing.rs      # movement, typing, auto-closing, deletion, indent, search
    ├── input.rs        # keyboard shortcuts, prompts, confirmations, theme menu
    ├── ui.rs           # rendering (bars, editor area, theme popup)
    ├── highlight.rs    # lightweight syntax highlighting
    ├── theme.rs        # Marvel color themes
    └── util.rs         # helpers
```

Built with [ratatui](https://ratatui.rs) and [arboard](https://crates.io/crates/arboard).

### Adding a theme

Add a line to the `THEMES` array in `src/theme.rs` and increase the array length. Colors are plain `0xRRGGBB` values.

## Known limitations

- Tabs are converted to 4 spaces when a file is opened (problematic for files that require tabs, such as Makefiles).
- Syntax highlighting is intentionally minimal: no multi-line comments or per-language grammars.
- Characters are assumed to be one cell wide (wide CJK characters and emoji may misalign).
- Mouse input and search-and-replace are not implemented yet.
- Developed and tested on Linux; Windows is supported through `crossterm` but has seen less testing.

## License

Add a `LICENSE` file of your choice before publishing (MIT or Apache-2.0 are common for Rust projects).
