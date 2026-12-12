# Contributing to MarvEdit

Thanks for your interest! Bug reports, ideas and pull requests are welcome.

## Getting started

You need Rust **1.85 or newer** (install it with [rustup](https://rustup.rs); the Cargo packaged by most Linux distributions is too old).

```bash
git clone https://github.com/<your-user>/marvedit.git
cd marvedit
cargo run --release -- some_file.rs
```

## Before opening a pull request

The CI runs the same checks, so run them locally first:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Where things live

| I want to… | File |
|---|---|
| Add or change a keyboard shortcut | `src/input.rs` (`ctrl_shortcut()` for `Ctrl+letter`, `edit_key()` for other keys) |
| Change what an editing action does | `src/editing.rs`, `src/app.rs` |
| Add a theme | `src/theme.rs` (add a line to `THEMES` and bump the array length) |
| Support a new file type / keywords | `src/util.rs` (`detect_lang`, `KEYWORDS`) |
| Change colors for code or Markdown | `src/highlight.rs` |
| Change the layout or status bars | `src/ui.rs` |

If you add or change a shortcut, also update the shortcut table in `README.md` and the hint line in `src/ui.rs`.

## Guidelines

- Write code, comments and documentation in English.
- Keep pull requests focused: one change per PR.
- Add a test when you fix a bug or add behavior that can be tested without a terminal (see the tests in `src/util.rs` and `src/highlight.rs`).
- Add a line to the `Unreleased` section of `CHANGELOG.md`.
