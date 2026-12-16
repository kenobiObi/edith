//! Gestion du clavier : raccourcis (style Notepad), invites, confirmations, menu des thèmes.

use std::path::PathBuf;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::{app::*, theme::THEMES, util::*};

impl App {
    // ───── Clavier ─────

    pub(crate) fn on_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        self.msg.clear();
        let mode = std::mem::replace(&mut self.mode, Mode::Edit);
        match mode {
            Mode::Edit => self.edit_key(key),
            Mode::Prompt { kind, input, after } => self.prompt_key(key, kind, input, after),
            Mode::Confirm(p) => self.confirm_key(key, p),
            Mode::Themes { sel, orig } => self.themes_key(key, sel, orig),
            Mode::ReplaceConfirm { replaced } => self.replace_key(key, replaced),
        }
    }

    pub(crate) fn on_paste(&mut self, s: &str) {
        match &mut self.mode {
            Mode::Edit => {
                self.prev_edit = self.last_edit;
                self.last_edit = EditKind::None;
                self.paste_text(s);
                self.want_col = self.cur.1;
            }
            Mode::Prompt { input, .. } => {
                if let Some(l) = s.lines().next() {
                    input.push_str(l);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn edit_key(&mut self, key: KeyEvent) {
        self.prev_edit = self.last_edit;
        self.last_edit = EditKind::None;

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        // AltGr (clavier AZERTY sous Windows) = Ctrl+Alt : c'est de la saisie, pas un raccourci.
        let altgr = ctrl && alt;
        let vertical = matches!(
            key.code,
            KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown
        );
        let page = self.view_h.max(1) as isize;
        let last = self.lines.len() - 1;

        match key.code {
            KeyCode::Char(c) if ctrl && !alt => self.ctrl_shortcut(c, shift),
            KeyCode::Char(c) if altgr || (!ctrl && !alt) => self.type_char(c),
            KeyCode::Enter => self.newline(),
            KeyCode::Tab => self.tab(),
            KeyCode::BackTab => self.untab(),
            KeyCode::Backspace => {
                if ctrl || alt {
                    self.delete_word_back()
                } else {
                    self.backspace()
                }
            }
            KeyCode::Delete => {
                if ctrl || alt {
                    self.delete_word_fwd()
                } else {
                    self.delete()
                }
            }
            KeyCode::Left => self.move_left(shift, ctrl),
            KeyCode::Right => self.move_right(shift, ctrl),
            KeyCode::Up => self.move_vert(-1, shift),
            KeyCode::Down => self.move_vert(1, shift),
            KeyCode::PageUp => self.move_vert(-page, shift),
            KeyCode::PageDown => self.move_vert(page, shift),
            KeyCode::Home => {
                let p = if ctrl { (0, 0) } else { (self.cur.0, 0) };
                self.move_to(p, shift);
            }
            KeyCode::End => {
                let p = if ctrl {
                    (last, clen(&self.lines[last]))
                } else {
                    (self.cur.0, clen(&self.lines[self.cur.0]))
                };
                self.move_to(p, shift);
            }
            KeyCode::Esc => self.anchor = None,
            KeyCode::F(2) => self.open_themes(),
            KeyCode::F(3) => self.find_next(),
            KeyCode::F(12) => self.open_save_as(),
            _ => {}
        }
        if !vertical {
            self.want_col = self.cur.1;
        }
    }

    pub(crate) fn ctrl_shortcut(&mut self, c: char, shift: bool) {
        let shift = shift || c.is_ascii_uppercase();
        match c.to_ascii_lowercase() {
            'q' => self.request(Pending::Quit),
            'n' => self.request(Pending::New),
            'o' => self.request(Pending::Open),
            's' => {
                if shift {
                    self.open_save_as();
                } else {
                    self.save();
                }
            }
            'z' => {
                if shift {
                    self.redo()
                } else {
                    self.undo()
                }
            }
            'y' => self.redo(),
            'x' => self.cut(),
            'c' => self.copy(),
            'v' => self.paste(),
            'a' => self.select_all(),
            'f' => self.open_prompt(PromptKind::Find),
            // Ctrl+H is "Replace" in Notepad; Ctrl+R is an alias (some terminals send Ctrl+H for Backspace)
            'h' | 'r' => self.open_prompt(PromptKind::ReplaceFind),
            'g' => self.open_prompt(PromptKind::Goto),
            't' => self.open_themes(),
            _ => {}
        }
    }

    pub(crate) fn open_save_as(&mut self) {
        self.mode = Mode::Prompt {
            kind: PromptKind::SaveAs,
            input: self
                .path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            after: None,
        };
    }

    pub(crate) fn open_themes(&mut self) {
        self.mode = Mode::Themes {
            sel: self.theme_idx,
            orig: self.theme_idx,
        };
    }

    pub(crate) fn prompt_key(
        &mut self,
        key: KeyEvent,
        kind: PromptKind,
        mut input: String,
        after: Option<Pending>,
    ) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => return,
            KeyCode::Enter => {
                match kind {
                    PromptKind::Open => {
                        if !input.trim().is_empty() {
                            self.open_path(PathBuf::from(input.trim()));
                        }
                    }
                    PromptKind::SaveAs => {
                        if !input.trim().is_empty() {
                            self.path = Some(PathBuf::from(input.trim()));
                            self.update_lang();
                            if self.save() {
                                if let Some(p) = after {
                                    self.proceed(p);
                                }
                            }
                        }
                    }
                    PromptKind::Find => {
                        self.last_find = input;
                        self.find_next();
                    }
                    PromptKind::Goto => self.goto_line(&input),
                    PromptKind::ReplaceFind => {
                        if input.is_empty() {
                            self.msg = "Rien à remplacer".into();
                        } else {
                            self.last_find = input;
                            self.open_prompt(PromptKind::ReplaceWith);
                        }
                    }
                    PromptKind::ReplaceWith => {
                        self.last_replace = input;
                        self.start_replace();
                    }
                }
                return;
            }
            KeyCode::Backspace => {
                input.pop();
            }
            KeyCode::Char('u') if ctrl => input.clear(),
            KeyCode::Char(c) if !ctrl || key.modifiers.contains(KeyModifiers::ALT) => input.push(c),
            _ => {}
        }
        self.mode = Mode::Prompt { kind, input, after };
    }

    pub(crate) fn confirm_key(&mut self, key: KeyEvent, p: Pending) {
        match key.code {
            KeyCode::Char('o') | KeyCode::Char('O') | KeyCode::Char('y') | KeyCode::Char('Y') => {
                if self.path.is_none() {
                    self.mode = Mode::Prompt {
                        kind: PromptKind::SaveAs,
                        input: String::new(),
                        after: Some(p),
                    };
                } else if self.save() {
                    self.proceed(p);
                }
            }
            KeyCode::Char('n') | KeyCode::Char('N') => {
                self.dirty = false;
                self.proceed(p);
            }
            _ => {}
        }
    }

    pub(crate) fn themes_key(&mut self, key: KeyEvent, mut sel: usize, orig: usize) {
        let n = THEMES.len();
        match key.code {
            KeyCode::Esc => {
                self.theme_idx = orig;
                return;
            }
            KeyCode::Enter => {
                self.save_theme();
                self.msg = format!("Thème : {}", self.theme().name);
                return;
            }
            KeyCode::Up => sel = (sel + n - 1) % n,
            KeyCode::Down => sel = (sel + 1) % n,
            KeyCode::Home => sel = 0,
            KeyCode::End => sel = n - 1,
            _ => {}
        }
        self.theme_idx = sel; // aperçu en direct
        self.mode = Mode::Themes { sel, orig };
    }

    /// Keys while an interactive replace is running (the current match is selected).
    pub(crate) fn replace_key(&mut self, key: KeyEvent, replaced: usize) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => self.finish_replace(replaced),
            KeyCode::Enter
            | KeyCode::Char('o')
            | KeyCode::Char('O')
            | KeyCode::Char('y')
            | KeyCode::Char('Y') => self.replace_step(replaced, true),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Char(' ') => {
                self.replace_step(replaced, false)
            }
            KeyCode::Char('t') | KeyCode::Char('T') | KeyCode::Char('a') | KeyCode::Char('A') => {
                let n = self.replace_all(replaced == 0);
                self.finish_replace(replaced + n);
            }
            _ => self.mode = Mode::ReplaceConfirm { replaced },
        }
    }
}
