//! What the user can set for a language server beyond the completion
//! switches: whether it is used, where its program is, the arguments it is
//! given, and a few settings each understands. The settings reach the server
//! as its `initializationOptions` and what it asks with
//! `workspace/configuration`; the ones of clangd are arguments.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::config::Config;
use crate::formatter::options::Kind;

/// What a setting asks of the server.
pub enum Frag {
    None,
    /// Arguments of the program.
    Args(Vec<String>),
    /// A key of the server's settings, by its path, with its value.
    Setting(&'static str, Value),
}

pub struct Opt {
    /// The program of the server.
    pub binary: &'static str,
    pub id: &'static str,
    pub kind: Kind,
    /// What the server does without it, as the value is written.
    pub default: &'static str,
    pub label: fn() -> String,
    pub help: fn() -> String,
    frag: fn(&str) -> Frag,
}

fn args(list: &[&str]) -> Frag {
    Frag::Args(list.iter().map(|s| (*s).to_string()).collect())
}

fn on(v: &str) -> Value {
    Value::Bool(v == "true")
}

fn text(v: &str) -> Value {
    Value::String(v.to_string())
}

pub const OPTIONS: &[Opt] = &[
    // ---- rust-analyzer ----
    Opt {
        binary: "rust-analyzer",
        id: "check_command",
        kind: Kind::Choice(&["check", "clippy"]),
        default: "check",
        label: || t!("sopt.rust-analyzer.check_command").to_string(),
        help: || t!("sopt.rust-analyzer.check_command.help").to_string(),
        frag: |v| Frag::Setting("check.command", text(v)),
    },
    Opt {
        binary: "rust-analyzer",
        id: "check_on_save",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.rust-analyzer.check_on_save").to_string(),
        help: || t!("sopt.rust-analyzer.check_on_save.help").to_string(),
        frag: |v| Frag::Setting("checkOnSave", on(v)),
    },
    Opt {
        binary: "rust-analyzer",
        id: "all_features",
        kind: Kind::Bool,
        default: "false",
        label: || t!("sopt.rust-analyzer.all_features").to_string(),
        help: || t!("sopt.rust-analyzer.all_features.help").to_string(),
        frag: |v| {
            if v == "true" {
                Frag::Setting("cargo.features", text("all"))
            } else {
                Frag::None
            }
        },
    },
    Opt {
        binary: "rust-analyzer",
        id: "diagnostics",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.rust-analyzer.diagnostics").to_string(),
        help: || t!("sopt.rust-analyzer.diagnostics.help").to_string(),
        frag: |v| Frag::Setting("diagnostics.enable", on(v)),
    },
    Opt {
        binary: "rust-analyzer",
        id: "proc_macros",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.rust-analyzer.proc_macros").to_string(),
        help: || t!("sopt.rust-analyzer.proc_macros.help").to_string(),
        frag: |v| {
            if v == "false" {
                Frag::Setting("procMacro.enable", Value::Bool(false))
            } else {
                Frag::None
            }
        },
    },
    Opt {
        binary: "rust-analyzer",
        id: "import_granularity",
        kind: Kind::Choice(&["crate", "module", "item", "preserve"]),
        default: "crate",
        label: || t!("sopt.rust-analyzer.import_granularity").to_string(),
        help: || t!("sopt.rust-analyzer.import_granularity.help").to_string(),
        frag: |v| Frag::Setting("imports.granularity.group", text(v)),
    },
    Opt {
        binary: "rust-analyzer",
        id: "import_prefix",
        kind: Kind::Choice(&["plain", "self", "crate"]),
        default: "plain",
        label: || t!("sopt.rust-analyzer.import_prefix").to_string(),
        help: || t!("sopt.rust-analyzer.import_prefix.help").to_string(),
        frag: |v| Frag::Setting("imports.prefix", text(v)),
    },
    // ---- TypeScript ----
    Opt {
        binary: "typescript-language-server",
        id: "import_specifier",
        kind: Kind::Choice(&["shortest", "relative", "non-relative", "project-relative"]),
        default: "shortest",
        label: || t!("sopt.typescript-language-server.import_specifier").to_string(),
        help: || t!("sopt.typescript-language-server.import_specifier.help").to_string(),
        frag: |v| Frag::Setting("importModuleSpecifierPreference", text(v)),
    },
    Opt {
        binary: "typescript-language-server",
        id: "quote_preference",
        kind: Kind::Choice(&["auto", "double", "single"]),
        default: "auto",
        label: || t!("sopt.typescript-language-server.quote_preference").to_string(),
        help: || t!("sopt.typescript-language-server.quote_preference.help").to_string(),
        frag: |v| Frag::Setting("quotePreference", text(v)),
    },
    Opt {
        binary: "typescript-language-server",
        id: "jsx_attributes",
        kind: Kind::Choice(&["auto", "braces", "none"]),
        default: "auto",
        label: || t!("sopt.typescript-language-server.jsx_attributes").to_string(),
        help: || t!("sopt.typescript-language-server.jsx_attributes.help").to_string(),
        frag: |v| Frag::Setting("jsxAttributeCompletionStyle", text(v)),
    },
    // ---- Pyright ----
    Opt {
        binary: "pyright-langserver",
        id: "type_checking",
        kind: Kind::Choice(&["off", "basic", "standard", "strict"]),
        default: "standard",
        label: || t!("sopt.pyright-langserver.type_checking").to_string(),
        help: || t!("sopt.pyright-langserver.type_checking.help").to_string(),
        frag: |v| Frag::Setting("typeCheckingMode", text(v)),
    },
    Opt {
        binary: "pyright-langserver",
        id: "diagnostic_mode",
        kind: Kind::Choice(&["openFilesOnly", "workspace"]),
        default: "openFilesOnly",
        label: || t!("sopt.pyright-langserver.diagnostic_mode").to_string(),
        help: || t!("sopt.pyright-langserver.diagnostic_mode.help").to_string(),
        frag: |v| Frag::Setting("diagnosticMode", text(v)),
    },
    Opt {
        binary: "pyright-langserver",
        id: "search_paths",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.pyright-langserver.search_paths").to_string(),
        help: || t!("sopt.pyright-langserver.search_paths.help").to_string(),
        frag: |v| Frag::Setting("autoSearchPaths", on(v)),
    },
    Opt {
        binary: "pyright-langserver",
        id: "library_code",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.pyright-langserver.library_code").to_string(),
        help: || t!("sopt.pyright-langserver.library_code.help").to_string(),
        frag: |v| Frag::Setting("useLibraryCodeForTypes", on(v)),
    },
    // ---- gopls ----
    Opt {
        binary: "gopls",
        id: "staticcheck",
        kind: Kind::Bool,
        default: "false",
        label: || t!("sopt.gopls.staticcheck").to_string(),
        help: || t!("sopt.gopls.staticcheck.help").to_string(),
        frag: |v| Frag::Setting("staticcheck", on(v)),
    },
    Opt {
        binary: "gopls",
        id: "gofumpt",
        kind: Kind::Bool,
        default: "false",
        label: || t!("sopt.gopls.gofumpt").to_string(),
        help: || t!("sopt.gopls.gofumpt.help").to_string(),
        frag: |v| Frag::Setting("gofumpt", on(v)),
    },
    Opt {
        binary: "gopls",
        id: "placeholders",
        kind: Kind::Bool,
        default: "false",
        label: || t!("sopt.gopls.placeholders").to_string(),
        help: || t!("sopt.gopls.placeholders.help").to_string(),
        frag: |v| Frag::Setting("usePlaceholders", on(v)),
    },
    Opt {
        binary: "gopls",
        id: "unimported",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.gopls.unimported").to_string(),
        help: || t!("sopt.gopls.unimported.help").to_string(),
        frag: |v| Frag::Setting("completeUnimported", on(v)),
    },
    // ---- clangd (arguments) ----
    Opt {
        binary: "clangd",
        id: "clang_tidy",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.clangd.clang_tidy").to_string(),
        help: || t!("sopt.clangd.clang_tidy.help").to_string(),
        frag: |v| {
            if v == "false" {
                args(&["--clang-tidy=false"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        binary: "clangd",
        id: "background_index",
        kind: Kind::Bool,
        default: "true",
        label: || t!("sopt.clangd.background_index").to_string(),
        help: || t!("sopt.clangd.background_index.help").to_string(),
        frag: |v| {
            if v == "false" {
                args(&["--background-index=false"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        binary: "clangd",
        id: "header_insertion",
        kind: Kind::Choice(&["iwyu", "never"]),
        default: "iwyu",
        label: || t!("sopt.clangd.header_insertion").to_string(),
        help: || t!("sopt.clangd.header_insertion.help").to_string(),
        frag: |v| Frag::Args(vec![format!("--header-insertion={v}")]),
    },
    Opt {
        binary: "clangd",
        id: "completion_style",
        kind: Kind::Choice(&["detailed", "bundled"]),
        default: "detailed",
        label: || t!("sopt.clangd.completion_style").to_string(),
        help: || t!("sopt.clangd.completion_style.help").to_string(),
        frag: |v| Frag::Args(vec![format!("--completion-style={v}")]),
    },
    Opt {
        binary: "clangd",
        id: "pch_storage",
        kind: Kind::Choice(&["disk", "memory"]),
        default: "disk",
        label: || t!("sopt.clangd.pch_storage").to_string(),
        help: || t!("sopt.clangd.pch_storage.help").to_string(),
        frag: |v| Frag::Args(vec![format!("--pch-storage={v}")]),
    },
    Opt {
        binary: "clangd",
        id: "jobs",
        kind: Kind::Choice(&["auto", "1", "2", "4", "8"]),
        default: "auto",
        label: || t!("sopt.clangd.jobs").to_string(),
        help: || t!("sopt.clangd.jobs.help").to_string(),
        frag: |v| {
            if v == "auto" {
                Frag::None
            } else {
                Frag::Args(vec![format!("-j={v}")])
            }
        },
    },
];

/// The settings of a server, in the order they are shown.
pub fn of(binary: &str) -> impl Iterator<Item = &'static Opt> + '_ {
    OPTIONS.iter().filter(move |o| o.binary == binary)
}

/// What the user chose for a setting (its default when nothing).
pub fn value<'a>(opt: &'a Opt, chosen: &'a BTreeMap<String, String>) -> &'a str {
    chosen.get(opt.id).map_or(opt.default, String::as_str)
}

/// What the user set for the servers.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Settings {
    /// The programs of the servers not to use.
    pub off: BTreeSet<String>,
    /// A program of the user's, by server.
    pub paths: BTreeMap<String, String>,
    /// More arguments, by server.
    pub args: BTreeMap<String, String>,
    pub options: BTreeMap<String, BTreeMap<String, String>>,
}

impl Settings {
    pub fn of(config: &Config) -> Settings {
        Settings {
            off: config.servers_off.clone(),
            paths: config.server_paths.clone(),
            args: config.server_args.clone(),
            options: config.server_options.clone(),
        }
    }

    pub fn is_on(&self, binary: &str) -> bool {
        !self.off.contains(binary)
    }

    /// The program the user gave for a server, when it is there.
    pub fn program(&self, binary: &str) -> Option<std::path::PathBuf> {
        let path = self.paths.get(binary)?.trim();
        let path = std::path::PathBuf::from(path);
        (!path.as_os_str().is_empty() && path.is_file()).then_some(path)
    }

    /// The arguments of a server: the user's, then those of the settings
    /// that are arguments (clangd).
    pub fn extra_args(&self, binary: &str) -> Vec<String> {
        let mut out = split(self.args.get(binary).map_or("", String::as_str));
        let chosen = self.options.get(binary).cloned().unwrap_or_default();
        for opt in of(binary) {
            let v = value(opt, &chosen);
            if v != opt.default {
                if let Frag::Args(list) = (opt.frag)(v) {
                    out.extend(list);
                }
            }
        }
        out
    }

    /// The settings of a server that are keys of its configuration, as an
    /// object nested by the paths (`check.command`).
    pub fn json(&self, binary: &str) -> Value {
        let mut root = serde_json::Map::new();
        let chosen = self.options.get(binary).cloned().unwrap_or_default();
        for opt in of(binary) {
            let v = value(opt, &chosen);
            if v == opt.default {
                continue;
            }
            if let Frag::Setting(path, value) = (opt.frag)(v) {
                let mut at = &mut root;
                let mut keys = path.split('.').peekable();
                while let Some(key) = keys.next() {
                    if keys.peek().is_none() {
                        at.insert(key.to_string(), value.clone());
                    } else if let Some(next) = at
                        .entry(key.to_string())
                        .or_insert_with(|| Value::Object(Default::default()))
                        .as_object_mut()
                    {
                        at = next;
                    } else {
                        break;
                    }
                }
            }
        }
        Value::Object(root)
    }
}

/// Arguments typed in one line: words, with `"` or `'` around those that have
/// spaces.
pub fn split(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut word, mut quote, mut any) = (String::new(), None::<char>, false);
    for c in line.chars() {
        match (c, quote) {
            ('"' | '\'', None) => {
                quote = Some(c);
                any = true;
            }
            (c, Some(q)) if c == q => quote = None,
            (c, None) if c.is_whitespace() => {
                if any {
                    out.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            (c, _) => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

/// `a` merged into `b`: objects are merged key by key, the rest of `a` wins.
pub fn merge(into: &mut Value, from: Value) {
    match (into, from) {
        (Value::Object(into), Value::Object(from)) => {
            for (key, value) in from {
                match into.get_mut(&key) {
                    Some(there) => merge(there, value),
                    None => {
                        into.insert(key, value);
                    }
                }
            }
        }
        (into, from) => *into = from,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings(binary: &str, pairs: &[(&str, &str)]) -> Settings {
        Settings {
            options: BTreeMap::from([(
                binary.to_string(),
                pairs
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            )]),
            ..Settings::default()
        }
    }

    #[test]
    fn what_is_not_changed_adds_nothing() {
        for opt in OPTIONS {
            assert!(
                match opt.kind {
                    Kind::Bool => ["true", "false"].contains(&opt.default),
                    Kind::Choice(all) => all.contains(&opt.default),
                },
                "{} {}",
                opt.binary,
                opt.id
            );
        }
        let none = Settings::default();
        for info in crate::lsp_install::SERVERS {
            assert_eq!(none.json(info.binary), json!({}), "{}", info.binary);
            assert!(none.extra_args(info.binary).is_empty());
            assert!(none.is_on(info.binary));
        }
    }

    #[test]
    fn settings_become_the_nested_keys_of_the_server() {
        let s = settings(
            "rust-analyzer",
            &[
                ("check_command", "clippy"),
                ("import_granularity", "module"),
            ],
        );
        assert_eq!(
            s.json("rust-analyzer"),
            json!({"check": {"command": "clippy"}, "imports": {"granularity": {"group": "module"}}})
        );
        let go = settings("gopls", &[("staticcheck", "true")]);
        assert_eq!(go.json("gopls"), json!({"staticcheck": true}));
    }

    #[test]
    fn clangd_is_set_by_arguments_and_the_users_come_first() {
        let mut s = settings(
            "clangd",
            &[
                ("clang_tidy", "false"),
                ("header_insertion", "never"),
                ("jobs", "4"),
            ],
        );
        s.args.insert(
            "clangd".into(),
            "--log=error \"--query-driver=/usr/bin/g++ *\"".into(),
        );
        assert_eq!(
            s.extra_args("clangd"),
            [
                "--log=error",
                "--query-driver=/usr/bin/g++ *",
                "--clang-tidy=false",
                "--header-insertion=never",
                "-j=4"
            ]
        );
    }

    #[test]
    fn words_split_on_spaces_and_keep_quoted_ones_whole() {
        assert_eq!(split("a  b 'c d' \"e\""), ["a", "b", "c d", "e"]);
        assert_eq!(split(""), Vec::<String>::new());
        assert_eq!(split("''"), [""]);
    }

    #[test]
    fn a_program_is_the_users_only_if_it_is_there() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("rust-analyzer");
        std::fs::write(&file, "").unwrap();
        let mut s = Settings::default();
        s.paths
            .insert("rust-analyzer".into(), file.to_string_lossy().into_owned());
        assert_eq!(s.program("rust-analyzer"), Some(file));
        s.paths
            .insert("rust-analyzer".into(), "/no/such/file".into());
        assert_eq!(s.program("rust-analyzer"), None);
    }

    #[test]
    fn objects_merge_key_by_key() {
        let mut base = json!({"a": {"b": 1, "c": 2}, "d": 3});
        merge(&mut base, json!({"a": {"c": 9, "e": 4}}));
        assert_eq!(base, json!({"a": {"b": 1, "c": 9, "e": 4}, "d": 3}));
    }

    #[test]
    fn each_has_its_texts_in_both_languages() {
        for locale in ["en", "fr"] {
            rust_i18n::set_locale(locale);
            for opt in OPTIONS {
                assert!(
                    !(opt.label)().starts_with("sopt."),
                    "{}.{}",
                    opt.binary,
                    opt.id
                );
                assert!(
                    !(opt.help)().starts_with("sopt."),
                    "{}.{}",
                    opt.binary,
                    opt.id
                );
            }
        }
        rust_i18n::set_locale("en");
    }
}
