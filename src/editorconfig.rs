//! The `.editorconfig` files of a project (https://editorconfig.org): what
//! they say of one file, from the folders above it.

use std::path::Path;

use crate::tabs::{Encoding, LineEnding};

/// What the `.editorconfig` files say of a file; `None` where they are silent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Settings {
    pub spaces: Option<bool>,
    /// Columns of a level of indentation.
    pub indent_size: Option<usize>,
    /// Columns of a tab.
    pub tab_width: Option<usize>,
    pub ending: Option<LineEnding>,
    pub encoding: Option<Encoding>,
    pub trim_trailing_whitespace: Option<bool>,
    pub final_newline: Option<bool>,
}

/// The properties as written, the nearest and latest winning.
#[derive(Default)]
struct Raw(std::collections::HashMap<String, String>);

impl Settings {
    /// How the file is indented, `base` filling what is not said; `None`
    /// when nothing is said of it.
    pub fn indent(&self, base: (bool, usize)) -> Option<(bool, usize)> {
        if self.spaces.is_none() && self.indent_size.is_none() && self.tab_width.is_none() {
            return None;
        }
        let spaces = self.spaces.unwrap_or(base.0);
        // With tabs, a level is one tab: its width is what shows.
        let width = if spaces {
            self.indent_size.or(self.tab_width)
        } else {
            self.tab_width.or(self.indent_size)
        };
        Some((spaces, width.unwrap_or(base.1)))
    }

    fn from_raw(raw: Raw) -> Self {
        let get = |key: &str| raw.0.get(key).map(String::as_str);
        let flag = |key: &str| match get(key) {
            Some("true") => Some(true),
            Some("false") => Some(false),
            _ => None,
        };
        let columns = |key: &str| {
            get(key)
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|n| (1..=16).contains(n))
        };
        Settings {
            spaces: match get("indent_style") {
                Some("space") => Some(true),
                Some("tab") => Some(false),
                _ => None,
            },
            indent_size: columns("indent_size"),
            tab_width: columns("tab_width"),
            ending: match get("end_of_line") {
                Some("lf") => Some(LineEnding::Lf),
                Some("crlf") => Some(LineEnding::Crlf),
                _ => None,
            },
            encoding: match get("charset") {
                Some("utf-8") => Some(Encoding::Utf8),
                Some("utf-8-bom") => Some(Encoding::Utf8Bom),
                Some("utf-16le") => Some(Encoding::Utf16Le),
                Some("utf-16be") => Some(Encoding::Utf16Be),
                Some("latin1") => Some(Encoding::Latin1),
                _ => None,
            },
            trim_trailing_whitespace: flag("trim_trailing_whitespace"),
            final_newline: flag("insert_final_newline"),
        }
    }
}

/// What the `.editorconfig` files from the folder of `path` up to the first
/// that says `root = true` say of it.
pub fn for_path(path: &Path) -> Settings {
    // Nearest first, applied the other way around.
    let mut files = Vec::new();
    for dir in path.ancestors().skip(1) {
        let Ok(text) = std::fs::read_to_string(dir.join(".editorconfig")) else {
            continue;
        };
        let root = is_root(&text);
        files.push((dir, text));
        if root {
            break;
        }
    }
    let mut raw = Raw::default();
    for (dir, text) in files.iter().rev() {
        let Ok(relative) = path.strip_prefix(dir) else {
            continue;
        };
        apply(
            &mut raw,
            text,
            &relative.to_string_lossy().replace('\\', "/"),
        );
    }
    let mut said = Settings::from_raw(raw);
    // What the project file leaves to `.editorconfig` is its to say.
    if let Some(project) = crate::project_file::of(path) {
        said.spaces = said.spaces.or(project.spaces());
        if said.indent_size.is_none() && said.tab_width.is_none() {
            said.indent_size = project.size();
            said.tab_width = project.size();
        }
    }
    said
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with(['#', ';']))
}

fn property(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once('=')?;
    Some((key.trim().to_lowercase(), value.trim().to_lowercase()))
}

/// `root = true` stands before the first section.
fn is_root(text: &str) -> bool {
    lines(text)
        .take_while(|l| !l.starts_with('['))
        .filter_map(property)
        .any(|(key, value)| key == "root" && value == "true")
}

/// The properties of the sections that match `relative`, in order.
fn apply(raw: &mut Raw, text: &str, relative: &str) {
    let mut matching = false;
    for line in lines(text) {
        if let Some(glob) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            matching = matches(glob, relative);
        } else if matching {
            if let Some((key, value)) = property(line) {
                if value == "unset" {
                    raw.0.remove(&key);
                } else {
                    raw.0.insert(key, value);
                }
            }
        }
    }
}

/// Whether a section's pattern names the file at `relative` (from the folder
/// of the `.editorconfig`). Without a `/`, it matches at any depth.
fn matches(glob: &str, relative: &str) -> bool {
    let anywhere = !glob.contains('/');
    let glob = glob.strip_prefix('/').unwrap_or(glob);
    let prefix = if anywhere { "^(?:.*/)?" } else { "^" };
    regex::Regex::new(&format!("{prefix}{}$", to_regex(glob))).is_ok_and(|r| r.is_match(relative))
}

