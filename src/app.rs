//! État de l'éditeur : tampon, fichiers, sélection, annuler/rétablir, presse-papiers.

use std::{fs, io, path::PathBuf};

use crate::{
    theme::{Theme, THEMES},
    util::*,
};

/// Position (ligne, colonne) — la colonne est comptée en caractères, pas en octets.
pub(crate) type Pos = (usize, usize);

pub(crate) const TAB_WIDTH: usize = 4;

#[derive(Clone)]
pub(crate) struct Snapshot {
    pub(crate) lines: Vec<String>,
    pub(crate) cur: Pos,
    pub(crate) anchor: Option<Pos>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum EditKind {
    None,
    Typing,
    Deleting,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Pending {
    Quit,
    New,
    Open,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum PromptKind {
    Open,
    SaveAs,
    Find,
    Goto,
    ReplaceFind, // "replace what?"
    ReplaceWith, // "replace with?"
}

pub(crate) enum Mode {
    Edit,
    Prompt {
        kind: PromptKind,
        input: String,
        after: Option<Pending>,
    },
    Confirm(Pending),
    /// Interactive replace: the current match is selected and the user is asked what to do.
    ReplaceConfirm {
        replaced: usize,
    },
    Themes {
        sel: usize,
        orig: usize,
    },
}

pub(crate) struct App {
    pub(crate) lines: Vec<String>,
    pub(crate) cur: Pos,
    pub(crate) anchor: Option<Pos>,
    pub(crate) want_col: usize,
    pub(crate) scroll_row: usize,
    pub(crate) scroll_col: usize,
    pub(crate) view_h: usize,
    pub(crate) view_w: usize,

    pub(crate) path: Option<PathBuf>,
    pub(crate) dirty: bool,
    pub(crate) crlf: bool,
    pub(crate) lang: Lang,

    pub(crate) undo: Vec<Snapshot>,
    pub(crate) redo: Vec<Snapshot>,
    pub(crate) prev_edit: EditKind,
    pub(crate) last_edit: EditKind,

    pub(crate) clipboard: Option<arboard::Clipboard>,
    pub(crate) internal_clip: String,

    pub(crate) theme_idx: usize,
    pub(crate) mode: Mode,
    pub(crate) msg: String,
    pub(crate) last_find: String,
    pub(crate) last_replace: String,
    pub(crate) burst: bool,
    pub(crate) quit: bool,
}

impl App {
    pub(crate) fn new() -> Self {
        let mut app = App {
            lines: vec![String::new()],
            cur: (0, 0),
            anchor: None,
            want_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            view_h: 20,
            view_w: 80,
            path: None,
            dirty: false,
            crlf: false,
            lang: Lang::Plain,
            undo: Vec::new(),
            redo: Vec::new(),
            prev_edit: EditKind::None,
            last_edit: EditKind::None,
            clipboard: arboard::Clipboard::new().ok(),
            internal_clip: String::new(),
            theme_idx: 0,
            mode: Mode::Edit,
            msg: String::new(),
            last_find: String::new(),
            last_replace: String::new(),
            burst: false,
            quit: false,
        };
        app.load_theme();
        app
    }

    pub(crate) fn theme(&self) -> &'static Theme {
        &THEMES[self.theme_idx]
    }

    pub(crate) fn load_theme(&mut self) {
        if let Some(p) = config_file() {
            if let Ok(name) = fs::read_to_string(p) {
                if let Some(i) = THEMES.iter().position(|t| t.name == name.trim()) {
                    self.theme_idx = i;
                }
            }
        }
    }

    pub(crate) fn save_theme(&self) {
        if let Some(p) = config_file() {
            if let Some(dir) = p.parent() {
                let _ = fs::create_dir_all(dir);
                give_to_sudo_user(dir);
            }
            let _ = fs::write(&p, self.theme().name);
            give_to_sudo_user(&p);
        }
    }

    // ───── Fichiers ─────

    pub(crate) fn reset_buffer(&mut self) {
        self.lines = vec![String::new()];
        self.cur = (0, 0);
        self.anchor = None;
        self.want_col = 0;
        self.scroll_row = 0;
        self.scroll_col = 0;
        self.path = None;
        self.dirty = false;
        self.crlf = false;
        self.undo.clear();
        self.redo.clear();
        self.last_edit = EditKind::None;
        self.update_lang();
    }

    pub(crate) fn update_lang(&mut self) {
        let first = self.lines.first().map(String::as_str).unwrap_or("");
        self.lang = detect_lang(self.path.as_deref(), first);
    }

    pub(crate) fn open_path(&mut self, path: PathBuf) {
        self.reset_buffer();
        match fs::read(&path) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes).replace('\t', &" ".repeat(TAB_WIDTH));
                self.crlf = text.contains("\r\n");
                let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
                if lines.is_empty() {
                    lines.push(String::new());
                }
                self.lines = lines;
                self.msg = format!("Ouvert : {}", path.display());
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.msg = format!("Nouveau fichier : {}", path.display());
            }
            Err(e) => {
                self.msg = format!("Erreur d'ouverture : {e}");
                self.path = None;
                self.update_lang();
                return;
            }
        }
        self.path = Some(path);
        self.update_lang();
    }

    pub(crate) fn save(&mut self) -> bool {
        let Some(path) = self.path.clone() else {
            self.mode = Mode::Prompt {
                kind: PromptKind::SaveAs,
                input: String::new(),
                after: None,
            };
            return false;
        };
        let eol = if self.crlf { "\r\n" } else { "\n" };
        let mut out = self.lines.join(eol);
        out.push_str(eol);
        match fs::write(&path, out) {
            Ok(()) => {
                self.dirty = false;
                self.msg = format!("Enregistré : {}", path.display());
                true
            }
            Err(e) => {
                self.msg = format!("Erreur d'enregistrement : {e}");
                false
            }
        }
    }

    pub(crate) fn proceed(&mut self, p: Pending) {
        match p {
            Pending::Quit => self.quit = true,
            Pending::New => self.reset_buffer(),
            Pending::Open => {
                self.mode = Mode::Prompt {
                    kind: PromptKind::Open,
                    input: String::new(),
                    after: None,
                }
            }
        }
    }

    pub(crate) fn request(&mut self, p: Pending) {
        if self.dirty {
            self.mode = Mode::Confirm(p);
        } else {
            self.proceed(p);
        }
    }

    // ───── Sélection / texte ─────

    pub(crate) fn sel_range(&self) -> Option<(Pos, Pos)> {
        let a = self.anchor?;
        if a == self.cur {
            return None;
        }
        Some(if a < self.cur {
            (a, self.cur)
        } else {
            (self.cur, a)
        })
    }

    pub(crate) fn selected_text(&self) -> String {
        let Some((a, b)) = self.sel_range() else {
            return String::new();
        };
        if a.0 == b.0 {
            let l = &self.lines[a.0];
            return l[byte_idx(l, a.1)..byte_idx(l, b.1)].to_string();
        }
        let mut out = String::new();
        let first = &self.lines[a.0];
        out.push_str(&first[byte_idx(first, a.1)..]);
        for r in a.0 + 1..b.0 {
            out.push('\n');
            out.push_str(&self.lines[r]);
        }
        out.push('\n');
        let last = &self.lines[b.0];
        out.push_str(&last[..byte_idx(last, b.1)]);
        out
    }

    pub(crate) fn delete_range(&mut self, a: Pos, b: Pos) {
        if a.0 == b.0 {
            let l = &mut self.lines[a.0];
            let (s, e) = (byte_idx(l, a.1), byte_idx(l, b.1));
            l.replace_range(s..e, "");
        } else {
            let tail = {
                let l = &self.lines[b.0];
                l[byte_idx(l, b.1)..].to_string()
            };
            let head_end = byte_idx(&self.lines[a.0], a.1);
            self.lines[a.0].truncate(head_end);
            self.lines[a.0].push_str(&tail);
            self.lines.drain(a.0 + 1..=b.0);
        }
        self.cur = a;
        self.anchor = None;
    }

    pub(crate) fn delete_selection(&mut self) -> bool {
        if let Some((a, b)) = self.sel_range() {
            self.delete_range(a, b);
            true
        } else {
            self.anchor = None;
            false
        }
    }

    /// Insère du texte brut à la position du curseur (sans auto-fermeture ni auto-indentation).
    pub(crate) fn insert_raw(&mut self, text: &str) {
        let text = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', &" ".repeat(TAB_WIDTH));
        let parts: Vec<&str> = text.split('\n').collect();
        let (r, c) = self.cur;
        let bi = byte_idx(&self.lines[r], c);
        let tail = self.lines[r].split_off(bi);
        self.lines[r].push_str(parts[0]);
        if parts.len() == 1 {
            self.lines[r].push_str(&tail);
            self.cur = (r, c + clen(parts[0]));
        } else {
            let mut row = r;
            for p in &parts[1..] {
                row += 1;
                self.lines.insert(row, p.to_string());
            }
            let last_len = clen(parts[parts.len() - 1]);
            self.lines[row].push_str(&tail);
            self.cur = (row, last_len);
        }
    }

    // ───── Annuler / Rétablir ─────

    pub(crate) fn snapshot(&self) -> Snapshot {
        Snapshot {
            lines: self.lines.clone(),
            cur: self.cur,
            anchor: self.anchor,
        }
    }

    pub(crate) fn restore(&mut self, s: Snapshot) {
        self.lines = s.lines;
        self.cur = s.cur;
        self.anchor = s.anchor;
        self.dirty = true;
    }

    /// À appeler avant toute modification. Regroupe les frappes/suppressions consécutives.
    pub(crate) fn begin_edit(&mut self, kind: EditKind) {
        let merge = kind != EditKind::Other && self.prev_edit == kind;
        if !merge {
            let snap = self.snapshot();
            self.undo.push(snap);
            if self.undo.len() > 500 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        self.last_edit = kind;
        self.dirty = true;
    }

    pub(crate) fn undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            let now = self.snapshot();
            self.redo.push(now);
            self.restore(s);
            self.anchor = None;
        } else {
            self.msg = "Rien à annuler".into();
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            let now = self.snapshot();
            self.undo.push(now);
            self.restore(s);
            self.anchor = None;
        } else {
            self.msg = "Rien à rétablir".into();
        }
    }

    // ───── Presse-papiers ─────

    pub(crate) fn set_clip(&mut self, text: String) {
        if let Some(cb) = self.clipboard.as_mut() {
            let _ = cb.set_text(text.clone());
        }
        self.internal_clip = text;
    }

    pub(crate) fn get_clip(&mut self) -> String {
        if let Some(cb) = self.clipboard.as_mut() {
            if let Ok(t) = cb.get_text() {
                return t;
            }
        }
        self.internal_clip.clone()
    }

    pub(crate) fn copy(&mut self) {
        if self.sel_range().is_some() {
            let t = self.selected_text();
            self.set_clip(t);
            self.msg = "Copié".into();
        }
    }

    pub(crate) fn cut(&mut self) {
        if self.sel_range().is_some() {
            let t = self.selected_text();
            self.set_clip(t);
            self.begin_edit(EditKind::Other);
            self.delete_selection();
        }
    }

    pub(crate) fn paste(&mut self) {
        let t = self.get_clip();
        self.paste_text(&t);
    }

    pub(crate) fn paste_text(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        self.begin_edit(EditKind::Other);
        self.delete_selection();
        self.insert_raw(t);
    }
}
