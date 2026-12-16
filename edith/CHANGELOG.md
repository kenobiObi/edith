# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- Search and replace (`Ctrl+H`, alias `Ctrl+R`): replace one by one with confirmation, skip, or replace all; a whole session is a single undo step.
- `Alt+Backspace` / `Alt+Delete` delete the previous / next word. `Ctrl+H` no longer deletes a word (it is *Replace*, as in Notepad); many terminals send it for `Ctrl+Backspace`, hence the Alt variants.
- Linux desktop entry and icon (blocky "E" in five flat green-to-violet bands with a hard black drop shadow) in 7 PNG sizes plus SVG, installed by `install.sh` (user or `--system`) and removed by `--uninstall`.
- Manual page (`man edith`), installed by `install.sh` and removed by `install.sh --uninstall`.
- `--help` and `--version` command-line options.
- `sudo` support: `install.sh` creates the symlink `sudo` needs to find the command (and removes it on uninstall); under `sudo` the editor reads and saves the invoking user's theme with correct file ownership.

### Fixed
- `install.sh` now finds the manual page wherever it is (`man/<cmd>.1`, `<cmd>.1`, any `*.1`) and warns instead of silently skipping it.

## [0.1.0] - 2026-12-12

### Added
- Terminal text/code editor with Windows Notepad–style shortcuts (`Ctrl+O`, `Ctrl+S`, `Shift+Arrow` selection, undo/redo, clipboard, find, go to line).
- Auto-closing of `()`, `[]` and `{}` with step-over, pair deletion and smart `Enter` between braces.
- 11 Marvel themes (Infinity Ultron, J.A.R.V.I.S., Iron Man, …) with a live-preview menu.
- Lightweight syntax highlighting, detected from the extension, well-known file names or a shebang.
- Markdown highlighting (headings, emphasis, code, fenced blocks, links, lists, quotes, tables).
- `install.sh` (Linux) and `install.ps1` (Windows) installers that create the `edith` command and clean up build files.
