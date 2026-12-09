//! MarvEdit — éditeur de texte/code en mode terminal (TUI).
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

fn main() -> io::Result<()> {
    let mut app = App::new();
    if let Some(p) = std::env::args().nth(1) {
        app.open_path(PathBuf::from(p));
    }
    let mut terminal = ratatui::init();
    let _ = execute!(io::stdout(), EnableBracketedPaste);
    let res = run(&mut terminal, &mut app);
    let _ = execute!(io::stdout(), DisableBracketedPaste);
    ratatui::restore();
    res
}
