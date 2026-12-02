//! The settings a project brings with it, in `.ardoise/project.json` at its
//! root, to commit with it: the indentation, the formatter of a language and
//! what the linters do (the Lint plugin reads its own part). What the user
//! chose for the project in the Preferences comes first, then `.editorconfig`
//! for the indentation; this file says what they leave open.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// The folder of the file, and its name.
pub const FILE: &str = ".ardoise/project.json";

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Project {
    /// `"space"` or `"tab"`.
    pub indent_style: Option<String>,
    /// Columns of a level of indentation, or of a tab.
    pub indent_size: Option<usize>,
    /// The formatter of a language: the id of the language → the id of the
    /// tool (`"rust": "rustfmt"`).
    pub formatters: BTreeMap<String, String>,
}

impl Project {
    pub fn spaces(&self) -> Option<bool> {
        match self.indent_style.as_deref() {
            Some("space") => Some(true),
            Some("tab") => Some(false),
            _ => None,
        }
    }

    pub fn size(&self) -> Option<usize> {
        self.indent_size.filter(|n| (1..=16).contains(n))
    }
}

/// The settings of the project a file belongs to: the nearest
/// `.ardoise/project.json` above it (not past the home folder). A file that
/// cannot be read as one says nothing.
pub fn of(file: &Path) -> Option<Project> {
    let home = dirs::home_dir();
    for dir in file.ancestors().skip(1).take(30) {
        if Some(dir) == home.as_deref() {
            return None;
        }
        if let Ok(text) = std::fs::read_to_string(dir.join(FILE)) {
            return serde_json::from_str(&text).ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(text: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".ardoise")).unwrap();
        std::fs::write(dir.path().join(FILE), text).unwrap();
        std::fs::create_dir_all(dir.path().join("src/deep")).unwrap();
        let file = dir.path().join("src/deep/a.rs");
        (dir, file)
    }

    #[test]
    fn the_nearest_file_above_says_what_the_project_wants() {
        let (_dir, file) =
            project(r#"{"indent_style":"space","indent_size":2,"formatters":{"rust":"rustfmt"}}"#);
        let p = of(&file).unwrap();
        assert_eq!((p.spaces(), p.size()), (Some(true), Some(2)));
        assert_eq!(p.formatters["rust"], "rustfmt");
    }

    #[test]
    fn what_is_not_a_project_file_or_not_sensible_says_nothing() {
        let (_dir, file) = project("not json");
        assert!(of(&file).is_none());
        let (_dir, file) = project(r#"{"indent_style":"wide","indent_size":99}"#);
        let p = of(&file).unwrap();
        assert_eq!((p.spaces(), p.size()), (None, None));
        assert!(of(Path::new("/nowhere/at/all.rs")).is_none());
    }
}
