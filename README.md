# edith

<img src="assets/icons/hicolor/128x128/apps/edith.png" alt="edith icon" width="96" align="right">

[![CI](https://github.com/<your-user>/edith/actions/workflows/ci.yml/badge.svg)](https://github.com/<your-user>/edith/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A fast, terminal-based (TUI) text and code editor written in Rust, with **Windows Notepad–style keyboard shortcuts** and a collection of **Marvel-inspired color themes**.

Install it once and launch it anywhere with a single command: `edith`.

## Features

- **Familiar shortcuts** – no modes, no learning curve: `Ctrl+O` opens, `Ctrl+S` saves, `Shift+Arrow` selects, `Ctrl+Z` undoes.
- **Auto-closing brackets** – `(`, `[` and `{` insert their pair; typing the closing character steps over it; `Backspace` between a pair removes both; `Enter` between `{ }` creates an indented block; typing an opener over a selection wraps it.
- **11 Marvel themes** with a live-preview menu (the choice is remembered).
- **Lightweight syntax highlighting** – keywords, strings, numbers, `//` and `#` comments, function names, types and brackets. Detected from the extension, well-known file names (`.bashrc`, `Makefile`, …) or a shebang line.
- **Markdown highlighting** (`.md`, `.markdown`) – headings, bold/italic, inline code, fenced code blocks, links and images, lists and task lists, block quotes, tables and horizontal rules.
- **System clipboard** support (X11, Wayland, Windows), with an internal fallback.
- **Undo / redo**, find (`F3` for next match), **search and replace** (`Ctrl+H`: one by one or all at once, undone in a single step), go to line, block indent/unindent.
- **Smart paste** – pasted text is inserted verbatim (auto-close and auto-indent are disabled during a paste).
- **Application menu entry and icon** (Linux) – launch it from your desktop's application launcher or open files with it from the file manager.
- **Manual page** – `man edith` on Linux, plus `edith --help` and `edith --version`.
- Cross-platform: Linux (Debian/Ubuntu/Fedora/…) and Windows.

## Installation

### Requirements

- [Rust](https://rustup.rs) **1.85 or newer** (stable). The `apt`/`dnf` packaged Cargo is often too old (`feature edition2024 is required`); `install.sh` detects this and offers to install a current toolchain via rustup.

### Linux

```bash
git clone https://github.com/<your-user>/edith.git
cd edith
./install.sh
```

This builds the project and installs the `edith` command to `~/.local/bin` (and adds it to your `PATH` if needed) together with its manual page (`~/.local/share/man/man1/edith.1`). Open a new terminal afterwards, then run `man edith`.

| Command | Effect |
|---|---|
| `./install.sh` | Install for the current user (`~/.local/bin`) |
| `./install.sh --system` | Install for all users (`/usr/local/bin`, uses `sudo`) |
| `./install.sh --uninstall` | Uninstall (add `--system` if installed system-wide) |
| `./install.sh --keep-build` | Keep the build files (`target/`) after installing |

After a successful install the script cleans up: it deletes the `target/` build directory, then offers to delete the source folder too (skipped for git checkouts) and, if it installed Rust itself, to uninstall rustup. The installed `edith` binary is standalone and keeps working. Only files created by the script or the build are ever removed.

> **Note:** the `x11-apps` package also ships a graphical editor called `edith`. The installer detects this and asks for confirmation before continuing. Edit the `CMD` variable at the top of `install.sh` to use another name.

### Windows (PowerShell)

```powershell
.\install.ps1
```

This installs `edith.exe` to `%LOCALAPPDATA%\edith` and adds it to your user `PATH`. Open a new terminal afterwards. The installer also deletes the `target\` build directory and offers to delete the source folder (skipped for git checkouts); pass `-KeepBuild` to keep them. Use `.\install.ps1 -Uninstall` to remove the editor.

If script execution is blocked:

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Windows Terminal is recommended (true-color support).

### Prebuilt binaries

Binaries for Linux and Windows are attached to each [GitHub release](https://github.com/<your-user>/edith/releases). Extract the archive and put the `edith` binary somewhere in your `PATH` (rename it to `edith` if you like). The Linux archive also contains the manual page (`man/edith.1`) and the desktop entry template and icons (`assets/`).

### Using with `sudo`

```bash
sudo edith /etc/hosts
```

`sudo` ignores your `PATH` and only searches its own `secure_path`, so a user install in `~/.local/bin` is not found (`sudo: edith: command not found`). `install.sh` detects this and, with your consent, creates a symlink in `/usr/local/bin` (or `/usr/bin` if your `sudoers` does not search `/usr/local/bin`); `./install.sh --uninstall` removes it. A system install (`--system`) works out of the box.

Under `sudo` the editor uses the theme of the user who ran `sudo`, and saves a theme change to that user's configuration with the right ownership.

For editing system files, `sudoedit` is the safer option: the editor runs with your own privileges on a temporary copy, and the result is written back as root.

```bash
EDITOR=edith sudoedit /etc/hosts
```

### Application menu entry and icon (Linux)

`install.sh` also installs a desktop entry and an icon (a big blocky "E" made of five flat green-to-violet bands, with a hard black drop shadow), so edith shows up in your application launcher and in the "Open With" list of the file manager (text, Markdown and source files). Since edith is a terminal program, the entry opens it in your default terminal emulator.

| Install | Entry | Icons |
|---|---|---|
| Current user | `~/.local/share/applications/edith.desktop` | `~/.local/share/icons/hicolor/` |
| `--system` | `/usr/local/share/applications/edith.desktop` | `/usr/local/share/icons/hicolor/` |

The entry uses the absolute path of the installed binary, so it works even if `~/.local/bin` is not in the PATH of your desktop session. `./install.sh --uninstall` removes the entry and the icons. The name shown in the menu is `APP_NAME` at the top of `install.sh`.

The icon is generated by a dependency-free script, so it is easy to tweak: edit `assets/make_icon.py` (palette, letter size, shadow offset) and run `python3 assets/make_icon.py`. A second palette is included: `python3 assets/make_icon.py red`.

### Manual page (Linux)

`install.sh` installs the manual page for you. To install it by hand:

```bash
install -Dm644 man/edith.1 ~/.local/share/man/man1/edith.1   # current user
sudo install -Dm644 man/edith.1 /usr/local/share/man/man1/edith.1   # everyone
man edith
```

`man` finds `~/.local/share/man` automatically when `~/.local/bin` is in your `PATH`. If it does not, add `export MANPATH="$HOME/.local/share/man:$MANPATH"` to your shell configuration. You can also read it without installing: `man ./man/edith.1`.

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
| Replace | `Ctrl+H` (alias: `Ctrl+R`) |
| Go to line | `Ctrl+G` |
| Theme menu | `Ctrl+T` or `F2` |
| Move by word | `Ctrl+←` / `Ctrl+→` |
| Start / end of line | `Home` / `End` |
| Start / end of file | `Ctrl+Home` / `Ctrl+End` |
| Page up / down | `PageUp` / `PageDown` |
| Delete previous / next word | `Alt+Backspace` / `Alt+Delete` (also `Ctrl+Backspace` / `Ctrl+Delete` where the terminal reports them) |
| Indent / unindent (lines or selection) | `Tab` / `Shift+Tab` |
| Clear selection | `Esc` |

> On many Linux terminals `Ctrl+Shift+S` is not delivered to applications – use `F12` instead.
> Many terminals (GNOME Terminal, for example) send the same code for `Ctrl+Backspace` as for `Ctrl+H`, so `Ctrl+Backspace` may open *Replace* there – use `Alt+Backspace` to delete a word, or `Ctrl+R` if your `Backspace` key is the one acting as `Ctrl+H`.

### Search and replace

`Ctrl+H` asks for the text to find, then for its replacement (the search is case-insensitive; the replacement may be empty). Each match is then selected and you choose:

| Key | Action |
|---|---|
| `O` / `Y` / `Enter` | Replace this match and go to the next one |
| `N` / `Space` | Skip this match |
| `T` / `A` | Replace **all** occurrences in the whole document |
| `Esc` / `Q` | Stop |

The search starts at the cursor (or at the selected text) and wraps around the document. A whole replace session — one by one or all at once — is undone with a single `Ctrl+Z`.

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

The selected theme is stored in `~/.config/edith/theme` (Linux) or `%APPDATA%\edith\theme` (Windows).

## Project structure

```
edith/
├── Cargo.toml
├── LICENSE
├── CHANGELOG.md
├── CONTRIBUTING.md
├── .github/            # CI, release workflow, issue/PR templates, Dependabot
├── install.sh          # Linux installer (creates the `edith` command)
├── install.ps1         # Windows installer
├── man/
│   └── edith.1         # manual page
├── assets/
│   ├── edith.desktop.in   # desktop entry template (Linux)
│   ├── make_icon.py          # generates the icons
│   └── icons/hicolor/        # PNG (16–512 px) and SVG icons
└── src/
    ├── main.rs         # entry point and event loop
    ├── app.rs          # editor state, files, selection, undo/redo, clipboard
    ├── editing.rs      # movement, typing, auto-closing, deletion, indent, search
    ├── input.rs        # keyboard shortcuts, prompts, confirmations, theme menu
    ├── ui.rs           # rendering (bars, editor area, theme popup)
    ├── highlight.rs    # syntax highlighting (code + Markdown)
    ├── theme.rs        # Marvel color themes
    └── util.rs         # helpers
```

Built with [ratatui](https://ratatui.rs) and [arboard](https://crates.io/crates/arboard).

### Adding a theme

Add a line to the `THEMES` array in `src/theme.rs` and increase the array length. Colors are plain `0xRRGGBB` values.

## Known limitations

- Tabs are converted to 4 spaces when a file is opened (problematic for files that require tabs, such as Makefiles).
- Syntax highlighting is intentionally minimal: no multi-line comments or per-language grammars. Markdown highlighting is colors only (no bold/italic rendering) and does not cover nested lists or HTML blocks.
- Characters are assumed to be one cell wide (wide CJK characters and emoji may misalign).
- Mouse input is not implemented yet; search and replace are case-insensitive only (no regular expressions).
- Developed and tested on Linux; Windows is supported through `crossterm` but has seen less testing.

## Contributing

Issues and pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) for the build, test and style checks, and for where each feature lives in the code. Changes are tracked in [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE)
