//! Thèmes Marvel : palettes de couleurs de l'interface et de la coloration syntaxique.

use ratatui::style::Color;

pub(crate) const fn hex(v: u32) -> Color {
    Color::Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub(crate) struct Theme {
    pub(crate) name: &'static str,
    pub(crate) bg: Color,
    pub(crate) fg: Color,
    pub(crate) accent: Color,
    pub(crate) kw: Color,
    pub(crate) string: Color,
    pub(crate) num: Color,
    pub(crate) comment: Color,
    pub(crate) func: Color,
    pub(crate) ty: Color,
    pub(crate) sel_bg: Color,
    pub(crate) sel_fg: Color,
    pub(crate) line_bg: Color,
    pub(crate) gutter: Color,
    pub(crate) bar_bg: Color,
    pub(crate) bar_fg: Color,
}

impl Theme {
    #[allow(clippy::too_many_arguments)]
    const fn new(
        name: &'static str,
        bg: u32,
        fg: u32,
        accent: u32,
        kw: u32,
        string: u32,
        num: u32,
        comment: u32,
        func: u32,
        ty: u32,
        sel_bg: u32,
        sel_fg: u32,
        line_bg: u32,
        gutter: u32,
        bar_bg: u32,
        bar_fg: u32,
    ) -> Self {
        Theme {
            name,
            bg: hex(bg),
            fg: hex(fg),
            accent: hex(accent),
            kw: hex(kw),
            string: hex(string),
            num: hex(num),
            comment: hex(comment),
            func: hex(func),
            ty: hex(ty),
            sel_bg: hex(sel_bg),
            sel_fg: hex(sel_fg),
            line_bg: hex(line_bg),
            gutter: hex(gutter),
            bar_bg: hex(bar_bg),
            bar_fg: hex(bar_fg),
        }
    }
}

//                          nom                  bg        fg        accent    kw        string    num       comment   func      type      sel_bg    sel_fg    line_bg   gutter    bar_bg    bar_fg
#[rustfmt::skip] // keep the aligned palette table readable
pub(crate) static THEMES: [Theme; 11] = [
    // Infinity Ultron : métal gunmetal, œil cramoisi, 6 Pierres d'Infinité en couleurs de syntaxe
    Theme::new("Infinity Ultron",   0x0a0a0f, 0xd5d8de, 0xe3172e, 0xb15cff, 0x3ddc97, 0xffd60a, 0x5b6070, 0x3da5ff, 0xff6b3d, 0x5a0f1a, 0xffffff, 0x14141c, 0x4a4f5e, 0x240b12, 0xff5a6e),
    // J.A.R.V.I.S. : HUD doré/jaune d'Iron Man, touches cyan
    Theme::new("J.A.R.V.I.S.",      0x07101a, 0xe6eef5, 0xffc01f, 0xffc400, 0x4fd8ff, 0xff8a3d, 0x4b6a7a, 0xffe066, 0x7fe9ff, 0x5c4600, 0xfff4cc, 0x0d1a28, 0x6b5a1e, 0x2a2100, 0xffd85c),
    Theme::new("Iron Man",          0x120808, 0xf1e6d3, 0xf2b705, 0xe02b2b, 0xf5c542, 0xff8c42, 0x7a5c4a, 0xffd77a, 0xff6f59, 0x6b1414, 0xffffff, 0x1d0e0e, 0x7a4b3a, 0x8a0f0f, 0xffd54a),
    Theme::new("Captain America",   0x0b1230, 0xeef2ff, 0xe63946, 0xe63946, 0x9ec5ff, 0xffd166, 0x5b6a9a, 0x5aa9ff, 0xff8fa0, 0x28408a, 0xffffff, 0x111a40, 0x4a5a99, 0x1f3b9c, 0xffffff),
    Theme::new("Hulk",              0x0f1410, 0xe2efdc, 0x7bd13f, 0xb47aff, 0xa8e063, 0xff9f5a, 0x56695a, 0x9be564, 0xd0a0ff, 0x3d1f66, 0xffffff, 0x151d16, 0x4d6b4d, 0x2f5a1c, 0xe8ffd8),
    Theme::new("Thor",              0x0c0f1a, 0xe6ebff, 0x4cc9f0, 0xffd60a, 0xb8c0ff, 0xf28482, 0x5a6385, 0x7ee0ff, 0xff9e00, 0x2a3f7a, 0xffffff, 0x121728, 0x4a5580, 0x6b0f1a, 0xffe9a8),
    Theme::new("Black Panther",     0x07060b, 0xe4def2, 0x9d4edd, 0xc77dff, 0x9fe7d1, 0xe0aaff, 0x5a4f73, 0xb8c0ff, 0xc0c4d6, 0x3c1a63, 0xffffff, 0x100d18, 0x4a3f66, 0x24103d, 0xd9b8ff),
    Theme::new("Thanos",            0x120a1e, 0xeadff5, 0xf5c518, 0xc77dff, 0xffd166, 0xff6b6b, 0x6a4f86, 0xf5c518, 0x4dd0e1, 0x4a1d7a, 0xffffff, 0x1a0f2a, 0x6a4f86, 0x3a1466, 0xf5c518),
    Theme::new("Doctor Strange",    0x120c08, 0xf3e6d0, 0xff8a00, 0xe63946, 0xffc857, 0x3ddc84, 0x7a6247, 0xff9f1c, 0xff6b6b, 0x6b3300, 0xffffff, 0x1c130c, 0x7a5a34, 0x5a1414, 0xffb347),
    Theme::new("Spider-Man",        0x0a0c18, 0xeaeefc, 0xe62429, 0xe62429, 0x6ea8ff, 0xffd166, 0x555c80, 0x3d7bff, 0xff7a85, 0x1f3a8a, 0xffffff, 0x10142a, 0x4a5280, 0xb3121a, 0xffffff),
    Theme::new("Loki",              0x07110c, 0xe0eadf, 0x2fbf71, 0xf2c14e, 0x7ee081, 0xffe08a, 0x4a6b55, 0x5ef0a0, 0xe9b44c, 0x1f5a3a, 0xffffff, 0x0d1a13, 0x3d6b4d, 0x14472b, 0xf2c14e),
];
