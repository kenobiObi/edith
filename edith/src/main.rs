//! edith — éditeur de texte/code en mode terminal (TUI).
//! Raccourcis façon Notepad, thèmes Marvel (Infinity Ultron, J.A.R.V.I.S., ...).

mod app;
mod editing;
mod highlight;
mod input;
mod theme;
mod ui;
mod util;

use std::{io, path::PathBuf};

use ratatui::{
    crossterm::{
        event::{self, DisableBracketedPaste, EnableBracketedPaste, Event},
        execute,
    },
    DefaultTerminal,
};

use app::App;

// ───────────────────────────── Programme ─────────────────────────────

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| app.draw(f))?;
        if app.quit {
            return Ok(());
        }
        let ev = event::read()?;
        // Si d'autres événements attendent déjà, c'est un collage « en rafale » :
        // on désactive alors l'auto-fermeture et l'auto-indentation.
        app.burst = event::poll(std::time::Duration::ZERO)?;
        match ev {
            Event::Key(k) => app.on_key(k),
            Event::Paste(s) => app.on_paste(&s),
            _ => {}
        }
    }
}

const HELP: &str = "\
edith - terminal text/code editor with Notepad-style shortcuts

Usage:
  {name} [FILE]        open FILE (created on first save if it does not exist)
  {name} --help        show this help
  {name} --version     show the version

Press Ctrl+T for the theme menu and Ctrl+Q to quit.
Run `man edith` for the full list of shortcuts.";

/// Name the program was started as (`edith` once installed).
fn program_name() -> String {
    std::env::args()
        .next()
        .and_then(|a| {
            std::path::Path::new(&a)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "edith".into())
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut file = None;
    match args.next().as_deref() {
        Some("-h") | Some("--help") => {
            println!("{}", HELP.replace("{name}", &program_name()));
            return Ok(());
        }
        Some("-V") | Some("--version") => {
            println!("edith {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--") => file = args.next(),
        Some(opt) if opt.starts_with('-') && opt.len() > 1 => {
            eprintln!("{}: unknown option '{opt}'", program_name());
            eprintln!("Try '{} --help'.", program_name());
            std::process::exit(2);
        }
        Some(path) => file = Some(path.to_string()),
        None => {}
    }

    let mut app = App::new();
    if let Some(p) = file {
        app.open_path(PathBuf::from(p));
    }
    let mut terminal = ratatui::init();
    let _ = execute!(io::stdout(), EnableBracketedPaste);
    let res = run(&mut terminal, &mut app);
    let _ = execute!(io::stdout(), DisableBracketedPaste);
    ratatui::restore();
    res
}
