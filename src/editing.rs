//! Édition : déplacements, saisie (auto-fermeture), suppression, indentation, recherche.

use crate::{app::*, util::*};

impl App {
    // ───── Déplacements ─────

    pub(crate) fn move_to(&mut self, p: Pos, extend: bool) {
        if extend {
            if self.anchor.is_none() {
                self.anchor = Some(self.cur);
            }
        } else {
            self.anchor = None;
        }
        self.cur = p;
        if self.anchor == Some(self.cur) {
            self.anchor = None;
        }
    }

    pub(crate) fn word_left(&self, (r, c): Pos) -> Pos {
        if c == 0 {
            return if r > 0 {
                (r - 1, clen(&self.lines[r - 1]))
            } else {
                (0, 0)
            };
        }
        let chars: Vec<char> = self.lines[r].chars().collect();
        let mut i = c.min(chars.len());
        while i > 0 && chars[i - 1].is_whitespace() {
            i -= 1;
        }
        if i > 0 {
            let w = is_word(chars[i - 1]);
            while i > 0 && !chars[i - 1].is_whitespace() && is_word(chars[i - 1]) == w {
                i -= 1;
            }
        }
        (r, i)
    }

    pub(crate) fn word_right(&self, (r, c): Pos) -> Pos {
        let chars: Vec<char> = self.lines[r].chars().collect();
        let n = chars.len();
        if c >= n {
            return if r + 1 < self.lines.len() {
                (r + 1, 0)
            } else {
                (r, n)
            };
        }
        let mut i = c;
        if !chars[i].is_whitespace() {
            let w = is_word(chars[i]);
            while i < n && !chars[i].is_whitespace() && is_word(chars[i]) == w {
                i += 1;
            }
        }
        while i < n && chars[i].is_whitespace() {
            i += 1;
        }
        (r, i)
    }

    pub(crate) fn move_left(&mut self, extend: bool, word: bool) {
        if !extend && !word {
            if let Some((a, _)) = self.sel_range() {
                self.cur = a;
                self.anchor = None;
                return;
            }
        }
        let p = if word {
            self.word_left(self.cur)
        } else if self.cur.1 > 0 {
            (self.cur.0, self.cur.1 - 1)
        } else if self.cur.0 > 0 {
            (self.cur.0 - 1, clen(&self.lines[self.cur.0 - 1]))
        } else {
            (0, 0)
        };
        self.move_to(p, extend);
    }

    pub(crate) fn move_right(&mut self, extend: bool, word: bool) {
        if !extend && !word {
            if let Some((_, b)) = self.sel_range() {
                self.cur = b;
                self.anchor = None;
                return;
            }
        }
        let len = clen(&self.lines[self.cur.0]);
        let p = if word {
            self.word_right(self.cur)
        } else if self.cur.1 < len {
            (self.cur.0, self.cur.1 + 1)
        } else if self.cur.0 + 1 < self.lines.len() {
            (self.cur.0 + 1, 0)
        } else {
            self.cur
        };
        self.move_to(p, extend);
    }

    pub(crate) fn move_vert(&mut self, dy: isize, extend: bool) {
        let last = self.lines.len() as isize - 1;
        let r = self.cur.0 as isize;
        let nr = (r + dy).clamp(0, last);
        if nr == r {
            // Aux bords du document : aller au début / à la fin de ligne
            let col = if dy > 0 {
                clen(&self.lines[self.cur.0])
            } else {
                0
            };
            self.want_col = col;
            self.move_to((self.cur.0, col), extend);
            return;
        }
        let nr = nr as usize;
        let col = self.want_col.min(clen(&self.lines[nr]));
        self.move_to((nr, col), extend);
    }

    pub(crate) fn select_all(&mut self) {
        let last = self.lines.len() - 1;
        self.anchor = Some((0, 0));
        self.cur = (last, clen(&self.lines[last]));
    }

    // ───── Édition ─────

