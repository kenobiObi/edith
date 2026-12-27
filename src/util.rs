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
        '"' => Some('"'),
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

/// Home directory of the user who ran `sudo`, read from `/etc/passwd`.
/// Under `sudo`, `HOME` usually points to `/root`, so the theme would not be found.
#[cfg(unix)]
fn sudo_user_home() -> Option<PathBuf> {
    let user = std::env::var("SUDO_USER").ok()?;
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    passwd.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        (fields.len() >= 6 && fields[0] == user).then(|| PathBuf::from(fields[5]))
    })
}

#[cfg(not(unix))]
fn sudo_user_home() -> Option<PathBuf> {
    None
}

/// Path of the file storing the selected theme. Under `sudo` it is the invoking user's file.
pub(crate) fn config_file() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| sudo_user_home().map(|h| h.join(".config")))
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    Some(base.join("edith").join("theme"))
}

/// When running through `sudo`, hand a file we just created back to the invoking user,
/// otherwise it would stay owned by root and the user could not update it later.
#[cfg(unix)]
pub(crate) fn give_to_sudo_user(path: &Path) {
    let id = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u32>().ok());
    if let (Some(uid), Some(gid)) = (id("SUDO_UID"), id("SUDO_GID")) {
        let _ = std::os::unix::fs::chown(path, Some(uid), Some(gid));
    }
}

#[cfg(not(unix))]
pub(crate) fn give_to_sudo_user(_path: &Path) {}

/// Files recognised by name: `Path::extension()` is `None` for dotfiles such as `.bashrc`,
/// and for names like `Makefile`, so they cannot be detected by extension.
const HASH_COMMENT_NAMES: &[&str] = &[
    ".bashrc",
    ".bash_profile",
    ".bash_aliases",
    ".bash_logout",
    ".zshrc",
    ".zprofile",
    ".zshenv",
    ".profile",
    ".gitignore",
    ".gitconfig",
    ".gitattributes",
    ".env",
    ".editorconfig",
    "makefile",
    "dockerfile",
    "pkgbuild",
    "cmakelists.txt",
];

/// How a buffer is highlighted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Lang {
    /// No highlighting.
    Plain,
    /// Generic source code. `hash_comments`: `#` starts a comment (shell, Python, TOML, ...).
    Code {
        hash_comments: bool,
    },
    Markdown,
}

/// Picks the highlighting mode from the file name / extension.
/// `first_line` is used to detect shebang scripts (`#!/bin/bash`, `#!/usr/bin/env python3`).
pub(crate) fn detect_lang(path: Option<&Path>, first_line: &str) -> Lang {
    let hash = Lang::Code {
        hash_comments: true,
    };
    if first_line.starts_with("#!") {
        return hash;
    }
    let name = path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .map(|n| n.to_lowercase());
    if let Some(n) = name.as_deref() {
        if HASH_COMMENT_NAMES.contains(&n) {
            return hash;
        }
    }
    let ext = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());
    match ext.as_deref() {
        None => Lang::Plain,
        Some("md") | Some("markdown") => Lang::Markdown,
        Some("txt") | Some("log") | Some("csv") => Lang::Plain,
        Some("py") | Some("sh") | Some("bash") | Some("zsh") | Some("toml") | Some("yaml")
        | Some("yml") | Some("rb") | Some("conf") | Some("ini") | Some("pl") | Some("r")
        | Some("mk") => hash,
        Some(_) => Lang::Code {
            hash_comments: false,
        },
    }
}

pub(crate) const KEYWORDS: &[&str] = &[
    "fn",
    "let",
    "mut",
    "pub",
    "use",
    "mod",
    "struct",
    "enum",
    "impl",
    "trait",
    "match",
    "if",
    "else",
    "for",
    "while",
    "loop",
    "return",
    "break",
    "continue",
    "const",
    "static",
    "self",
    "Self",
    "true",
    "false",
    "null",
    "None",
    "Some",
    "Ok",
    "Err",
    "def",
    "class",
    "import",
    "from",
    "as",
    "in",
    "is",
    "not",
    "and",
    "or",
    "function",
    "var",
    "async",
    "await",
    "new",
    "this",
    "void",
    "int",
    "char",
    "float",
    "double",
    "bool",
    "string",
    "package",
    "type",
    "interface",
    "switch",
    "case",
    "default",
    "try",
    "catch",
    "throw",
    "throws",
    "final",
    "public",
    "private",
    "protected",
    "where",
    "dyn",
    "ref",
    "move",
    "unsafe",
    "extern",
    "crate",
    "super",
    "elif",
    "except",
    "finally",
    "with",
    "lambda",
    "yield",
    "pass",
    "do",
    "then",
    "fi",
    "done",
    "echo",
    "typedef",
    "namespace",
    "using",
    "template",
    "struct",
];

