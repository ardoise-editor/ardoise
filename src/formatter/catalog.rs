//! The formatters Ardoise knows how to run, and the languages they serve.
//! Each was run with the arguments of [`super::arguments`] before it was
//! listed.

use crate::lsp_install::Installer;

/// A formatter that is a program of its own.
#[derive(Debug, Clone, Copy)]
pub struct Tool {
    /// The name it goes by in the settings.
    pub id: &'static str,
    pub label: &'static str,
    pub program: &'static str,
    pub installer: Installer,
}

/// The choice of the language server, and the choice of none.
pub const SERVER: &str = "lsp";
pub const NONE: &str = "none";

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "prettier",
        label: "Prettier",
        program: "prettier",
        installer: Installer::Npm(&["prettier@3"]),
    },
    Tool {
        id: "biome",
        label: "Biome",
        program: "biome",
        installer: Installer::Npm(&["@biomejs/biome@2"]),
    },
    Tool {
        id: "dprint",
        label: "dprint",
        program: "dprint",
        installer: Installer::Npm(&["dprint@0"]),
    },
    Tool {
        id: "ruff",
        label: "Ruff",
        program: "ruff",
        installer: Installer::Python("ruff"),
    },
    Tool {
        id: "black",
        label: "Black",
        program: "black",
        installer: Installer::Python("black"),
    },
    Tool {
        id: "rustfmt",
        label: "rustfmt",
        program: "rustfmt",
        installer: Installer::Rustup("rustfmt"),
    },
    Tool {
        id: "gofmt",
        label: "gofmt",
        program: "gofmt",
        installer: Installer::Manual("sudo apt install golang-go · https://go.dev/dl"),
    },
    Tool {
        id: "shfmt",
        label: "shfmt",
        program: "shfmt",
        installer: Installer::Go("mvdan.cc/sh/v3/cmd/shfmt@v3.12.0"),
    },
    Tool {
        id: "clang-format",
        label: "clang-format",
        program: "clang-format",
        installer: Installer::Npm(&["clang-format@1"]),
    },
    Tool {
        id: "stylua",
        label: "StyLua",
        program: "stylua",
        installer: Installer::Npm(&["@johnnymorganz/stylua-bin@2"]),
    },
    Tool {
        id: "taplo",
        label: "Taplo",
        program: "taplo",
        installer: Installer::Npm(&["@taplo/cli@0"]),
    },
    Tool {
        id: "ktlint",
        label: "ktlint",
        program: "ktlint",
        installer: Installer::Manual("https://github.com/pinterest/ktlint/releases (Java)"),
    },
    Tool {
        id: "xmllint",
        label: "xmllint",
        program: "xmllint",
        installer: Installer::Manual("sudo apt install libxml2-utils"),
    },
];

/// The languages that share a choice of formatter.
#[derive(Debug, Clone, Copy)]
pub struct Language {
    pub id: &'static str,
    pub label: &'static str,
    pub extensions: &'static [&'static str],
    /// What can format it, the one used when nothing says first.
    pub tools: &'static [&'static str],
}

pub const LANGUAGES: &[Language] = &[
    Language {
        id: "javascript",
        label: "JavaScript / TypeScript",
        extensions: &["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"],
        tools: &["prettier", "biome", "dprint", SERVER],
    },
    Language {
        id: "json",
        label: "JSON",
        extensions: &["json", "jsonc"],
        tools: &["prettier", "biome", "dprint", SERVER],
    },
    Language {
        id: "css",
        label: "CSS",
        extensions: &["css"],
        tools: &["prettier", "biome"],
    },
    Language {
        id: "scss",
        label: "SCSS / Less",
        extensions: &["scss", "less"],
        tools: &["prettier"],
    },
    Language {
        id: "html",
        label: "HTML",
        extensions: &["html", "htm"],
        tools: &["prettier"],
    },
    Language {
        id: "yaml",
        label: "YAML",
        extensions: &["yaml", "yml"],
        tools: &["prettier"],
    },
    Language {
        id: "markdown",
        label: "Markdown",
        extensions: &["md", "markdown"],
        tools: &["prettier", "dprint"],
    },
    Language {
        id: "python",
        label: "Python",
        extensions: &["py", "pyi"],
        tools: &["black", "ruff", SERVER],
    },
    Language {
        id: "rust",
        label: "Rust",
        extensions: &["rs"],
        tools: &["rustfmt", SERVER],
    },
    Language {
        id: "go",
        label: "Go",
        extensions: &["go"],
        tools: &["gofmt", SERVER],
    },
    Language {
        id: "shell",
        label: "Shell",
        extensions: &["sh", "bash"],
        tools: &["shfmt", SERVER],
    },
    Language {
        id: "c",
        label: "C / C++",
        extensions: &["c", "h", "cpp", "cc", "cxx", "hpp", "hh", "hxx"],
        tools: &["clang-format", SERVER],
    },
    Language {
        id: "java",
        label: "Java",
        extensions: &["java"],
        tools: &["clang-format", SERVER],
    },
    Language {
        id: "csharp",
        label: "C#",
        extensions: &["cs"],
        tools: &["clang-format", SERVER],
    },
    Language {
        id: "kotlin",
        label: "Kotlin",
        extensions: &["kt", "kts"],
        tools: &["ktlint", SERVER],
    },
    Language {
        id: "lua",
        label: "Lua",
        extensions: &["lua"],
        tools: &["stylua", SERVER],
    },
    Language {
        id: "toml",
        label: "TOML",
        extensions: &["toml"],
        tools: &["taplo"],
    },
    Language {
        id: "xml",
        label: "XML",
        extensions: &["xml"],
        tools: &["xmllint"],
    },
];

pub fn tool(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.id == id)
}

pub fn language(id: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|language| language.id == id)
}

/// The language of a file, by its extension.
pub fn language_of(extension: &str) -> Option<&'static Language> {
    let extension = extension.to_ascii_lowercase();
    LANGUAGES
        .iter()
        .find(|language| language.extensions.contains(&extension.as_str()))
}
