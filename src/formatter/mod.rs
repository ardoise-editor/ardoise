//! Formatting: which tool formats a file (`choose`), where its program is
//! and how it gets installed (`install`), and running it.

use std::path::{Path, PathBuf};
use std::process::Stdio;

pub mod catalog;
pub mod choose;
pub mod install;
pub mod options;

use choose::{Choice, Why};

use crate::config::{Config, PrettierStyle};

/// How the editor lays text out where the project says nothing.
#[derive(Debug, Clone)]
pub struct Style {
    pub prettier: PrettierStyle,
    /// The indentation of the file in front (`.editorconfig` followed).
    pub spaces: bool,
    pub width: usize,
    /// What the editor sets for the other formatters, by tool.
    pub options: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
}

/// What formatting a file takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Run {
        tool: &'static str,
        program: PathBuf,
    },
    /// The language server does it.
    Server,
    /// Formatting is off for the language.
    Off(&'static str),
    /// The project is set up for several: one has to be chosen.
    Several(Vec<&'static str>),
    /// The one to use is not there. Nothing else is used in its place.
    Missing {
        tool: &'static str,
        why: Why,
    },
    /// The project's settings can only be read once its folder is trusted
    /// (some are code that would run).
    Untrusted(PathBuf),
    Unsupported,
}

/// How a file in language `extension` gets formatted.
pub fn plan(extension: &str, target: Option<&Path>, config: &Config) -> Plan {
    let Some(language) = catalog::language_of(extension) else {
        return if crate::lsp::server_of(extension).is_some() {
            Plan::Server
        } else {
            Plan::Unsupported
        };
    };
    let choice = choose::choose(
        language,
        target,
        &config.formatters,
        &config.project_formatters,
    );
    let (tool, why) = match choice {
        Choice::Several(tools) => return Plan::Several(tools),
        Choice::Use { tool, why } => (tool, why),
    };
    match tool {
        catalog::NONE => Plan::Off(language.label),
        catalog::SERVER => Plan::Server,
        _ => {
            let Some(info) = catalog::tool(tool) else {
                return Plan::Unsupported;
            };
            let dir = target.and_then(Path::parent);
            if let Some(dir) = dir {
                let untrusted = crate::trust::untrusted_root(&dir.join("x"));
                if let Some(root) = untrusted.filter(|_| choose::has_settings(tool, dir)) {
                    return Plan::Untrusted(root);
                }
            }
            match install::find(info.program, dir) {
                Some((program, _)) => Plan::Run { tool, program },
                None => Plan::Missing { tool, why },
            }
        }
    }
}

/// Whether some tool of the editor's list serves this language.
pub fn has_formatter(extension: &str) -> bool {
    catalog::language_of(extension).is_some()
}

/// Whether something can format a file of this language: a program of the
/// list, or else the language server.
pub fn can_format(extension: &str) -> bool {
    has_formatter(extension) || crate::lsp::server_of(extension).is_some()
}

/// The arguments of `tool` to format its standard input as the file `name`
/// of the folder `dir`. Where the project has no settings of its own, those
/// of the editor are given.
pub fn arguments(tool: &str, name: &str, dir: Option<&Path>, style: &Style) -> Vec<String> {
    let own = |args: &[&str]| args.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    let unset = !dir.is_some_and(|dir| choose::has_settings(tool, dir));
    let extra = if unset {
        extra_of(tool, style)
    } else {
        options::Extra::default()
    };
    let mut args = match tool {
        "prettier" => {
            let mut args = own(&["--stdin-filepath", name]);
            if unset {
                let p = &style.prettier;
                if p.single_quote {
                    args.push("--single-quote".into());
                }
                if !p.semicolons {
                    args.push("--no-semi".into());
                }
                args.extend(own(&["--trailing-comma", p.trailing_commas.flag()]));
                args.extend(["--print-width".into(), p.print_width.to_string()]);
                if style.spaces {
                    args.extend(["--tab-width".into(), style.width.to_string()]);
                } else {
                    args.push("--use-tabs".into());
                }
            }
            args
        }
        "biome" => {
            let mut args = vec!["format".into(), format!("--stdin-file-path={name}")];
            // Alone, it would indent with tabs whatever the file does.
            if unset {
                if style.spaces {
                    args.push("--indent-style=space".into());
                    args.push(format!("--indent-width={}", style.width));
                } else {
                    args.push("--indent-style=tab".into());
                }
            }
            args
        }
        "dprint" => own(&["fmt", "--stdin", name]),
        "ruff" => own(&["format", "--stdin-filename", name, "-"]),
        "black" => own(&["-", "--quiet", "--stdin-filename", name]),
        "rustfmt" => rust_edition_args(dir.map(|d| d.join(name)).as_deref()),
        "clang-format" => vec![format!("--assume-filename={name}")],
        "xmllint" => own(&["--format", "-"]),
        "taplo" => own(&["fmt", "-"]),
        "stylua" => own(&["-"]),
        "ktlint" => own(&["--format", "--stdin", "--log-level=error"]),
        _ => Vec::new(),
    };
    // The edition the user chose replaces the one of the project's manifest.
    if tool == "rustfmt" && extra.args.iter().any(|a| a == "--edition") {
        args.clear();
    }
    args.extend(extra.args);
    args
}

fn extra_of(tool: &str, style: &Style) -> options::Extra {
    options::extra(tool, &style.options.get(tool).cloned().unwrap_or_default())
}

/// The configuration file the editor writes for a tool where the project has
/// none (dprint can do nothing without one; ktlint reads its style from an
/// `.editorconfig`): its name and its text.
pub fn config_file(
    tool: &str,
    dir: Option<&Path>,
    style: &Style,
) -> Option<(&'static str, String)> {
    if dir.is_some_and(|dir| choose::has_settings(tool, dir)) {
        return None;
    }
    extra_of(tool, style).file
}

/// Writes a configuration file in a folder of its own, and puts its path
/// where the arguments say `{file}`. The folder goes with what it returns.
pub fn place_file(
    args: &mut [String],
    file: Option<(&'static str, String)>,
) -> Option<std::path::PathBuf> {
    let (name, text) = file?;
    static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let folder = std::env::temp_dir().join(format!(
        "ardoise-format-{}-{}",
        std::process::id(),
        MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&folder).ok()?;
    let path = folder.join(name);
    std::fs::write(&path, text).ok()?;
    for arg in args.iter_mut() {
        if arg.contains("{file}") {
            *arg = arg.replace("{file}", &path.to_string_lossy());
        }
    }
    Some(folder)
}

/// The environment a tool is run with: what some of its settings are told by.
pub fn environment(tool: &str, dir: Option<&Path>, style: &Style) -> Vec<(String, String)> {
    if dir.is_some_and(|dir| choose::has_settings(tool, dir)) {
        return Vec::new();
    }
    extra_of(tool, style).env
}

/// Longest a formatter may run before it is killed (dprint compiles its
/// plugins the first time).
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Removes the folder of a configuration written for a run.
struct Cleanup(std::path::PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn spawn(
    program: &Path,
    args: &[String],
    env: &[(String, String)],
    dir: Option<&Path>,
) -> std::io::Result<tokio::process::Child> {
    let mut command = tokio::process::Command::new(program);
    command
        .args(args)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // The tools look for the project's configuration from where they run.
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    command.spawn()
}

/// Formats `content` with `tool`, run from `program`. `target` is the file
/// being edited: the formatter runs in its folder, under its name, so it
/// finds the project's own settings (as editors that trust the workspace
/// do). `extension` names the language of an unsaved text.
pub async fn run(
    content: String,
    tool: &'static str,
    program: PathBuf,
    extension: String,
    target: Option<PathBuf>,
    style: Style,
) -> Result<String, String> {
    let label = catalog::tool(tool).map_or(tool, |t| t.label);
    // The tools read the configuration of the folder they run in, and some
    // of it is code (`prettier.config.js`): in a folder not trusted they run
    // elsewhere, under the file's name, with the editor's settings.
    let folder = target
        .as_deref()
        .and_then(Path::parent)
        .filter(|d| d.is_dir());
    let trusted = folder.filter(|d| {
        crate::trust::is_trusted(d) || crate::trust::untrusted_root(&d.join("x")).is_none()
    });
    let dir = folder.map(|_| trusted.map_or_else(std::env::temp_dir, Path::to_path_buf));
    // The file's own name: some settings are for names (`package.json`,
    // `*.test.ts`).
    let name = target
        .as_deref()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("file.{extension}"));
    let mut args = arguments(tool, &name, trusted, &style);
    let env = environment(tool, trusted, &style);
    // A configuration the editor writes lives while the tool runs.
    let written = place_file(&mut args, config_file(tool, trusted, &style));
    let _cleanup = written.map(Cleanup);
    let mut child =
        spawn(&program, &args, &env, dir.as_deref()).map_err(|e| format!("{label}: {e}"))?;

    // Feed stdin from its own task: writing it all before reading stdout
    // deadlocks once the formatter's output pipe fills up.
    let sent = content.len();
    if let Some(mut stdin) = child.stdin.take() {
        tokio::spawn(async move {
            use tokio::io::AsyncWriteExt;
            // A formatter that exits early closes the pipe; its stderr is
            // the useful error, not "broken pipe".
            let _ = stdin.write_all(content.as_bytes()).await;
        });
    }

    let wait = if tool == "dprint" {
        TIMEOUT * 6
    } else {
        TIMEOUT
    };
    let output = tokio::time::timeout(wait, child.wait_with_output())
        .await
        .map_err(|_| t!("format.timeout", tool = label).to_string())?
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        let formatted = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
        accept_output(sent, formatted, label)
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            t!("format.failed", tool = label).to_string()
        } else {
            // The whole message: it goes to the error panel.
            err.chars().take(4000).collect()
        })
    }
}