pub(crate) fn pad_between(left: &str, right: &str, width: usize) -> String {
    let l = clen(left);
    let r = clen(right);
    if l + r >= width {
        return left.chars().take(width).collect();
    }
    format!("{left}{}{right}", " ".repeat(width - l - r))
}

/// Replaces every non-overlapping, case-insensitive occurrence of `find` (already lowercased
/// with [`lower`]) in `line`. Returns the new line and the number of replacements.
pub(crate) fn replace_in_line(line: &str, find: &[char], with: &str) -> (String, usize) {
    if find.is_empty() {
        return (line.to_string(), 0);
    }
    let chars: Vec<char> = line.chars().collect();
    let lowered: Vec<char> = chars.iter().map(|c| lower(*c)).collect();
    let mut out = String::with_capacity(line.len());
    let mut count = 0;
    let mut i = 0;
    while i < chars.len() {
        if i + find.len() <= chars.len() && lowered[i..i + find.len()] == *find {
            out.push_str(with);
            count += 1;
            i += find.len();
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: Lang = Lang::Code {
        hash_comments: true,
    };
    const CODE: Lang = Lang::Code {
        hash_comments: false,
    };

    #[test]
    fn dotfiles_are_highlighted_with_hash_comments() {
        assert_eq!(detect_lang(Some(Path::new("/home/u/.bashrc")), ""), HASH);
        assert_eq!(detect_lang(Some(Path::new(".zshrc")), ""), HASH);
        assert_eq!(detect_lang(Some(Path::new("Makefile")), ""), HASH);
    }

    #[test]
    fn shebang_enables_highlighting_without_extension() {
        assert_eq!(
            detect_lang(Some(Path::new("script")), "#!/usr/bin/env bash"),
            HASH
        );
        assert_eq!(detect_lang(None, "#!/bin/sh"), HASH);
    }

    #[test]
    fn markdown_is_detected() {
        assert_eq!(
            detect_lang(Some(Path::new("README.md")), ""),
            Lang::Markdown
        );
        assert_eq!(
            detect_lang(Some(Path::new("notes.MARKDOWN")), ""),
            Lang::Markdown
        );
    }

    #[test]
    fn extensions_still_work() {
        assert_eq!(detect_lang(Some(Path::new("a.rs")), ""), CODE);
        assert_eq!(detect_lang(Some(Path::new("a.sh")), ""), HASH);
        assert_eq!(detect_lang(Some(Path::new("notes.txt")), ""), Lang::Plain);
        assert_eq!(detect_lang(Some(Path::new("README")), "hello"), Lang::Plain);
        assert_eq!(detect_lang(None, ""), Lang::Plain);
    }

    fn q(s: &str) -> Vec<char> {
        s.chars().map(lower).collect()
    }

    #[test]
    fn replace_in_line_is_case_insensitive_and_non_overlapping() {
        assert_eq!(
            replace_in_line("Foo foo FOO", &q("foo"), "x"),
            ("x x x".to_string(), 3)
        );
        assert_eq!(
            replace_in_line("aaaa", &q("aa"), "b"),
            ("bb".to_string(), 2)
        );
        assert_eq!(
            replace_in_line("héllo Hé", &q("hé"), "e"),
            ("ello e".to_string(), 2)
        );
    }

    #[test]
    fn replace_in_line_edge_cases() {
        assert_eq!(replace_in_line("abc", &q("x"), "y"), ("abc".to_string(), 0));
        assert_eq!(replace_in_line("abc", &q(""), "y"), ("abc".to_string(), 0));
        assert_eq!(replace_in_line("abc", &q("b"), ""), ("ac".to_string(), 1));
        // the replacement may contain the searched text without looping forever
        assert_eq!(replace_in_line("a", &q("a"), "aa"), ("aa".to_string(), 1));
    }
}
