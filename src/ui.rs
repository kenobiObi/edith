//! Affichage : barres, zone d'édition, invites et menu des thèmes.

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, ListState, Paragraph},
    Frame,
};

use crate::{app::*, theme::THEMES, util::*};

impl App {
    // ───── Affichage ─────

    pub(crate) fn ensure_visible(&mut self) {
        let (r, c) = self.cur;
        if r < self.scroll_row {
            self.scroll_row = r;
        } else if r >= self.scroll_row + self.view_h {
            self.scroll_row = r + 1 - self.view_h;
        }
        if c < self.scroll_col {
            self.scroll_col = c;
        } else if c >= self.scroll_col + self.view_w {
            self.scroll_col = c + 1 - self.view_w;
        }
    }

    pub(crate) fn draw(&mut self, f: &mut Frame) {
        let t = self.theme();
        let area = f.area();
        f.render_widget(
            Block::default().style(Style::default().bg(t.bg).fg(t.fg)),
            area,
        );
        let chunks = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

        // Barre de titre
        let bar = Style::default().bg(t.bar_bg).fg(t.bar_fg);
        let name = self
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Sans titre".into());
        let left = format!(
            " ◆ edith │ {}{}",
            name,
            if self.dirty { " ●" } else { "" }
        );
        let right = format!("{} ", t.name);
        f.render_widget(
            Paragraph::new(pad_between(&left, &right, chunks[0].width as usize)).style(bar),
            chunks[0],
        );

        // Zone d'édition
        let nd = digits(self.lines.len()).max(3);
        let gw = nd + 3;
        let ed = chunks[1];
        self.view_h = ed.height as usize;
        self.view_w = (ed.width as usize).saturating_sub(gw).max(1);
        self.ensure_visible();

        let sel = self.sel_range();
        // Markdown: is a fenced code block already open at the first visible line?
        let mut in_fence = self.lang == Lang::Markdown && self.fence_open_before(self.scroll_row);
        let mut rows: Vec<Line> = Vec::with_capacity(self.view_h);
        for y in 0..self.view_h {
            let r = self.scroll_row + y;
            if r >= self.lines.len() {
                rows.push(Line::from(Span::styled(
                    " ".repeat(ed.width as usize),
                    Style::default().bg(t.bg),
                )));
                continue;
            }
            let is_cur = r == self.cur.0;
            let row_bg = if is_cur { t.line_bg } else { t.bg };
            let chars: Vec<char> = self.lines[r].chars().collect();
            let len = chars.len();
            let colors = match self.lang {
                Lang::Plain => vec![t.fg; len],
                Lang::Code { .. } => self.highlight_line(&chars),
                Lang::Markdown => {
                    let (c, open) = self.highlight_markdown(&chars, in_fence);
                    in_fence = open;
                    c
                }
            };
            let gutter = format!(" {:>w$} │", r + 1, w = nd);
            let gstyle = Style::default()
                .fg(if is_cur { t.accent } else { t.gutter })
                .bg(t.bg);
            let mut spans = vec![Span::styled(gutter, gstyle)];

            let mut buf = String::new();
            let mut cur_style: Option<Style> = None;
            for j in 0..self.view_w {
                let col = self.scroll_col + j;
                let ch = chars.get(col).copied().unwrap_or(' ');
                let selected = sel.is_some_and(|(a, b)| {
                    if r < a.0 || r > b.0 {
                        return false;
                    }
                    let start = if r == a.0 { a.1 } else { 0 };
                    let end = if r == b.0 { b.1 } else { len + 1 };
                    col >= start && col < end
                });
                let style = if selected {
                    Style::default().fg(t.sel_fg).bg(t.sel_bg)
                } else {
                    Style::default()
                        .fg(colors.get(col).copied().unwrap_or(t.fg))
                        .bg(row_bg)
                };
                if cur_style != Some(style) {
                    if let Some(s) = cur_style {
                        spans.push(Span::styled(std::mem::take(&mut buf), s));
                    }
                    cur_style = Some(style);
                }
                buf.push(ch);
            }
            if let Some(s) = cur_style {
                spans.push(Span::styled(buf, s));
            }
            rows.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(rows), ed);

        // Barre d'état
        let sel_n = if sel.is_some() {
            format!(" │ {} sél.", self.selected_text().chars().count())
        } else {
            String::new()
        };
        let status_l = format!(
            " Ln {}, Col {} │ {} lignes{}",
            self.cur.0 + 1,
            self.cur.1 + 1,
            self.lines.len(),
            sel_n
        );
        let status_r = format!(
            "UTF-8 │ {} │ Ctrl+T Thèmes ",
            if self.crlf { "CRLF" } else { "LF" }
        );
        f.render_widget(
            Paragraph::new(pad_between(&status_l, &status_r, chunks[2].width as usize)).style(bar),
            chunks[2],
        );

        // Ligne de message / invite
        let base = Style::default().bg(t.bg).fg(t.fg);
        let mut cursor: Option<(u16, u16)> = Some((
            ed.x + (gw + self.cur.1.saturating_sub(self.scroll_col)) as u16,
            ed.y + (self.cur.0.saturating_sub(self.scroll_row)) as u16,
        ));
        let bottom = chunks[3];
        match &self.mode {
            Mode::Edit => {
                let (text, style) = if self.msg.is_empty() {
                    (
                        " ^O Ouvrir  ^S Enreg.  ^F Chercher  ^H Remplacer  ^G Aller à  ^Z Annuler  ^T Thèmes  ^Q Quitter".to_string(),
                        Style::default().fg(t.gutter).bg(t.bg),
                    )
                } else {
                    (
                        format!(" {}", self.msg),
                        Style::default().fg(t.accent).bg(t.bg),
                    )
                };
                f.render_widget(Paragraph::new(text).style(style), bottom);
            }
            Mode::Prompt { kind, input, .. } => {
                let label = match kind {
                    PromptKind::Open => " Ouvrir : ",
                    PromptKind::SaveAs => " Enregistrer sous : ",
                    PromptKind::Find => " Rechercher : ",
                    PromptKind::Goto => " Aller à la ligne : ",
                    PromptKind::ReplaceFind => " Remplacer : ",
                    PromptKind::ReplaceWith => " Remplacer par : ",
                };
                let line = Line::from(vec![
                    Span::styled(label, Style::default().fg(t.accent).bg(t.bg)),
                    Span::styled(input.clone(), base),
                ]);
                f.render_widget(Paragraph::new(line), bottom);
                let x = bottom.x + (clen(label) + clen(input)) as u16;
                cursor = Some((x.min(bottom.x + bottom.width.saturating_sub(1)), bottom.y));
            }
            Mode::Confirm(_) => {
                f.render_widget(
                    Paragraph::new(" Modifications non enregistrées — Enregistrer ?  (O)ui  /  (N)on  /  Échap pour annuler")
                        .style(Style::default().fg(t.accent).bg(t.bg)),
                    bottom,
                );
                cursor = None;
            }
            Mode::Themes { .. } => {
                cursor = None;
            }
            Mode::ReplaceConfirm { replaced } => {
                let done = if *replaced > 0 {
                    format!("   [{replaced} fait(s)]")
                } else {
                    String::new()
                };
                let text = format!(
                    " Remplacer « {} » par « {} » ?  (O)ui  (N)on  (T)ous  Échap = arrêter{done}",
                    self.last_find, self.last_replace
                );
                f.render_widget(
                    Paragraph::new(text).style(Style::default().fg(t.accent).bg(t.bg)),
                    bottom,
                );
                cursor = None;
            }
        }

        // Menu des thèmes
        if let Mode::Themes { sel, .. } = &self.mode {
            let h = (THEMES.len() + 2) as u16;
            let w = 46u16.min(area.width);
            let rect = Rect {
                x: area.x + area.width.saturating_sub(w) / 2,
                y: area.y + area.height.saturating_sub(h) / 2,
                width: w,
                height: h.min(area.height),
            };
            f.render_widget(Clear, rect);
            let items: Vec<ListItem> = THEMES
                .iter()
                .map(|th| {
                    ListItem::new(Line::from(vec![
                        Span::raw(format!(" {:<20}", th.name)),
                        Span::styled("██", Style::default().fg(th.accent)),
                        Span::styled("██", Style::default().fg(th.kw)),
                        Span::styled("██", Style::default().fg(th.string)),
                        Span::styled("██", Style::default().fg(th.num)),
                        Span::styled("██", Style::default().fg(th.func)),
                    ]))
                })
                .collect();
            let list = List::new(items)
                .block(
                    Block::bordered()
                        .title(" Thèmes — ↑↓ Entrée Échap ")
                        .border_style(Style::default().fg(t.accent))
                        .style(Style::default().bg(t.bg).fg(t.fg)),
                )
                .highlight_symbol("▶")
                .highlight_style(Style::default().bg(t.sel_bg).fg(t.sel_fg));
            let mut state = ListState::default().with_selected(Some(*sel));
            f.render_stateful_widget(list, rect, &mut state);
        }

        if let Some(pos) = cursor {
            f.set_cursor_position(pos);
        }
    }
}