    pub(crate) fn type_char(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        let has_sel = self.sel_range().is_some();

        // Entourer la sélection avec ( [ {
        if let (Some(cl), Some((a, b)), false) = (closer_of(c), self.sel_range(), self.burst) {
            self.begin_edit(EditKind::Other);
            let text = self.selected_text();
            self.delete_range(a, b);
            self.insert_raw(&format!("{c}{text}{cl}"));
            self.anchor = Some((a.0, a.1 + 1));
            self.cur.1 -= 1;
            return;
        }

        if has_sel {
            self.begin_edit(EditKind::Other);
            self.delete_selection();
        } else {
            // Enjamber un caractère fermant déjà présent
            if is_closer(c) && !self.burst {
                let next = self.lines[self.cur.0].chars().nth(self.cur.1);
                if next == Some(c) {
                    self.cur.1 += 1;
                    return;
                }
            }
        }

        // Auto-fermeture
        if let (Some(cl), false) = (closer_of(c), self.burst) {
            let next = self.lines[self.cur.0].chars().nth(self.cur.1);
            let ok = match next {
                None => true,
                Some(n) => n.is_whitespace() || is_closer(n),
            };
            if ok {
                if !has_sel {
                    self.begin_edit(EditKind::Other);
                }
                self.insert_raw(&format!("{c}{cl}"));
                self.cur.1 -= 1;
                return;
            }
        }

        if !has_sel {
            self.begin_edit(EditKind::Typing);
        }
        let mut buf = [0u8; 4];
        self.insert_raw(c.encode_utf8(&mut buf));
    }

    pub(crate) fn newline(&mut self) {
        self.begin_edit(EditKind::Other);
        self.delete_selection();
        let (r, c) = self.cur;
        let chars: Vec<char> = self.lines[r].chars().collect();
        let indent: String = chars.iter().take_while(|ch| **ch == ' ').collect();
        if self.burst {
            self.insert_raw("\n");
            return;
        }
        let prev = if c > 0 {
            chars.get(c - 1).copied()
        } else {
            None
        };
        let next = chars.get(c).copied();
        let opener = prev.and_then(closer_of);
        if opener.is_some() && opener == next {
            // Entre deux délimiteurs : { | }  →  bloc indenté
            let pad = " ".repeat(TAB_WIDTH);
            self.insert_raw(&format!("\n{indent}{pad}\n{indent}"));
            self.cur = (r + 1, indent.len() + TAB_WIDTH);
        } else if opener.is_some() {
            self.insert_raw(&format!("\n{indent}{}", " ".repeat(TAB_WIDTH)));
        } else {
            self.insert_raw(&format!("\n{indent}"));
        }
    }

    pub(crate) fn backspace(&mut self) {
        if self.sel_range().is_some() {
            self.begin_edit(EditKind::Other);
            self.delete_selection();
            return;
        }
        let (r, c) = self.cur;
        if r == 0 && c == 0 {
            return;
        }
        self.begin_edit(EditKind::Deleting);
        if c > 0 {
            let chars: Vec<char> = self.lines[r].chars().collect();
            let pair = closer_of(chars[c - 1]).is_some()
                && closer_of(chars[c - 1]) == chars.get(c).copied();
            let l = &mut self.lines[r];
            let s = byte_idx(l, c - 1);
            let e = byte_idx(l, if pair { c + 1 } else { c });
            l.replace_range(s..e, "");
            self.cur.1 = c - 1;
        } else {
            let line = self.lines.remove(r);
            let plen = clen(&self.lines[r - 1]);
            self.lines[r - 1].push_str(&line);
            self.cur = (r - 1, plen);
        }
    }

    pub(crate) fn delete(&mut self) {
        if self.sel_range().is_some() {
            self.begin_edit(EditKind::Other);
            self.delete_selection();
            return;
        }
        let (r, c) = self.cur;
        let len = clen(&self.lines[r]);
        if c < len {
            self.begin_edit(EditKind::Deleting);
            let l = &mut self.lines[r];
            let s = byte_idx(l, c);
            let e = byte_idx(l, c + 1);
            l.replace_range(s..e, "");
        } else if r + 1 < self.lines.len() {
            self.begin_edit(EditKind::Deleting);
            let next = self.lines.remove(r + 1);
            self.lines[r].push_str(&next);
        }
    }

