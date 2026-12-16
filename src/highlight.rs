//! Syntax highlighting: generic code (keywords, strings, numbers, comments, brackets) and Markdown.

use ratatui::style::Color;

use crate::{app::*, theme::Theme, util::*};

impl App {
    // ───── Coloration syntaxique (légère) ─────

    pub(crate) fn highlight_line(&self, chars: &[char]) -> Vec<Color> {
        let t = self.theme();
        let hash_comments = matches!(
            self.lang,
            Lang::Code {
                hash_comments: true
            }
        );
        let n = chars.len();
        let mut out = vec![t.fg; n];
        let mut i = 0;
        while i < n {
            let c = chars[i];
            if (c == '/' && i + 1 < n && chars[i + 1] == '/') || (c == '#' && hash_comments) {
                out[i..].fill(t.comment);
                break;
            }
            if c == '"' || (c == '\'' && hash_comments) {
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

    /// True if a fenced code block (``` or ~~~) is open just before line `row`.
    pub(crate) fn fence_open_before(&self, row: usize) -> bool {
        let mut open = false;
        for line in self.lines.iter().take(row) {
            if is_fence_line(line) {
                open = !open;
            }
        }
        open
    }

    /// Markdown highlighting for one line.
    /// `in_fence` tells whether the line is inside a fenced code block; the returned bool is the
    /// fence state for the next line.
    pub(crate) fn highlight_markdown(&self, chars: &[char], in_fence: bool) -> (Vec<Color>, bool) {
        let t = self.theme();
        let n = chars.len();
        let mut out = vec![t.fg; n];
        let ts = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(n);
        if ts == n {
            return (out, in_fence);
        }
        let rest = &chars[ts..];

        // Fenced code blocks
        if starts_with(rest, "```") || starts_with(rest, "~~~") {
            let marker_len = rest.iter().take_while(|c| **c == rest[0]).count();
            out[ts..ts + marker_len].fill(t.accent);
            out[ts + marker_len..].fill(t.ty); // language tag
            return (out, !in_fence);
        }
        if in_fence {
            out.fill(t.string);
            return (out, true);
        }

        // Headings: 1 to 6 '#' followed by a space
        let hashes = rest.iter().take_while(|c| **c == '#').count();
        if (1..=6).contains(&hashes) && rest.get(hashes).is_none_or(|c| *c == ' ') {
            out[ts..ts + hashes].fill(t.accent);
            out[ts + hashes..].fill(t.kw);
            return (out, false);
        }

        // Horizontal rules: ---  ***  ___
        let rule_char = rest[0];
        if matches!(rule_char, '-' | '*' | '_')
            && rest.iter().filter(|c| **c == rule_char).count() >= 3
            && rest.iter().all(|c| *c == rule_char || *c == ' ')
        {
            out[ts..].fill(t.comment);
            return (out, false);
        }

        // Tables
        if rest[0] == '|' {
            let separator = rest.iter().all(|c| matches!(*c, '|' | '-' | ':' | ' '));
            if separator {
                out[ts..].fill(t.comment);
            } else {
                for (i, c) in chars.iter().enumerate() {
                    if *c == '|' {
                        out[i] = t.accent;
                    }
                }
                md_inline(chars, &mut out, ts, t);
                for (i, c) in chars.iter().enumerate() {
                    if *c == '|' {
                        out[i] = t.accent;
                    }
                }
            }
            return (out, false);
        }

        // Block quotes
        if rest[0] == '>' {
            out[ts] = t.accent;
            out[ts + 1..].fill(t.comment);
            md_inline(chars, &mut out, ts + 1, t);
            return (out, false);
        }

        // Lists (bullets, numbered, task lists)
        let mut start = ts;
        if matches!(rest[0], '-' | '*' | '+') && rest.get(1) == Some(&' ') {
            out[ts] = t.accent;
            start = ts + 2;
        } else {
            let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
            if digits > 0
                && matches!(rest.get(digits), Some('.') | Some(')'))
                && rest.get(digits + 1) == Some(&' ')
            {
                out[ts..ts + digits + 1].fill(t.accent);
                start = ts + digits + 2;
            }
        }
        // Task list checkbox: [ ] / [x]
        if start > ts
            && start + 2 < n
            && chars[start] == '['
            && chars[start + 2] == ']'
            && matches!(chars[start + 1], ' ' | 'x' | 'X')
        {
            out[start..start + 3].fill(t.num);
            start += 3;
        }

        md_inline(chars, &mut out, start, t);
        (out, false)
    }
}

fn starts_with(chars: &[char], s: &str) -> bool {
    let mut it = chars.iter();
    s.chars().all(|c| it.next() == Some(&c))
}

fn is_fence_line(line: &str) -> bool {
    let l = line.trim_start();
    l.starts_with("```") || l.starts_with("~~~")
}

/// Finds the first index `>= from` where `chars[i] == c`.
fn find_char(chars: &[char], from: usize, c: char) -> Option<usize> {
    (from..chars.len()).find(|&i| chars[i] == c)
}

/// Inline Markdown: `code`, **bold**, *italic*, [links](url) and ![images](url).
fn md_inline(chars: &[char], out: &mut [Color], from: usize, t: &Theme) {
    let n = chars.len();
    let mut i = from;
    while i < n {
        let c = chars[i];
        match c {
            '\\' => i += 2, // escaped character
            '`' => match find_char(chars, i + 1, '`') {
                Some(j) => {
                    out[i..=j].fill(t.string);
                    i = j + 1;
                }
                None => i += 1,
            },
            '*' | '_' => {
                // Bold: **text** or __text__
                if chars.get(i + 1) == Some(&c)
                    && !chars.get(i + 2).is_none_or(|x| x.is_whitespace())
                {
                    let close =
                        (i + 3..n.saturating_sub(1)).find(|&k| chars[k] == c && chars[k + 1] == c);
                    if let Some(k) = close {
                        out[i..k + 2].fill(t.num);
                        i = k + 2;
                        continue;
                    }
                }
                // Italic: *text* or _text_ (underscores inside words, like snake_case, are ignored)
                let word_before = i > from && is_word(chars[i - 1]);
                let ok_open = !chars
                    .get(i + 1)
                    .is_none_or(|x| x.is_whitespace() || *x == c);
                if ok_open && !(c == '_' && word_before) {
                    let close = (i + 2..n).find(|&k| {
                        chars[k] == c
                            && !chars[k - 1].is_whitespace()
                            && !(c == '_' && chars.get(k + 1).is_some_and(|x| is_word(*x)))
                    });
                    if let Some(k) = close {
                        out[i..=k].fill(t.ty);
                        i = k + 1;
                        continue;
                    }
                }
                i += 1;
            }
            '[' | '!' => {
                let open = if c == '!' && chars.get(i + 1) == Some(&'[') {
                    i + 1
                } else {
                    i
                };
                if chars[open] != '[' {
                    i += 1;
                    continue;
                }
                let close = find_char(chars, open + 1, ']');
                let link = close.and_then(|cl| {
                    if chars.get(cl + 1) == Some(&'(') {
                        find_char(chars, cl + 2, ')').map(|end| (cl, end))
                    } else {
                        None
                    }
                });
                match link {
                    Some((cl, end)) => {
                        out[i..=open].fill(t.accent); // [ or ![
                        out[open + 1..cl].fill(t.func); // link text
                        out[cl..=cl + 1].fill(t.accent); // ](
                        out[cl + 2..end].fill(t.comment); // url
                        out[end] = t.accent; // )
                        i = end + 1;
                    }
                    None => i += 1,
                }
            }
            _ => i += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::THEMES;

    fn md(line: &str, in_fence: bool) -> (Vec<Color>, bool) {
        let mut app = App::new();
        app.theme_idx = 0;
        app.lang = Lang::Markdown;
        let chars: Vec<char> = line.chars().collect();
        app.highlight_markdown(&chars, in_fence)
    }

    #[test]
    fn heading() {
        let t = &THEMES[0];
        let (c, _) = md("## Title", false);
        assert_eq!(c[0], t.accent);
        assert_eq!(c[1], t.accent);
        assert_eq!(c[3], t.kw);
        // "#hashtag" is not a heading
        assert_eq!(md("#hashtag", false).0[0], t.fg);
    }

    #[test]
    fn fenced_code_block_toggles_state() {
        let t = &THEMES[0];
        let (c, open) = md("```rust", false);
        assert!(open);
        assert_eq!(c[0], t.accent);
        assert_eq!(c[3], t.ty);
        let (c, open) = md("let x = 1; # not a heading", true);
        assert!(open);
        assert!(c.iter().all(|x| *x == t.string));
        let (_, open) = md("```", true);
        assert!(!open);
    }

    #[test]
    fn inline_styles() {
        let t = &THEMES[0];
        let (c, _) = md("a `code` b **bold** c *it* d", false);
        assert_eq!(c[2], t.string); // `
        assert_eq!(c[5], t.string); // d in code
        assert_eq!(c[11], t.num); // first * of **bold**
        assert_eq!(c[22], t.ty); // *it*
        assert_eq!(c[20], t.fg); // plain "c"
        assert_eq!(c[0], t.fg);
    }

    #[test]
    fn links_and_images() {
        let t = &THEMES[0];
        let (c, _) = md("[text](http://x.y)", false);
        assert_eq!(c[0], t.accent);
        assert_eq!(c[1], t.func);
        assert_eq!(c[5], t.accent); // ]
        assert_eq!(c[7], t.comment); // url
        assert_eq!(c[17], t.accent); // )
        let (c, _) = md("![alt](img.png)", false);
        assert_eq!(c[0], t.accent);
        assert_eq!(c[2], t.func);
    }

    #[test]
    fn lists_quotes_rules_tables() {
        let t = &THEMES[0];
        assert_eq!(md("- item", false).0[0], t.accent);
        assert_eq!(md("  1. item", false).0[2], t.accent);
        assert_eq!(md("- [x] done", false).0[2], t.num);
        assert_eq!(md("> quote", false).0[0], t.accent);
        assert_eq!(md("> quote", false).0[3], t.comment);
        assert_eq!(md("---", false).0[1], t.comment);
        assert_eq!(md("| a | b |", false).0[0], t.accent);
        assert_eq!(md("|---|---|", false).0[2], t.comment);
    }

    #[test]
    fn snake_case_and_unclosed_markers_are_left_alone() {
        let t = &THEMES[0];
        let (c, _) = md("my_var_name and 2 * 3 * 4", false);
        assert!(c.iter().all(|x| *x == t.fg));
        let (c, _) = md("an *unclosed emphasis", false);
        assert!(c.iter().all(|x| *x == t.fg));
    }
}