fn to_regex(glob: &str) -> String {
    let chars: Vec<char> = glob.chars().collect();
    let mut out = String::new();
    let mut braces = 0;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' if chars.get(i + 1) == Some(&'*') => {
                // `a/**/b` names `a/b` too.
                if chars.get(i + 2) == Some(&'/') {
                    out.push_str("(?:.*/)?");
                    i += 2;
                } else {
                    out.push_str(".*");
                    i += 1;
                }
            }
            '*' => out.push_str("[^/]*"),
            '?' => out.push_str("[^/]"),
            '[' => match chars[i + 1..].iter().position(|c| *c == ']') {
                Some(len) => {
                    let mut set: String = chars[i + 1..i + 1 + len].iter().collect();
                    let negated = set.starts_with('!');
                    if negated {
                        set.remove(0);
                    }
                    out.push('[');
                    if negated {
                        out.push('^');
                    }
                    out.push_str(&set.replace('\\', "\\\\").replace('[', "\\["));
                    out.push(']');
                    i += len + 1;
                }
                None => out.push_str("\\["),
            },
            '{' => {
                // `{1..3}` is a range of numbers, `{a,b}` a choice.
                let end = chars[i + 1..].iter().position(|c| *c == '}');
                let range = end.and_then(|len| {
                    let inside: String = chars[i + 1..i + 1 + len].iter().collect();
                    let (a, b) = inside.split_once("..")?;
                    let (a, b) = (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?);
                    (b - a < 1000 && a <= b).then_some((a, b, len))
                });
                match range {
                    Some((a, b, len)) => {
                        let all: Vec<String> = (a..=b).map(|n| n.to_string()).collect();
                        out.push_str(&format!("(?:{})", all.join("|")));
                        i += len + 1;
                    }
                    None => {
                        braces += 1;
                        out.push_str("(?:");
                    }
                }
            }
            '}' if braces > 0 => {
                braces -= 1;
                out.push(')');
            }
            ',' if braces > 0 => out.push('|'),
            '\\' if i + 1 < chars.len() => {
                i += 1;
                out.push_str(&regex::escape(&chars[i].to_string()));
            }
            c => out.push_str(&regex::escape(&c.to_string())),
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patterns_of_the_sections_name_files() {
        for (glob, path, expected) in [
            ("*", "a/b/c.rs", true),
            ("*.rs", "src/main.rs", true),
            ("*.rs", "main.rsx", false),
            ("Makefile", "deep/Makefile", true),
            ("*.{js,ts}", "a.ts", true),
            ("*.{js,ts}", "a.rs", false),
            ("lib/**.js", "lib/a/b.js", true),
            ("lib/*.js", "lib/a/b.js", false),
            ("lib/**/b.js", "lib/b.js", true),
            ("/top.txt", "top.txt", true),
            ("/top.txt", "sub/top.txt", false),
            ("file{1..3}.c", "file2.c", true),
            ("file{1..3}.c", "file4.c", false),
            ("[!a]?.md", "bc.md", true),
            ("[!a]?.md", "ac.md", false),
        ] {
            assert_eq!(matches(glob, path), expected, "{glob} {path}");
        }
    }

    #[test]
    fn the_nearest_file_and_the_last_section_win_up_to_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write(".editorconfig", "[*]\ncharset = latin1\n");
        write(
            "p/.editorconfig",
            "root = true\n# a comment\n[*]\nindent_style = space\nindent_size = 2\n\
             end_of_line = CRLF\ninsert_final_newline = true\n[*.go]\nindent_style = tab\n\
             tab_width = 8\n",
        );
        write(
            "p/sub/.editorconfig",
            "[*]\nindent_size = 3\ntrim_trailing_whitespace = true\nend_of_line = unset\n",
        );
        let at = |path: &str| for_path(&dir.path().join(path));
        let top = at("p/a.rs");
        assert_eq!(top.indent((false, 4)), Some((true, 2)));
        assert_eq!(top.ending, Some(LineEnding::Crlf));
        assert_eq!(top.final_newline, Some(true));
        assert_eq!(top.encoding, None, "above the root, nothing is read");
        let sub = at("p/sub/a.rs");
        assert_eq!(sub.indent((false, 4)), Some((true, 3)));
        assert_eq!(sub.trim_trailing_whitespace, Some(true));
        assert_eq!(sub.ending, None);
        assert_eq!(at("p/main.go").indent((true, 4)), Some((false, 8)));
        assert_eq!(at("other.rs").indent((true, 4)), None);
    }

    #[test]
    fn the_project_file_fills_what_editorconfig_leaves_open() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write(
            ".ardoise/project.json",
            r#"{"indent_style":"space","indent_size":2}"#,
        );
        let file = dir.path().join("a.rs");
        assert_eq!(for_path(&file).indent((false, 4)), Some((true, 2)));
        // `.editorconfig` says it first.
        write(".editorconfig", "[*]\nindent_style = tab\ntab_width = 8\n");
        assert_eq!(for_path(&file).indent((true, 4)), Some((false, 8)));
    }
}