    pub(crate) fn delete_word_back(&mut self) {
        if self.sel_range().is_some() {
            return self.backspace();
        }
        let a = self.word_left(self.cur);
        if a != self.cur {
            self.begin_edit(EditKind::Other);
            let b = self.cur;
            self.delete_range(a, b);
        }
    }

    pub(crate) fn delete_word_fwd(&mut self) {
        if self.sel_range().is_some() {
            return self.delete();
        }
        let b = self.word_right(self.cur);
        if b != self.cur {
            self.begin_edit(EditKind::Other);
            let a = self.cur;
            self.delete_range(a, b);
        }
    }

    /// Plage de lignes concernée par une indentation de bloc.
    pub(crate) fn block_rows(&self) -> (usize, usize) {
        match self.sel_range() {
            Some((a, b)) => {
                let end = if b.1 == 0 && b.0 > a.0 { b.0 - 1 } else { b.0 };
                (a.0, end)
            }
            None => (self.cur.0, self.cur.0),
        }
    }

    pub(crate) fn tab(&mut self) {
        if self.sel_range().is_some() {
            let (r0, r1) = self.block_rows();
            self.begin_edit(EditKind::Other);
            let pad = " ".repeat(TAB_WIDTH);
            for r in r0..=r1 {
                self.lines[r].insert_str(0, &pad);
            }
            if let Some(a) = self.anchor.as_mut() {
                if (r0..=r1).contains(&a.0) {
                    a.1 += TAB_WIDTH;
                }
            }
            if (r0..=r1).contains(&self.cur.0) {
                self.cur.1 += TAB_WIDTH;
            }
        } else {
            self.begin_edit(EditKind::Typing);
            let n = TAB_WIDTH - (self.cur.1 % TAB_WIDTH);
            self.insert_raw(&" ".repeat(n));
        }
    }

    pub(crate) fn untab(&mut self) {
        let (r0, r1) = self.block_rows();
        self.begin_edit(EditKind::Other);
        let mut removed = vec![0usize; r1 - r0 + 1];
        for r in r0..=r1 {
            let n = self.lines[r]
                .chars()
                .take(TAB_WIDTH)
                .take_while(|c| *c == ' ')
                .count();
            self.lines[r].drain(..n);
            removed[r - r0] = n;
        }
        let adj = |p: &mut Pos| {
            if (r0..=r1).contains(&p.0) {
                p.1 = p.1.saturating_sub(removed[p.0 - r0]);
            }
        };
        if let Some(a) = self.anchor.as_mut() {
            adj(a);
        }
        adj(&mut self.cur);
    }

    // ───── Recherche / aller à ─────

    /// The search text as lowercase characters (searches are case-insensitive).
    fn query_chars(&self) -> Vec<char> {
        self.last_find.chars().map(lower).collect()
    }

    /// First match of `q` (already lowercased) at or after `from`, without wrapping around.
    pub(crate) fn find_forward(&self, q: &[char], from: Pos) -> Option<(Pos, Pos)> {
        if q.is_empty() {
            return None;
        }
        for r in from.0..self.lines.len() {
            let chars: Vec<char> = self.lines[r].chars().map(lower).collect();
            let start = if r == from.0 { from.1 } else { 0 };
            if chars.len() < q.len() || start + q.len() > chars.len() {
                continue;
            }
            for i in start..=chars.len() - q.len() {
                if chars[i..i + q.len()] == *q {
                    return Some(((r, i), (r, i + q.len())));
                }
            }
        }
        None
    }

