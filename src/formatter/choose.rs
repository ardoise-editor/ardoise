//! Which formatter formats a file: the choice made for its project, else
//! the one the project is set up for, else the general choice.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::catalog::{self, Language, NONE};

/// Why a formatter is the one used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// Chosen for this project.
    ProjectChoice,
    /// The project has what sets it up: the file that says so.
    ProjectFile(String),
    /// Chosen for the language.
    Preference,
    /// Nothing says: the usual one.
    Usual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// The id of a tool, [`catalog::SERVER`] or [`NONE`].
    Use { tool: &'static str, why: Why },
    /// The project is set up for several, and no choice says which.
    Several(Vec<&'static str>),
}

/// The folders from the file's up, as far as the tools themselves look; the
/// home folder is the last.
fn up_from(dir: &Path) -> impl Iterator<Item = &Path> {
    let home = dirs::home_dir();
    let mut past_home = false;
    dir.ancestors().take(30).take_while(move |folder| {
        if past_home {
            return false;
        }
        past_home = Some(*folder) == home.as_deref();
        true
    })
}

/// The names of the files that are a tool's configuration.
fn config_files(tool: &str) -> &'static [&'static str] {
    match tool {
        "prettier" => &[
            ".prettierrc",
            ".prettierrc.json",
            ".prettierrc.json5",
            ".prettierrc.yaml",
            ".prettierrc.yml",
            ".prettierrc.toml",
            ".prettierrc.js",
            ".prettierrc.cjs",
            ".prettierrc.mjs",
            ".prettierrc.ts",
            "prettier.config.js",
            "prettier.config.cjs",
            "prettier.config.mjs",
            "prettier.config.ts",
        ],
        "biome" => &["biome.json", "biome.jsonc"],
        "dprint" => &[
            "dprint.json",
            "dprint.jsonc",
            ".dprint.json",
            ".dprint.jsonc",
        ],
        "ruff" => &["ruff.toml", ".ruff.toml"],
        "rustfmt" => &["rustfmt.toml", ".rustfmt.toml"],
        "clang-format" => &[".clang-format", "_clang-format"],
        "stylua" => &["stylua.toml", ".stylua.toml"],
        "taplo" => &["taplo.toml", ".taplo.toml"],
        // Reads the indentation of the project's `.editorconfig`.
        "shfmt" => &[".editorconfig"],
        _ => &[],
    }
}

/// The package that brings a tool, in a `package.json`.
fn package_of(tool: &str) -> Option<&'static str> {
    match tool {
        "prettier" => Some("prettier"),
        "biome" => Some("@biomejs/biome"),
        "dprint" => Some("dprint"),
        _ => None,
    }
}

/// A small file of a project, read.
fn read_small(path: &Path) -> Option<String> {
    let size = std::fs::metadata(path).ok()?;
    (size.is_file() && size.len() < 1_000_000)
        .then(|| std::fs::read_to_string(path).ok())
        .flatten()
}

/// What in `dir` says a tool is configured there: its own file, or a
/// section of a file of the project.
fn configured_in(tool: &str, dir: &Path) -> Option<String> {
    if let Some(name) = config_files(tool)
        .iter()
        .find(|name| dir.join(name).is_file())
    {
        return Some(name.to_string());
    }
    if tool == "prettier" && package_json(dir).is_some_and(|json| json.get("prettier").is_some()) {
        return Some("package.json".into());
    }
    let section = match tool {
        "black" => "[tool.black",
        "ruff" => "[tool.ruff",
        _ => return None,
    };
    read_small(&dir.join("pyproject.toml"))?
        .lines()
        .any(|line| line.trim_start().starts_with(section))
        .then(|| "pyproject.toml".into())
}

fn package_json(dir: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&read_small(&dir.join("package.json"))?).ok()
}

/// Whether the `package.json` of `dir` depends on the tool.
fn depends_on(tool: &str, dir: &Path) -> bool {
    let (Some(package), Some(json)) = (package_of(tool), package_json(dir)) else {
        return false;
    };
    ["dependencies", "devDependencies"]
        .iter()
        .any(|key| json.get(key).and_then(|deps| deps.get(package)).is_some())
}

