//! Coloration syntaxique légère (mots-clés, chaînes, nombres, commentaires, délimiteurs).

use ratatui::style::Color;

use crate::{app::*, util::*};

impl App {
    // ───── Coloration syntaxique (légère) ─────

    pub(crate) fn highlight_line(&self, chars: &[char]) -> Vec<Color> {
        let t = self.theme();
        let n = chars.len();
        let mut out = vec![t.fg; n];
        let mut i = 0;
        while i < n {
            let c = chars[i];
            if (c == '/' && i + 1 < n && chars[i + 1] == '/')
                || (c == '#' && self.hash_comments)
            {
                out[i..].fill(t.comment);
                break;
            }
            if c == '"' || (c == '\'' && self.hash_comments) {
                let q = c;
                let mut j = i + 1;
                while j < n && chars[j] != q {
                    if chars[j] == '\\' {
                        j += 1;
                    }
                    j += 1;
                }
                let end = (j + 1).min(n);
                out[i..end].fill(t.string);
                i = end;
                continue;
            }
            if c == '\'' {
                // littéral caractère : 'a' ou '\n'
                if i + 2 < n && chars[i + 2] == '\'' {
                    out[i..i + 3].fill(t.string);
                    i += 3;
                    continue;
                }
                if i + 3 < n && chars[i + 1] == '\\' && chars[i + 3] == '\'' {
                    out[i..i + 4].fill(t.string);
                    i += 4;
                    continue;
                }
            }
            if matches!(c, '(' | ')' | '[' | ']' | '{' | '}') {
                out[i] = t.accent;
                i += 1;
                continue;
            }
            if c.is_ascii_digit() && (i == 0 || !is_word(chars[i - 1])) {
                let mut j = i;
                while j < n && (chars[j].is_alphanumeric() || chars[j] == '_' || chars[j] == '.') {
                    j += 1;
                }
                out[i..j].fill(t.num);
                i = j;
                continue;
            }
            if is_word(c) {
                let mut j = i;
                while j < n && is_word(chars[j]) {
                    j += 1;
                }
                let word: String = chars[i..j].iter().collect();
                let color = if KEYWORDS.contains(&word.as_str()) {
                    t.kw
                } else if chars.get(j) == Some(&'(') || chars.get(j) == Some(&'!') {
                    t.func
                } else if c.is_uppercase() {
                    t.ty
                } else {
                    t.fg
                };
                out[i..j].fill(color);
                i = j;
                continue;
            }
            i += 1;
        }
        out
    }

}
