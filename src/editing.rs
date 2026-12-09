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
            let col = if dy > 0 { clen(&self.lines[self.cur.0]) } else { 0 };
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
        let prev = if c > 0 { chars.get(c - 1).copied() } else { None };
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
            let pair = closer_of(chars[c - 1]).is_some() && closer_of(chars[c - 1]) == chars.get(c).copied();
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

    pub(crate) fn find_next(&mut self) {
        if self.last_find.is_empty() {
            self.open_prompt(PromptKind::Find);
            return;
        }
        let q: Vec<char> = self.last_find.chars().map(lower).collect();
        let n = self.lines.len();
        let start = self.cur;
        for k in 0..=n {
            let r = (start.0 + k) % n;
            let chars: Vec<char> = self.lines[r].chars().map(lower).collect();
            let from = if k == 0 { start.1 } else { 0 };
            if q.len() > chars.len() || from + q.len() > chars.len() {
                continue;
            }
            for i in from..=chars.len() - q.len() {
                if chars[i..i + q.len()] == q[..] {
                    self.anchor = Some((r, i));
                    self.cur = (r, i + q.len());
                    return;
                }
            }
        }
        self.msg = format!("Introuvable : « {} »", self.last_find);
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
        let input = if kind == PromptKind::Find {
            if self.sel_range().is_some() && !self.selected_text().contains('\n') {
                self.selected_text()
            } else {
                self.last_find.clone()
            }
        } else {
            String::new()
        };
        self.mode = Mode::Prompt {
            kind,
            input,
            after: None,
        };
    }

}