/// Whether the project of a file has settings of its own for `tool`: then
/// the editor adds none.
pub fn has_settings(tool: &str, dir: &Path) -> bool {
    up_from(dir).any(|folder| configured_in(tool, folder).is_some())
}

/// The tools of `language` the nearest folder that says anything is set up
/// for, with the file that says it.
fn project_tools(language: &Language, dir: &Path) -> Vec<(&'static str, String)> {
    for folder in up_from(dir) {
        let found: Vec<(&'static str, String)> = language
            .tools
            .iter()
            .filter_map(|tool| {
                configured_in(tool, folder)
                    .or_else(|| depends_on(tool, folder).then(|| "package.json".into()))
                    .map(|file| (*tool, file))
            })
            .collect();
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

/// The choice made for the project a file is in: that of the nearest folder
/// that has one for the language.
pub fn project_choice<'a>(
    choices: &'a BTreeMap<String, BTreeMap<String, String>>,
    language: &str,
    file: &Path,
) -> Option<(PathBuf, &'a str)> {
    file.ancestors().find_map(|folder| {
        let chosen = choices.get(folder.to_str()?)?.get(language)?;
        Some((folder.to_path_buf(), chosen.as_str()))
    })
}

/// The one of the language's tools a name stands for.
fn offered(language: &Language, name: &str) -> Option<&'static str> {
    if name == NONE {
        return Some(NONE);
    }
    language.tools.iter().copied().find(|tool| *tool == name)
}

/// Which formatter formats `file`, of `language`.
pub fn choose(
    language: &Language,
    file: Option<&Path>,
    general: &BTreeMap<String, String>,
    projects: &BTreeMap<String, BTreeMap<String, String>>,
) -> Choice {
    let preferred = general
        .get(language.id)
        .and_then(|name| offered(language, name));
    if let Some(tool) = file
        .and_then(|file| project_choice(projects, language.id, file))
        .and_then(|(_, name)| offered(language, name))
    {
        return Choice::Use {
            tool,
            why: Why::ProjectChoice,
        };
    }
    // What the project's own file says of the language.
    if let Some(tool) = file
        .and_then(crate::project_file::of)
        .and_then(|p| p.formatters.get(language.id).cloned())
        .and_then(|name| offered(language, &name))
    {
        return Choice::Use {
            tool,
            why: Why::ProjectFile(crate::project_file::FILE.to_string()),
        };
    }
    // A language with one tool of its own has nothing to settle.
    let several = language
        .tools
        .iter()
        .filter(|tool| catalog::tool(tool).is_some())
        .count()
        > 1;
    let found = match file.and_then(Path::parent) {
        Some(dir) if several => project_tools(language, dir),
        _ => Vec::new(),
    };
    match found.as_slice() {
        [] => {}
        [(tool, file)] => {
            return Choice::Use {
                tool,
                why: Why::ProjectFile(file.clone()),
            }
        }
        _ => {
            return match preferred.filter(|p| found.iter().any(|(tool, _)| tool == p)) {
                Some(tool) => Choice::Use {
                    tool,
                    why: Why::Preference,
                },
                None => Choice::Several(found.into_iter().map(|(tool, _)| tool).collect()),
            }
        }
    }
    match preferred {
        Some(tool) => Choice::Use {
            tool,
            why: Why::Preference,
        },
        None => Choice::Use {
            tool: language.tools[0],
            why: Why::Usual,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn js() -> &'static Language {
        catalog::language("javascript").unwrap()
    }

    fn map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn used(choice: Choice) -> (&'static str, Why) {
        match choice {
            Choice::Use { tool, why } => (tool, why),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_project_choice_then_its_files_then_the_preference() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("app/src");
        std::fs::create_dir_all(&src).unwrap();
        let file = src.join("a.tsx");
        let none = BTreeMap::new();
        let choose_with = |general: &BTreeMap<String, String>, projects: &BTreeMap<_, _>| {
            choose(js(), Some(&file), general, projects)
        };
        assert_eq!(
            used(choose_with(&map(&[]), &none)),
            ("prettier", Why::Usual)
        );
        let prefers = map(&[("javascript", "biome")]);
        assert_eq!(
            used(choose_with(&prefers, &none)),
            ("biome", Why::Preference)
        );
        // The project is set up for another: it wins over the preference.
        std::fs::write(dir.path().join("app/.prettierrc"), "{}").unwrap();
        assert_eq!(
            used(choose_with(&prefers, &none)),
            ("prettier", Why::ProjectFile(".prettierrc".into()))
        );
        // The choice made for this project wins over its files.
        let projects: BTreeMap<String, BTreeMap<String, String>> = [(
            dir.path().to_str().unwrap().to_string(),
            map(&[("javascript", "none")]),
        )]
        .into();
        assert_eq!(
            used(choose_with(&prefers, &projects)),
            (NONE, Why::ProjectChoice)
        );
    }

    #[test]
    fn two_tools_of_a_project_are_settled_by_the_preference_or_asked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            r#"{"devDependencies": {"prettier": "3", "@biomejs/biome": "2"}}"#,
        )
        .unwrap();
        let file = dir.path().join("a.ts");
        let none = BTreeMap::new();
        assert_eq!(
            choose(js(), Some(&file), &map(&[]), &none),
            Choice::Several(vec!["prettier", "biome"])
        );
        assert_eq!(
            choose(js(), Some(&file), &map(&[("javascript", "dprint")]), &none),
            Choice::Several(vec!["prettier", "biome"]),
            "a preference the project doesn't use settles nothing"
        );
        assert_eq!(
            used(choose(
                js(),
                Some(&file),
                &map(&[("javascript", "biome")]),
                &none
            )),
            ("biome", Why::Preference)
        );
        // The nearest folder that says anything is the one heard.
        let sub = dir.path().join("web");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("biome.json"), "{}").unwrap();
        assert_eq!(
            used(choose(js(), Some(&sub.join("b.ts")), &map(&[]), &none)),
            ("biome", Why::ProjectFile("biome.json".into()))
        );
    }

    #[test]
    fn python_projects_say_theirs_in_pyproject() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("pyproject.toml"),
            "[project]\nname = \"x\"\n[tool.ruff.format]\n",
        )
        .unwrap();
        let python = catalog::language("python").unwrap();
        assert_eq!(
            used(choose(
                python,
                Some(&dir.path().join("a.py")),
                &map(&[]),
                &BTreeMap::new()
            )),
            ("ruff", Why::ProjectFile("pyproject.toml".into()))
        );
        assert!(has_settings("ruff", dir.path()));
        assert!(!has_settings("black", dir.path()));
    }

    #[test]
    fn a_dependency_is_not_settings_of_prettier() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("package.json"),
            r#"{"devDependencies": {"prettier": "3"}}"#,
        )
        .unwrap();
        assert!(!has_settings("prettier", dir.path()));
        std::fs::write(dir.path().join("package.json"), r#"{"prettier": {}}"#).unwrap();
        assert!(has_settings("prettier", dir.path()));
    }

    #[test]
    fn the_project_file_names_the_formatter_after_the_users_own_choice() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".ardoise")).unwrap();
        std::fs::write(
            dir.path().join(crate::project_file::FILE),
            r#"{"formatters":{"javascript":"biome"}}"#,
        )
        .unwrap();
        let file = dir.path().join("a.js");
        let none: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        assert_eq!(
            choose(
                js(),
                Some(&file),
                &map(&[("javascript", "prettier")]),
                &none
            ),
            Choice::Use {
                tool: "biome",
                why: Why::ProjectFile(crate::project_file::FILE.to_string())
            }
        );
        // What the user chose for this project comes first.
        let mut mine = BTreeMap::new();
        mine.insert(
            dir.path().to_string_lossy().into_owned(),
            map(&[("javascript", "prettier")]),
        );
        assert_eq!(
            choose(js(), Some(&file), &map(&[]), &mine),
            Choice::Use {
                tool: "prettier",
                why: Why::ProjectChoice
            }
        );
    }
}