    pub(crate) fn find_next(&mut self) {
        if self.last_find.is_empty() {
            self.open_prompt(PromptKind::Find);
            return;
        }
        let q = self.query_chars();
        let found = self
            .find_forward(&q, self.cur)
            .or_else(|| self.find_forward(&q, (0, 0)));
        match found {
            Some((a, b)) => {
                self.anchor = Some(a);
                self.cur = b;
            }
            None => self.msg = format!("Introuvable : « {} »", self.last_find),
        }
    }

    // ───── Replace ─────

    /// Starts an interactive replace session (`last_find` → `last_replace`) on the first match.
    pub(crate) fn start_replace(&mut self) {
        if self.last_find.is_empty() {
            self.msg = "Rien à remplacer".into();
            return;
        }
        let q = self.query_chars();
        // Start at the beginning of the selection so a match that is already selected is included
        let from = self.sel_range().map(|(a, _)| a).unwrap_or(self.cur);
        let found = self
            .find_forward(&q, from)
            .or_else(|| self.find_forward(&q, (0, 0)));
        match found {
            Some((a, b)) => {
                self.anchor = Some(a);
                self.cur = b;
                self.mode = Mode::ReplaceConfirm { replaced: 0 };
            }
            None => self.msg = format!("Introuvable : « {} »", self.last_find),
        }
    }

    /// Replaces the selected match (when `replace`) or skips it, then selects the next one.
    /// The whole session is a single undo step.
    pub(crate) fn replace_step(&mut self, mut replaced: usize, replace: bool) {
        if replace {
            if let Some((a, b)) = self.sel_range() {
                if replaced == 0 {
                    self.begin_edit(EditKind::Other);
                } else {
                    self.dirty = true;
                }
                self.delete_range(a, b);
                let with = self.last_replace.clone();
                self.insert_raw(&with);
                replaced += 1;
            }
        }
        let q = self.query_chars();
        match self.find_forward(&q, self.cur) {
            Some((a, b)) => {
                self.anchor = Some(a);
                self.cur = b;
                self.mode = Mode::ReplaceConfirm { replaced };
            }
            None => self.finish_replace(replaced),
        }
    }

    /// Replaces every occurrence in the whole document. `checkpoint`: start a new undo step
    /// (false when a replace session already did). Returns the number of replacements.
    pub(crate) fn replace_all(&mut self, checkpoint: bool) -> usize {
        let q = self.query_chars();
        let mut total = 0;
        let new_lines: Vec<String> = self
            .lines
            .iter()
            .map(|l| {
                let (s, n) = replace_in_line(l, &q, &self.last_replace);
                total += n;
                s
            })
            .collect();
        if total == 0 {
            return 0;
        }
        if checkpoint {
            self.begin_edit(EditKind::Other);
        } else {
            self.dirty = true;
        }
        self.lines = new_lines;
        self.anchor = None;
        self.cur.0 = self.cur.0.min(self.lines.len() - 1);
        self.cur.1 = self.cur.1.min(clen(&self.lines[self.cur.0]));
        total
    }

    pub(crate) fn finish_replace(&mut self, count: usize) {
        self.anchor = None;
        self.mode = Mode::Edit;
        self.msg = match count {
            0 => "Aucun remplacement".into(),
            1 => "1 remplacement".into(),
            n => format!("{n} remplacements"),
        };
    }

    pub(crate) fn goto_line(&mut self, s: &str) {
        match s.trim().parse::<usize>() {
            Ok(n) if n >= 1 => {
                let r = (n - 1).min(self.lines.len() - 1);
                self.anchor = None;
                self.cur = (r, 0);
            }
            _ => self.msg = "Numéro de ligne invalide".into(),
        }
    }