/// `--edition` for rustfmt: the one of the nearest `Cargo.toml` (2021 when it
/// says none), nothing when a `rustfmt.toml` sets it.
fn rust_edition_args(target: Option<&std::path::Path>) -> Vec<String> {
    let mut edition = None;
    for dir in target
        .and_then(std::path::Path::parent)
        .into_iter()
        .flat_map(|d| d.ancestors())
    {
        for name in ["rustfmt.toml", ".rustfmt.toml"] {
            if let Ok(text) = std::fs::read_to_string(dir.join(name)) {
                if text.contains("edition") {
                    return vec![];
                }
            }
        }
        if let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) {
            edition = text.lines().find_map(|l| {
                let rest = l
                    .trim()
                    .strip_prefix("edition")?
                    .trim_start()
                    .strip_prefix('=')?;
                let year = rest.trim().trim_matches('"');
                (year.len() == 4 && year.chars().all(|c| c.is_ascii_digit()))
                    .then(|| year.to_string())
            });
            if edition.is_some() {
                break;
            }
        }
    }
    vec!["--edition".into(), edition.unwrap_or_else(|| "2021".into())]
}

/// An empty result for a non-empty input is a formatter that printed nothing
/// (it checked instead of formatting, or failed quietly): applying it would
/// wipe the buffer.
fn accept_output(sent: usize, formatted: String, tool: &str) -> Result<String, String> {
    if sent > 0 && formatted.trim().is_empty() {
        Err(t!("format.failed", tool = tool).to_string())
    } else {
        Ok(formatted)
    }
}

