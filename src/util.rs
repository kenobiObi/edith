//! Petites fonctions utilitaires (texte, chemins, langages).

use std::path::{Path, PathBuf};

pub(crate) fn clen(s: &str) -> usize {
    s.chars().count()
}

pub(crate) fn byte_idx(s: &str, col: usize) -> usize {
    s.char_indices().nth(col).map(|(i, _)| i).unwrap_or(s.len())
}

pub(crate) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(crate) fn closer_of(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        _ => None,
    }
}

pub(crate) fn is_closer(c: char) -> bool {
    matches!(c, ')' | ']' | '}')
}

pub(crate) fn digits(mut n: usize) -> usize {
    let mut d = 1;
    while n >= 10 {
        n /= 10;
        d += 1;
    }
    d
}

pub(crate) fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

pub(crate) fn config_file() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    Some(base.join("marvedit").join("theme"))
}

/// (coloration activée, '#' = commentaire)
pub(crate) fn lang_flags(path: Option<&Path>) -> (bool, bool) {
    let ext = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());
    match ext.as_deref() {
        None => (false, false),
        Some("txt") | Some("md") | Some("log") | Some("csv") => (false, false),
        Some("py") | Some("sh") | Some("bash") | Some("toml") | Some("yaml") | Some("yml")
        | Some("rb") | Some("conf") | Some("ini") | Some("pl") | Some("r") => (true, true),
        Some(_) => (true, false),
    }
}

pub(crate) const KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "use", "mod", "struct", "enum", "impl", "trait", "match", "if",
    "else", "for", "while", "loop", "return", "break", "continue", "const", "static", "self",
    "Self", "true", "false", "null", "None", "Some", "Ok", "Err", "def", "class", "import",
    "from", "as", "in", "is", "not", "and", "or", "function", "var", "async", "await", "new",
    "this", "void", "int", "char", "float", "double", "bool", "string", "package", "type",
    "interface", "switch", "case", "default", "try", "catch", "throw", "throws", "final",
    "public", "private", "protected", "where", "dyn", "ref", "move", "unsafe", "extern",
    "crate", "super", "elif", "except", "finally", "with", "lambda", "yield", "pass", "do",
    "then", "fi", "done", "echo", "typedef", "namespace", "using", "template", "struct",
];

pub(crate) fn pad_between(left: &str, right: &str, width: usize) -> String {
    let l = clen(left);
    let r = clen(right);
    if l + r >= width {
        return left.chars().take(width).collect();
    }
    format!("{left}{}{right}", " ".repeat(width - l - r))
}