    pub(crate) fn open_prompt(&mut self, kind: PromptKind) {
        let input = match kind {
            // Prefill with the selection (if it is on one line), otherwise with the last search
            PromptKind::Find | PromptKind::ReplaceFind => {
                if self.sel_range().is_some() && !self.selected_text().contains('\n') {
                    self.selected_text()
                } else {
                    self.last_find.clone()
                }
            }
            PromptKind::ReplaceWith => self.last_replace.clone(),
            _ => String::new(),
        };
        self.mode = Mode::Prompt {
            kind,
            input,
            after: None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(text: &[&str], find: &str, with: &str) -> App {
        let mut app = App::new();
        app.lines = text.iter().map(|s| s.to_string()).collect();
        app.last_find = find.into();
        app.last_replace = with.into();
        app
    }

    fn in_session(app: &App) -> bool {
        matches!(app.mode, Mode::ReplaceConfirm { .. })
    }

    #[test]
    fn find_forward_does_not_wrap() {
        let app = app_with(&["abc", "xabc"], "abc", "");
        let q = app.query_chars();
        assert_eq!(app.find_forward(&q, (0, 0)), Some(((0, 0), (0, 3))));
        assert_eq!(app.find_forward(&q, (0, 1)), Some(((1, 1), (1, 4))));
        assert_eq!(app.find_forward(&q, (1, 2)), None);
    }

    #[test]
    fn replace_all_replaces_everywhere_in_one_undo_step() {
        let mut app = app_with(&["Foo bar foo", "no match", "FOO"], "foo", "x");
        assert_eq!(app.replace_all(true), 3);
        assert_eq!(app.lines, vec!["x bar x", "no match", "x"]);
        assert!(app.dirty);
        app.undo();
        assert_eq!(app.lines, vec!["Foo bar foo", "no match", "FOO"]);
    }

    #[test]
    fn replace_all_without_match_changes_nothing() {
        let mut app = app_with(&["abc"], "zzz", "x");
        assert_eq!(app.replace_all(true), 0);
        assert!(!app.dirty);
        assert!(app.undo.is_empty());
    }

    #[test]
    fn interactive_replace_one_by_one_with_skip() {
        let mut app = app_with(&["a1 a2 a3"], "a", "b");
        app.start_replace();
        assert!(in_session(&app));
        assert_eq!(app.sel_range(), Some(((0, 0), (0, 1))));
        app.replace_step(0, true); // replace first
        assert_eq!(app.lines[0], "b1 a2 a3");
        app.replace_step(1, false); // skip second
        assert_eq!(app.sel_range(), Some(((0, 6), (0, 7))));
        app.replace_step(1, true); // replace third -> no more matches -> session ends
        assert_eq!(app.lines[0], "b1 a2 b3");
        assert!(!in_session(&app));
        assert_eq!(app.msg, "2 remplacements");
        // the whole session is a single undo step
        app.undo();
        assert_eq!(app.lines[0], "a1 a2 a3");
    }

    #[test]
    fn replacement_containing_the_search_text_terminates() {
        let mut app = app_with(&["a a"], "a", "aa");
        app.start_replace();
        app.replace_step(0, true);
        app.replace_step(1, true);
        assert_eq!(app.lines[0], "aa aa");
        assert!(!in_session(&app));
    }

    #[test]
    fn replace_all_after_some_single_replacements_keeps_one_undo_step() {
        let mut app = app_with(&["a a a a"], "a", "b");
        app.start_replace();
        app.replace_step(0, true); // 1 replaced
        let n = app.replace_all(false);
        assert_eq!(n, 3);
        assert_eq!(app.lines[0], "b b b b");
        app.undo();
        assert_eq!(app.lines[0], "a a a a");
    }

    #[test]
    fn start_replace_wraps_to_matches_before_the_cursor() {
        let mut app = app_with(&["x", "needle"], "needle", "n");
        app.cur = (1, 6); // after the only match
        app.start_replace();
        assert!(in_session(&app));
        assert_eq!(app.sel_range(), Some(((1, 0), (1, 6))));
    }

    #[test]
    fn nothing_found_does_not_start_a_session() {
        let mut app = app_with(&["abc"], "zzz", "x");
        app.start_replace();
        assert!(!in_session(&app));
        assert!(app.msg.starts_with("Introuvable"));
    }
}