/// First line of a formatter's stderr, minus tool prefixes like
/// "[error] f.html: ", capped to fit the status bar.
pub fn short_error(err: &str) -> String {
    let first = err.lines().next().unwrap_or(err);
    let msg = first
        .trim_start_matches("[error] ")
        .trim_start_matches("[warn] ");
    let msg = match msg.find(": ") {
        Some(pos) => &msg[pos + 2..],
        None => msg,
    };
    if msg.chars().count() > 120 {
        let cut: String = msg.chars().take(120).collect();
        format!("{cut}…")
    } else {
        msg.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_edition_follows_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nedition = \"2024\"\n",
        )
        .unwrap();
        let file = dir.path().join("a.rs");
        assert_eq!(rust_edition_args(Some(&file)), vec!["--edition", "2024"]);
        std::fs::write(dir.path().join("rustfmt.toml"), "edition = \"2018\"\n").unwrap();
        assert!(rust_edition_args(Some(&file)).is_empty());
    }

    fn style() -> Style {
        Style {
            prettier: PrettierStyle::default(),
            spaces: true,
            width: 4,
            options: Default::default(),
        }
    }

    #[test]
    fn ktlint_is_asked_to_format_not_just_to_check() {
        let args = arguments("ktlint", "a.kt", None, &style());
        assert!(args.iter().any(|a| a == "--format"));
    }

    #[test]
    fn prettier_takes_the_editors_settings_only_where_the_project_has_none() {
        let dir = tempfile::tempdir().unwrap();
        let mut mine = style();
        mine.prettier.single_quote = true;
        mine.prettier.semicolons = false;
        mine.prettier.print_width = 100;
        let args = arguments("prettier", "a.tsx", Some(dir.path()), &mine);
        assert_eq!(
            args,
            [
                "--stdin-filepath",
                "a.tsx",
                "--single-quote",
                "--no-semi",
                "--trailing-comma",
                "all",
                "--print-width",
                "100",
                "--tab-width",
                "4"
            ]
        );
        mine.spaces = false;
        assert!(arguments("prettier", "a.ts", None, &mine).contains(&"--use-tabs".to_string()));
        std::fs::write(dir.path().join(".prettierrc"), "{}").unwrap();
        assert_eq!(
            arguments("prettier", "a.tsx", Some(dir.path()), &mine),
            ["--stdin-filepath", "a.tsx"]
        );
        assert!(arguments("biome", "a.ts", Some(dir.path()), &mine)
            .contains(&"--indent-style=tab".to_string()));
    }

    #[test]
    fn a_missing_formatter_is_never_replaced_by_another() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.kt");
        let mut config = Config::default();
        // (Whether it is installed here or not.)
        match plan("kt", Some(&file), &config) {
            Plan::Run { tool, .. } | Plan::Missing { tool, .. } => assert_eq!(tool, "ktlint"),
            other => panic!("{other:?}"),
        }
        config
            .formatters
            .insert("kotlin".into(), catalog::NONE.into());
        assert_eq!(plan("kt", Some(&file), &config), Plan::Off("Kotlin"));
        assert_eq!(plan("txt", None, &config), Plan::Unsupported);
        assert!(has_formatter("tsx") && !has_formatter("txt"));
    }

    #[test]
    fn every_language_offers_tools_of_the_list() {
        for language in catalog::LANGUAGES {
            for tool in language.tools {
                assert!(
                    *tool == catalog::SERVER || catalog::tool(tool).is_some(),
                    "{}: {tool}",
                    language.id
                );
            }
        }
    }

    /// With the real programs, given in `FORMATTERS_BIN` (their folder):
    /// `cargo test -- --ignored real_formatters`.
    #[test]
    #[ignore]
    fn real_formatters_format_through_the_editor() {
        let bin = PathBuf::from(std::env::var("FORMATTERS_BIN").expect("the folder"));
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        for (tool, file, from, to) in [
            (
                "prettier",
                "a.tsx",
                "const a  =  'x'\n",
                "const a = \"x\";\n",
            ),
            ("biome", "a.ts", "const a  =  'x'\n", "const a = \"x\";\n"),
            ("taplo", "a.toml", "b=1\n", "b = 1\n"),
            ("stylua", "a.lua", "local x   =1\n", "local x = 1\n"),
            ("clang-format", "a.c", "int a  =  1;\n", "int a = 1;\n"),
            ("shfmt", "a.sh", "echo    a\n", "echo a\n"),
            ("black", "a.py", "x=1\n", "x = 1\n"),
            ("ruff", "a.py", "x=1\n", "x = 1\n"),
            (
                "gofmt",
                "a.go",
                "package main\nvar x=1\n",
                "package main\n\nvar x = 1\n",
            ),
            ("rustfmt", "a.rs", "fn main( ){}\n", "fn main() {}\n"),
        ] {
            let info = catalog::tool(tool).unwrap();
            let program = Some(bin.join(info.program))
                .filter(|p| p.is_file())
                .or_else(|| crate::lsp::find_executable(info.program))
                .unwrap_or_else(|| panic!("no {tool}"));
            let out = runtime.block_on(run(
                from.into(),
                info.id,
                program,
                String::new(),
                Some(dir.path().join(file)),
                style(),
            ));
            assert_eq!(out.as_deref(), Ok(to), "{tool}");
        }
    }

    #[test]
    fn a_program_gets_the_text_and_gives_it_back() {
        // `cat` stands for a formatter that changes nothing.
        let Some(cat) = crate::lsp::find_executable("cat") else {
            return;
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let out = runtime.block_on(run(
            "text\n".into(),
            "gofmt",
            cat,
            "go".into(),
            None,
            style(),
        ));
        assert_eq!(out.as_deref(), Ok("text\n"));
    }

    #[test]
    fn an_empty_result_for_real_input_is_an_error() {
        assert!(accept_output(10, String::new(), "ktlint").is_err());
        assert!(accept_output(10, "\n".into(), "ktlint").is_err());
        assert_eq!(accept_output(0, String::new(), "x").unwrap(), "");
        assert_eq!(accept_output(3, "a\n".into(), "x").unwrap(), "a\n");
    }

    #[test]
    fn short_error_strips_prefixes_and_truncates_on_char_boundaries() {
        assert_eq!(
            short_error("[error] f.html: Unexpected token"),
            "Unexpected token"
        );
        // 150 two-byte chars: a byte slice at 120 would land mid-character.
        let long = "é".repeat(150);
        let out = short_error(&long);
        assert_eq!(out.chars().count(), 121);
        assert!(out.ends_with('…'));
    }
}
