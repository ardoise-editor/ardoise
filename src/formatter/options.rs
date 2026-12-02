//! The settings of the formatters that the editor gives when a project has
//! none of its own: each is a choice or a switch, turned into the arguments
//! of the program. Only what differs from the program's own default is
//! passed. (Generated from one list; each was run with the program.)

use std::collections::BTreeMap;

/// What a setting can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Bool,
    Choice(&'static [&'static str]),
}

/// What a value asks of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frag {
    None,
    /// Arguments as they are.
    Args(Vec<String>),
    /// A `key=value` the program takes in a list of them (rustfmt, taplo) or
    /// a `Key: value` it takes in a block (clang-format).
    Kv(String),
    /// A `key = value` of Ruff's configuration, given on the command line.
    Cfg(String),
    /// An environment variable.
    Env(&'static str, String),
    /// A key of the configuration file written for the program (dprint), by
    /// its path (`typescript.quoteStyle`), with its value.
    Json(&'static str, serde_json::Value),
    /// A line of the `.editorconfig` written for the program (ktlint).
    Line(String),
}

fn a(args: &[&str]) -> Frag {
    Frag::Args(args.iter().map(|s| s.to_string()).collect())
}

fn kv(text: String) -> Frag {
    Frag::Kv(text)
}

fn cfg(text: &str) -> Frag {
    Frag::Cfg(text.to_string())
}

/// A setting of a formatter.
pub struct Opt {
    pub tool: &'static str,
    pub id: &'static str,
    pub kind: Kind,
    /// What the program does without it, as the value would be written.
    pub default: &'static str,
    pub label: fn() -> String,
    pub help: fn() -> String,
    frag: fn(&str) -> Frag,
}

pub const OPTIONS: &[Opt] = &[
    Opt {
        tool: "prettier",
        id: "quote_props",
        kind: Kind::Choice(&["as-needed", "consistent", "preserve"]),
        default: "as-needed",
        label: || t!("fopt.prettier.quote_props").to_string(),
        help: || t!("fopt.prettier.quote_props.help").to_string(),
        frag: |v| a(&["--quote-props", v]),
    },
    Opt {
        tool: "prettier",
        id: "arrow_parens",
        kind: Kind::Choice(&["always", "avoid"]),
        default: "always",
        label: || t!("fopt.prettier.arrow_parens").to_string(),
        help: || t!("fopt.prettier.arrow_parens.help").to_string(),
        frag: |v| a(&["--arrow-parens", v]),
    },
    Opt {
        tool: "prettier",
        id: "bracket_spacing",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.prettier.bracket_spacing").to_string(),
        help: || t!("fopt.prettier.bracket_spacing.help").to_string(),
        frag: |v| {
            if v == "false" {
                a(&["--no-bracket-spacing"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "prettier",
        id: "bracket_same_line",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.prettier.bracket_same_line").to_string(),
        help: || t!("fopt.prettier.bracket_same_line.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--bracket-same-line"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "prettier",
        id: "jsx_single_quote",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.prettier.jsx_single_quote").to_string(),
        help: || t!("fopt.prettier.jsx_single_quote.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--jsx-single-quote"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "prettier",
        id: "object_wrap",
        kind: Kind::Choice(&["preserve", "collapse"]),
        default: "preserve",
        label: || t!("fopt.prettier.object_wrap").to_string(),
        help: || t!("fopt.prettier.object_wrap.help").to_string(),
        frag: |v| a(&["--object-wrap", v]),
    },
    Opt {
        tool: "prettier",
        id: "experimental_ternaries",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.prettier.experimental_ternaries").to_string(),
        help: || t!("fopt.prettier.experimental_ternaries.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--experimental-ternaries"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "prettier",
        id: "operator_position",
        kind: Kind::Choice(&["end", "start"]),
        default: "end",
        label: || t!("fopt.prettier.operator_position").to_string(),
        help: || t!("fopt.prettier.operator_position.help").to_string(),
        frag: |v| a(&["--experimental-operator-position", v]),
    },
    Opt {
        tool: "prettier",
        id: "end_of_line",
        kind: Kind::Choice(&["lf", "crlf", "cr", "auto"]),
        default: "lf",
        label: || t!("fopt.prettier.end_of_line").to_string(),
        help: || t!("fopt.prettier.end_of_line.help").to_string(),
        frag: |v| a(&["--end-of-line", v]),
    },
    Opt {
        tool: "prettier",
        id: "prose_wrap",
        kind: Kind::Choice(&["preserve", "always", "never"]),
        default: "preserve",
        label: || t!("fopt.prettier.prose_wrap").to_string(),
        help: || t!("fopt.prettier.prose_wrap.help").to_string(),
        frag: |v| a(&["--prose-wrap", v]),
    },
    Opt {
        tool: "prettier",
        id: "html_whitespace",
        kind: Kind::Choice(&["css", "strict", "ignore"]),
        default: "css",
        label: || t!("fopt.prettier.html_whitespace").to_string(),
        help: || t!("fopt.prettier.html_whitespace.help").to_string(),
        frag: |v| a(&["--html-whitespace-sensitivity", v]),
    },
    Opt {
        tool: "prettier",
        id: "single_attribute_per_line",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.prettier.single_attribute_per_line").to_string(),
        help: || t!("fopt.prettier.single_attribute_per_line.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--single-attribute-per-line"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "prettier",
        id: "embedded_language",
        kind: Kind::Choice(&["auto", "off"]),
        default: "auto",
        label: || t!("fopt.prettier.embedded_language").to_string(),
        help: || t!("fopt.prettier.embedded_language.help").to_string(),
        frag: |v| a(&["--embedded-language-formatting", v]),
    },
    Opt {
        tool: "prettier",
        id: "vue_indent",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.prettier.vue_indent").to_string(),
        help: || t!("fopt.prettier.vue_indent.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--vue-indent-script-and-style"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "biome",
        id: "line_width",
        kind: Kind::Choice(&["60", "70", "80", "90", "100", "110", "120", "140", "160"]),
        default: "80",
        label: || t!("fopt.biome.line_width").to_string(),
        help: || t!("fopt.biome.line_width.help").to_string(),
        frag: |v| a(&[&format!("--line-width={v}")]),
    },
    Opt {
        tool: "biome",
        id: "line_ending",
        kind: Kind::Choice(&["lf", "crlf", "cr", "auto"]),
        default: "lf",
        label: || t!("fopt.biome.line_ending").to_string(),
        help: || t!("fopt.biome.line_ending.help").to_string(),
        frag: |v| a(&[&format!("--line-ending={v}")]),
    },
    Opt {
        tool: "biome",
        id: "quote_style",
        kind: Kind::Choice(&["double", "single"]),
        default: "double",
        label: || t!("fopt.biome.quote_style").to_string(),
        help: || t!("fopt.biome.quote_style.help").to_string(),
        frag: |v| a(&[&format!("--javascript-formatter-quote-style={v}")]),
    },
    Opt {
        tool: "biome",
        id: "jsx_quote_style",
        kind: Kind::Choice(&["double", "single"]),
        default: "double",
        label: || t!("fopt.biome.jsx_quote_style").to_string(),
        help: || t!("fopt.biome.jsx_quote_style.help").to_string(),
        frag: |v| a(&[&format!("--jsx-quote-style={v}")]),
    },
    Opt {
        tool: "biome",
        id: "quote_properties",
        kind: Kind::Choice(&["as-needed", "preserve"]),
        default: "as-needed",
        label: || t!("fopt.biome.quote_properties").to_string(),
        help: || t!("fopt.biome.quote_properties.help").to_string(),
        frag: |v| a(&[&format!("--quote-properties={v}")]),
    },
    Opt {
        tool: "biome",
        id: "trailing_commas",
        kind: Kind::Choice(&["all", "es5", "none"]),
        default: "all",
        label: || t!("fopt.biome.trailing_commas").to_string(),
        help: || t!("fopt.biome.trailing_commas.help").to_string(),
        frag: |v| a(&[&format!("--trailing-commas={v}")]),
    },
    Opt {
        tool: "biome",
        id: "semicolons",
        kind: Kind::Choice(&["always", "as-needed"]),
        default: "always",
        label: || t!("fopt.biome.semicolons").to_string(),
        help: || t!("fopt.biome.semicolons.help").to_string(),
        frag: |v| a(&[&format!("--semicolons={v}")]),
    },
    Opt {
        tool: "biome",
        id: "arrow_parentheses",
        kind: Kind::Choice(&["always", "as-needed"]),
        default: "always",
        label: || t!("fopt.biome.arrow_parentheses").to_string(),
        help: || t!("fopt.biome.arrow_parentheses.help").to_string(),
        frag: |v| a(&[&format!("--arrow-parentheses={v}")]),
    },
    Opt {
        tool: "biome",
        id: "bracket_same_line",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.biome.bracket_same_line").to_string(),
        help: || t!("fopt.biome.bracket_same_line.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--bracket-same-line=true"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "biome",
        id: "bracket_spacing",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.biome.bracket_spacing").to_string(),
        help: || t!("fopt.biome.bracket_spacing.help").to_string(),
        frag: |v| {
            if v == "false" {
                a(&["--bracket-spacing=false"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "biome",
        id: "attribute_position",
        kind: Kind::Choice(&["auto", "multiline"]),
        default: "auto",
        label: || t!("fopt.biome.attribute_position").to_string(),
        help: || t!("fopt.biome.attribute_position.help").to_string(),
        frag: |v| a(&[&format!("--attribute-position={v}")]),
    },
    Opt {
        tool: "biome",
        id: "expand",
        kind: Kind::Choice(&["auto", "always", "never"]),
        default: "auto",
        label: || t!("fopt.biome.expand").to_string(),
        help: || t!("fopt.biome.expand.help").to_string(),
        frag: |v| a(&[&format!("--expand={v}")]),
    },
    Opt {
        tool: "biome",
        id: "trailing_newline",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.biome.trailing_newline").to_string(),
        help: || t!("fopt.biome.trailing_newline.help").to_string(),
        frag: |v| {
            if v == "false" {
                a(&["--trailing-newline=false"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "black",
        id: "line_length",
        kind: Kind::Choice(&["60", "79", "88", "100", "110", "120", "140"]),
        default: "88",
        label: || t!("fopt.black.line_length").to_string(),
        help: || t!("fopt.black.line_length.help").to_string(),
        frag: |v| a(&[&format!("--line-length={v}")]),
    },
    Opt {
        tool: "black",
        id: "skip_string_normalization",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.black.skip_string_normalization").to_string(),
        help: || t!("fopt.black.skip_string_normalization.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--skip-string-normalization"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "black",
        id: "skip_magic_trailing_comma",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.black.skip_magic_trailing_comma").to_string(),
        help: || t!("fopt.black.skip_magic_trailing_comma.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--skip-magic-trailing-comma"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "black",
        id: "target_version",
        kind: Kind::Choice(&["auto", "py38", "py39", "py310", "py311", "py312", "py313"]),
        default: "auto",
        label: || t!("fopt.black.target_version").to_string(),
        help: || t!("fopt.black.target_version.help").to_string(),
        frag: |v| a(&[&format!("--target-version={v}")]),
    },
    Opt {
        tool: "black",
        id: "preview",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.black.preview").to_string(),
        help: || t!("fopt.black.preview.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--preview"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "ruff",
        id: "line_length",
        kind: Kind::Choice(&["60", "79", "88", "100", "110", "120", "140"]),
        default: "88",
        label: || t!("fopt.ruff.line_length").to_string(),
        help: || t!("fopt.ruff.line_length.help").to_string(),
        frag: |v| a(&[&format!("--line-length={v}")]),
    },
    Opt {
        tool: "ruff",
        id: "indent_style",
        kind: Kind::Choice(&["space", "tab"]),
        default: "space",
        label: || t!("fopt.ruff.indent_style").to_string(),
        help: || t!("fopt.ruff.indent_style.help").to_string(),
        frag: |v| cfg(&format!("format.indent-style = \"{v}\"")),
    },
    Opt {
        tool: "ruff",
        id: "quote_style",
        kind: Kind::Choice(&["double", "single", "preserve"]),
        default: "double",
        label: || t!("fopt.ruff.quote_style").to_string(),
        help: || t!("fopt.ruff.quote_style.help").to_string(),
        frag: |v| cfg(&format!("format.quote-style = \"{v}\"")),
    },
    Opt {
        tool: "ruff",
        id: "skip_magic_trailing_comma",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.ruff.skip_magic_trailing_comma").to_string(),
        help: || t!("fopt.ruff.skip_magic_trailing_comma.help").to_string(),
        frag: |_| cfg("format.skip-magic-trailing-comma = true"),
    },
    Opt {
        tool: "ruff",
        id: "line_ending",
        kind: Kind::Choice(&["auto", "lf", "cr-lf", "native"]),
        default: "auto",
        label: || t!("fopt.ruff.line_ending").to_string(),
        help: || t!("fopt.ruff.line_ending.help").to_string(),
        frag: |v| cfg(&format!("format.line-ending = \"{v}\"")),
    },
    Opt {
        tool: "ruff",
        id: "docstring_code_format",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.ruff.docstring_code_format").to_string(),
        help: || t!("fopt.ruff.docstring_code_format.help").to_string(),
        frag: |_| cfg("format.docstring-code-format = true"),
    },
    Opt {
        tool: "ruff",
        id: "target_version",
        kind: Kind::Choice(&["auto", "py38", "py39", "py310", "py311", "py312", "py313"]),
        default: "auto",
        label: || t!("fopt.ruff.target_version").to_string(),
        help: || t!("fopt.ruff.target_version.help").to_string(),
        frag: |v| a(&[&format!("--target-version={v}")]),
    },
    Opt {
        tool: "ruff",
        id: "preview",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.ruff.preview").to_string(),
        help: || t!("fopt.ruff.preview.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--preview"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "rustfmt",
        id: "max_width",
        kind: Kind::Choice(&["80", "90", "100", "110", "120", "140"]),
        default: "100",
        label: || t!("fopt.rustfmt.max_width").to_string(),
        help: || t!("fopt.rustfmt.max_width.help").to_string(),
        frag: |v| kv(format!("max_width={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "hard_tabs",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.rustfmt.hard_tabs").to_string(),
        help: || t!("fopt.rustfmt.hard_tabs.help").to_string(),
        frag: |v| kv(format!("hard_tabs={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "tab_spaces",
        kind: Kind::Choice(&["2", "3", "4", "8"]),
        default: "4",
        label: || t!("fopt.rustfmt.tab_spaces").to_string(),
        help: || t!("fopt.rustfmt.tab_spaces.help").to_string(),
        frag: |v| kv(format!("tab_spaces={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "newline_style",
        kind: Kind::Choice(&["Auto", "Native", "Unix", "Windows"]),
        default: "Auto",
        label: || t!("fopt.rustfmt.newline_style").to_string(),
        help: || t!("fopt.rustfmt.newline_style.help").to_string(),
        frag: |v| kv(format!("newline_style={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "use_small_heuristics",
        kind: Kind::Choice(&["Default", "Off", "Max"]),
        default: "Default",
        label: || t!("fopt.rustfmt.use_small_heuristics").to_string(),
        help: || t!("fopt.rustfmt.use_small_heuristics.help").to_string(),
        frag: |v| kv(format!("use_small_heuristics={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "reorder_imports",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.reorder_imports").to_string(),
        help: || t!("fopt.rustfmt.reorder_imports.help").to_string(),
        frag: |v| kv(format!("reorder_imports={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "reorder_modules",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.reorder_modules").to_string(),
        help: || t!("fopt.rustfmt.reorder_modules.help").to_string(),
        frag: |v| kv(format!("reorder_modules={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "trailing_comma",
        kind: Kind::Choice(&["Vertical", "Always", "Never"]),
        default: "Vertical",
        label: || t!("fopt.rustfmt.trailing_comma").to_string(),
        help: || t!("fopt.rustfmt.trailing_comma.help").to_string(),
        frag: |v| kv(format!("trailing_comma={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "match_block_trailing_comma",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.rustfmt.match_block_trailing_comma").to_string(),
        help: || t!("fopt.rustfmt.match_block_trailing_comma.help").to_string(),
        frag: |v| kv(format!("match_block_trailing_comma={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "use_field_init_shorthand",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.rustfmt.use_field_init_shorthand").to_string(),
        help: || t!("fopt.rustfmt.use_field_init_shorthand.help").to_string(),
        frag: |v| kv(format!("use_field_init_shorthand={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "use_try_shorthand",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.rustfmt.use_try_shorthand").to_string(),
        help: || t!("fopt.rustfmt.use_try_shorthand.help").to_string(),
        frag: |v| kv(format!("use_try_shorthand={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "fn_params_layout",
        kind: Kind::Choice(&["Tall", "Compressed", "Vertical"]),
        default: "Tall",
        label: || t!("fopt.rustfmt.fn_params_layout").to_string(),
        help: || t!("fopt.rustfmt.fn_params_layout.help").to_string(),
        frag: |v| kv(format!("fn_params_layout={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "empty_item_single_line",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.empty_item_single_line").to_string(),
        help: || t!("fopt.rustfmt.empty_item_single_line.help").to_string(),
        frag: |v| kv(format!("empty_item_single_line={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "struct_lit_single_line",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.struct_lit_single_line").to_string(),
        help: || t!("fopt.rustfmt.struct_lit_single_line.help").to_string(),
        frag: |v| kv(format!("struct_lit_single_line={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "force_explicit_abi",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.force_explicit_abi").to_string(),
        help: || t!("fopt.rustfmt.force_explicit_abi.help").to_string(),
        frag: |v| kv(format!("force_explicit_abi={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "merge_derives",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.merge_derives").to_string(),
        help: || t!("fopt.rustfmt.merge_derives.help").to_string(),
        frag: |v| kv(format!("merge_derives={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "remove_nested_parens",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.rustfmt.remove_nested_parens").to_string(),
        help: || t!("fopt.rustfmt.remove_nested_parens.help").to_string(),
        frag: |v| kv(format!("remove_nested_parens={v}")),
    },
    Opt {
        tool: "rustfmt",
        id: "edition",
        kind: Kind::Choice(&["auto", "2015", "2018", "2021", "2024"]),
        default: "auto",
        label: || t!("fopt.rustfmt.edition").to_string(),
        help: || t!("fopt.rustfmt.edition.help").to_string(),
        frag: |v| a(&["--edition", v]),
    },
    Opt {
        tool: "shfmt",
        id: "indent",
        kind: Kind::Choice(&["0", "2", "3", "4", "8"]),
        default: "0",
        label: || t!("fopt.shfmt.indent").to_string(),
        help: || t!("fopt.shfmt.indent.help").to_string(),
        frag: |v| a(&["-i", v]),
    },
    Opt {
        tool: "shfmt",
        id: "language",
        kind: Kind::Choice(&["auto", "bash", "posix", "mksh", "bats"]),
        default: "auto",
        label: || t!("fopt.shfmt.language").to_string(),
        help: || t!("fopt.shfmt.language.help").to_string(),
        frag: |v| a(&["-ln", v]),
    },
    Opt {
        tool: "shfmt",
        id: "binary_next_line",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.shfmt.binary_next_line").to_string(),
        help: || t!("fopt.shfmt.binary_next_line.help").to_string(),
        frag: |v| if v == "true" { a(&["-bn"]) } else { Frag::None },
    },
    Opt {
        tool: "shfmt",
        id: "case_indent",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.shfmt.case_indent").to_string(),
        help: || t!("fopt.shfmt.case_indent.help").to_string(),
        frag: |v| if v == "true" { a(&["-ci"]) } else { Frag::None },
    },
    Opt {
        tool: "shfmt",
        id: "space_redirects",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.shfmt.space_redirects").to_string(),
        help: || t!("fopt.shfmt.space_redirects.help").to_string(),
        frag: |v| if v == "true" { a(&["-sr"]) } else { Frag::None },
    },
    Opt {
        tool: "shfmt",
        id: "keep_padding",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.shfmt.keep_padding").to_string(),
        help: || t!("fopt.shfmt.keep_padding.help").to_string(),
        frag: |v| if v == "true" { a(&["-kp"]) } else { Frag::None },
    },
    Opt {
        tool: "shfmt",
        id: "func_next_line",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.shfmt.func_next_line").to_string(),
        help: || t!("fopt.shfmt.func_next_line.help").to_string(),
        frag: |v| if v == "true" { a(&["-fn"]) } else { Frag::None },
    },
    Opt {
        tool: "shfmt",
        id: "simplify",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.shfmt.simplify").to_string(),
        help: || t!("fopt.shfmt.simplify.help").to_string(),
        frag: |v| if v == "true" { a(&["-s"]) } else { Frag::None },
    },
    Opt {
        tool: "clang-format",
        id: "BasedOnStyle",
        kind: Kind::Choice(&[
            "LLVM",
            "Google",
            "Chromium",
            "Mozilla",
            "WebKit",
            "Microsoft",
            "GNU",
        ]),
        default: "LLVM",
        label: || t!("fopt.clang-format.BasedOnStyle").to_string(),
        help: || t!("fopt.clang-format.BasedOnStyle.help").to_string(),
        frag: |v| kv(format!("BasedOnStyle: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "IndentWidth",
        kind: Kind::Choice(&["2", "3", "4", "8"]),
        default: "2",
        label: || t!("fopt.clang-format.IndentWidth").to_string(),
        help: || t!("fopt.clang-format.IndentWidth.help").to_string(),
        frag: |v| kv(format!("IndentWidth: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "ColumnLimit",
        kind: Kind::Choice(&["0", "72", "80", "100", "120", "140"]),
        default: "80",
        label: || t!("fopt.clang-format.ColumnLimit").to_string(),
        help: || t!("fopt.clang-format.ColumnLimit.help").to_string(),
        frag: |v| kv(format!("ColumnLimit: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "UseTab",
        kind: Kind::Choice(&[
            "Never",
            "ForIndentation",
            "ForContinuationAndIndentation",
            "AlignWithSpaces",
            "Always",
        ]),
        default: "Never",
        label: || t!("fopt.clang-format.UseTab").to_string(),
        help: || t!("fopt.clang-format.UseTab.help").to_string(),
        frag: |v| kv(format!("UseTab: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "BreakBeforeBraces",
        kind: Kind::Choice(&[
            "Attach",
            "Linux",
            "Mozilla",
            "Stroustrup",
            "Allman",
            "Whitesmiths",
            "GNU",
            "WebKit",
        ]),
        default: "Attach",
        label: || t!("fopt.clang-format.BreakBeforeBraces").to_string(),
        help: || t!("fopt.clang-format.BreakBeforeBraces.help").to_string(),
        frag: |v| kv(format!("BreakBeforeBraces: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "PointerAlignment",
        kind: Kind::Choice(&["Right", "Left", "Middle"]),
        default: "Right",
        label: || t!("fopt.clang-format.PointerAlignment").to_string(),
        help: || t!("fopt.clang-format.PointerAlignment.help").to_string(),
        frag: |v| kv(format!("PointerAlignment: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "AllowShortFunctionsOnASingleLine",
        kind: Kind::Choice(&["All", "None", "InlineOnly", "Inline", "Empty"]),
        default: "All",
        label: || t!("fopt.clang-format.AllowShortFunctionsOnASingleLine").to_string(),
        help: || t!("fopt.clang-format.AllowShortFunctionsOnASingleLine.help").to_string(),
        frag: |v| kv(format!("AllowShortFunctionsOnASingleLine: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "AllowShortIfStatementsOnASingleLine",
        kind: Kind::Choice(&["Never", "WithoutElse", "OnlyFirstIf", "AllIfsAndElse"]),
        default: "Never",
        label: || t!("fopt.clang-format.AllowShortIfStatementsOnASingleLine").to_string(),
        help: || t!("fopt.clang-format.AllowShortIfStatementsOnASingleLine.help").to_string(),
        frag: |v| kv(format!("AllowShortIfStatementsOnASingleLine: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "AllowShortLoopsOnASingleLine",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.clang-format.AllowShortLoopsOnASingleLine").to_string(),
        help: || t!("fopt.clang-format.AllowShortLoopsOnASingleLine.help").to_string(),
        frag: |v| kv(format!("AllowShortLoopsOnASingleLine: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "SpaceBeforeParens",
        kind: Kind::Choice(&[
            "ControlStatements",
            "Never",
            "NonEmptyParentheses",
            "Always",
        ]),
        default: "ControlStatements",
        label: || t!("fopt.clang-format.SpaceBeforeParens").to_string(),
        help: || t!("fopt.clang-format.SpaceBeforeParens.help").to_string(),
        frag: |v| kv(format!("SpaceBeforeParens: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "IndentCaseLabels",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.clang-format.IndentCaseLabels").to_string(),
        help: || t!("fopt.clang-format.IndentCaseLabels.help").to_string(),
        frag: |v| kv(format!("IndentCaseLabels: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "SortIncludes",
        kind: Kind::Choice(&["CaseSensitive", "CaseInsensitive", "Never"]),
        default: "CaseSensitive",
        label: || t!("fopt.clang-format.SortIncludes").to_string(),
        help: || t!("fopt.clang-format.SortIncludes.help").to_string(),
        frag: |v| kv(format!("SortIncludes: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "NamespaceIndentation",
        kind: Kind::Choice(&["None", "Inner", "All"]),
        default: "None",
        label: || t!("fopt.clang-format.NamespaceIndentation").to_string(),
        help: || t!("fopt.clang-format.NamespaceIndentation.help").to_string(),
        frag: |v| kv(format!("NamespaceIndentation: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "AlignAfterOpenBracket",
        kind: Kind::Choice(&["Align", "DontAlign", "AlwaysBreak", "BlockIndent"]),
        default: "Align",
        label: || t!("fopt.clang-format.AlignAfterOpenBracket").to_string(),
        help: || t!("fopt.clang-format.AlignAfterOpenBracket.help").to_string(),
        frag: |v| kv(format!("AlignAfterOpenBracket: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "BinPackArguments",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.clang-format.BinPackArguments").to_string(),
        help: || t!("fopt.clang-format.BinPackArguments.help").to_string(),
        frag: |v| kv(format!("BinPackArguments: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "BinPackParameters",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.clang-format.BinPackParameters").to_string(),
        help: || t!("fopt.clang-format.BinPackParameters.help").to_string(),
        frag: |v| kv(format!("BinPackParameters: {v}")),
    },
    Opt {
        tool: "clang-format",
        id: "SpaceAfterCStyleCast",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.clang-format.SpaceAfterCStyleCast").to_string(),
        help: || t!("fopt.clang-format.SpaceAfterCStyleCast.help").to_string(),
        frag: |v| kv(format!("SpaceAfterCStyleCast: {v}")),
    },
    Opt {
        tool: "stylua",
        id: "column_width",
        kind: Kind::Choice(&["80", "100", "120", "140", "160"]),
        default: "120",
        label: || t!("fopt.stylua.column_width").to_string(),
        help: || t!("fopt.stylua.column_width.help").to_string(),
        frag: |v| a(&["--column-width", v]),
    },
    Opt {
        tool: "stylua",
        id: "indent_type",
        kind: Kind::Choice(&["Tabs", "Spaces"]),
        default: "Tabs",
        label: || t!("fopt.stylua.indent_type").to_string(),
        help: || t!("fopt.stylua.indent_type.help").to_string(),
        frag: |v| a(&["--indent-type", v]),
    },
    Opt {
        tool: "stylua",
        id: "indent_width",
        kind: Kind::Choice(&["2", "3", "4", "8"]),
        default: "4",
        label: || t!("fopt.stylua.indent_width").to_string(),
        help: || t!("fopt.stylua.indent_width.help").to_string(),
        frag: |v| a(&["--indent-width", v]),
    },
    Opt {
        tool: "stylua",
        id: "quote_style",
        kind: Kind::Choice(&[
            "AutoPreferDouble",
            "AutoPreferSingle",
            "ForceDouble",
            "ForceSingle",
        ]),
        default: "AutoPreferDouble",
        label: || t!("fopt.stylua.quote_style").to_string(),
        help: || t!("fopt.stylua.quote_style.help").to_string(),
        frag: |v| a(&["--quote-style", v]),
    },
    Opt {
        tool: "stylua",
        id: "call_parentheses",
        kind: Kind::Choice(&["Always", "NoSingleString", "NoSingleTable", "None", "Input"]),
        default: "Always",
        label: || t!("fopt.stylua.call_parentheses").to_string(),
        help: || t!("fopt.stylua.call_parentheses.help").to_string(),
        frag: |v| a(&["--call-parentheses", v]),
    },
    Opt {
        tool: "stylua",
        id: "collapse_simple_statement",
        kind: Kind::Choice(&[
            "Never",
            "Input",
            "FunctionOnly",
            "ConditionalOnly",
            "Always",
        ]),
        default: "Never",
        label: || t!("fopt.stylua.collapse_simple_statement").to_string(),
        help: || t!("fopt.stylua.collapse_simple_statement.help").to_string(),
        frag: |v| a(&["--collapse-simple-statement", v]),
    },
    Opt {
        tool: "stylua",
        id: "space_after_function_names",
        kind: Kind::Choice(&["Never", "Definitions", "Calls", "Always"]),
        default: "Never",
        label: || t!("fopt.stylua.space_after_function_names").to_string(),
        help: || t!("fopt.stylua.space_after_function_names.help").to_string(),
        frag: |v| a(&["--space-after-function-names", v]),
    },
    Opt {
        tool: "stylua",
        id: "line_endings",
        kind: Kind::Choice(&["Unix", "Windows"]),
        default: "Unix",
        label: || t!("fopt.stylua.line_endings").to_string(),
        help: || t!("fopt.stylua.line_endings.help").to_string(),
        frag: |v| a(&["--line-endings", v]),
    },
    Opt {
        tool: "stylua",
        id: "sort_requires",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.stylua.sort_requires").to_string(),
        help: || t!("fopt.stylua.sort_requires.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--sort-requires"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "stylua",
        id: "preserve_block_newline_gaps",
        kind: Kind::Choice(&["Never", "Preserve"]),
        default: "Never",
        label: || t!("fopt.stylua.preserve_block_newline_gaps").to_string(),
        help: || t!("fopt.stylua.preserve_block_newline_gaps.help").to_string(),
        frag: |v| a(&["--preserve-block-newline-gaps", v]),
    },
    Opt {
        tool: "taplo",
        id: "column_width",
        kind: Kind::Choice(&["60", "80", "100", "120"]),
        default: "80",
        label: || t!("fopt.taplo.column_width").to_string(),
        help: || t!("fopt.taplo.column_width.help").to_string(),
        frag: |v| kv(format!("column_width={v}")),
    },
    Opt {
        tool: "taplo",
        id: "indent_string",
        kind: Kind::Choice(&["2 spaces", "4 spaces", "tab"]),
        default: "2 spaces",
        label: || t!("fopt.taplo.indent_string").to_string(),
        help: || t!("fopt.taplo.indent_string.help").to_string(),
        frag: |v| {
            kv(format!(
                "indent_string={}",
                match v {
                    "4 spaces" => "    ",
                    "tab" => "\t",
                    _ => "  ",
                }
            ))
        },
    },
    Opt {
        tool: "taplo",
        id: "indent_tables",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.indent_tables").to_string(),
        help: || t!("fopt.taplo.indent_tables.help").to_string(),
        frag: |v| kv(format!("indent_tables={v}")),
    },
    Opt {
        tool: "taplo",
        id: "indent_entries",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.indent_entries").to_string(),
        help: || t!("fopt.taplo.indent_entries.help").to_string(),
        frag: |v| kv(format!("indent_entries={v}")),
    },
    Opt {
        tool: "taplo",
        id: "align_entries",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.align_entries").to_string(),
        help: || t!("fopt.taplo.align_entries.help").to_string(),
        frag: |v| kv(format!("align_entries={v}")),
    },
    Opt {
        tool: "taplo",
        id: "align_comments",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.taplo.align_comments").to_string(),
        help: || t!("fopt.taplo.align_comments.help").to_string(),
        frag: |v| kv(format!("align_comments={v}")),
    },
    Opt {
        tool: "taplo",
        id: "array_trailing_comma",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.taplo.array_trailing_comma").to_string(),
        help: || t!("fopt.taplo.array_trailing_comma.help").to_string(),
        frag: |v| kv(format!("array_trailing_comma={v}")),
    },
    Opt {
        tool: "taplo",
        id: "array_auto_expand",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.taplo.array_auto_expand").to_string(),
        help: || t!("fopt.taplo.array_auto_expand.help").to_string(),
        frag: |v| kv(format!("array_auto_expand={v}")),
    },
    Opt {
        tool: "taplo",
        id: "array_auto_collapse",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.taplo.array_auto_collapse").to_string(),
        help: || t!("fopt.taplo.array_auto_collapse.help").to_string(),
        frag: |v| kv(format!("array_auto_collapse={v}")),
    },
    Opt {
        tool: "taplo",
        id: "compact_arrays",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.taplo.compact_arrays").to_string(),
        help: || t!("fopt.taplo.compact_arrays.help").to_string(),
        frag: |v| kv(format!("compact_arrays={v}")),
    },
    Opt {
        tool: "taplo",
        id: "compact_inline_tables",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.compact_inline_tables").to_string(),
        help: || t!("fopt.taplo.compact_inline_tables.help").to_string(),
        frag: |v| kv(format!("compact_inline_tables={v}")),
    },
    Opt {
        tool: "taplo",
        id: "compact_entries",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.compact_entries").to_string(),
        help: || t!("fopt.taplo.compact_entries.help").to_string(),
        frag: |v| kv(format!("compact_entries={v}")),
    },
    Opt {
        tool: "taplo",
        id: "reorder_keys",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.reorder_keys").to_string(),
        help: || t!("fopt.taplo.reorder_keys.help").to_string(),
        frag: |v| kv(format!("reorder_keys={v}")),
    },
    Opt {
        tool: "taplo",
        id: "reorder_arrays",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.reorder_arrays").to_string(),
        help: || t!("fopt.taplo.reorder_arrays.help").to_string(),
        frag: |v| kv(format!("reorder_arrays={v}")),
    },
    Opt {
        tool: "taplo",
        id: "allowed_blank_lines",
        kind: Kind::Choice(&["0", "1", "2", "3"]),
        default: "2",
        label: || t!("fopt.taplo.allowed_blank_lines").to_string(),
        help: || t!("fopt.taplo.allowed_blank_lines.help").to_string(),
        frag: |v| kv(format!("allowed_blank_lines={v}")),
    },
    Opt {
        tool: "taplo",
        id: "trailing_newline",
        kind: Kind::Bool,
        default: "true",
        label: || t!("fopt.taplo.trailing_newline").to_string(),
        help: || t!("fopt.taplo.trailing_newline.help").to_string(),
        frag: |v| kv(format!("trailing_newline={v}")),
    },
    Opt {
        tool: "taplo",
        id: "crlf",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.taplo.crlf").to_string(),
        help: || t!("fopt.taplo.crlf.help").to_string(),
        frag: |v| kv(format!("crlf={v}")),
    },
    Opt {
        tool: "xmllint",
        id: "indent",
        kind: Kind::Choice(&["2 spaces", "4 spaces", "tab"]),
        default: "2 spaces",
        label: || t!("fopt.xmllint.indent").to_string(),
        help: || t!("fopt.xmllint.indent.help").to_string(),
        frag: |v| {
            Frag::Env(
                "XMLLINT_INDENT",
                match v {
                    "4 spaces" => "    ".into(),
                    "tab" => "\t".into(),
                    _ => "  ".into(),
                },
            )
        },
    },
    Opt {
        tool: "xmllint",
        id: "recover",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.xmllint.recover").to_string(),
        help: || t!("fopt.xmllint.recover.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--recover"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "xmllint",
        id: "nsclean",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.xmllint.nsclean").to_string(),
        help: || t!("fopt.xmllint.nsclean.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--nsclean"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "xmllint",
        id: "dropdtd",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.xmllint.dropdtd").to_string(),
        help: || t!("fopt.xmllint.dropdtd.help").to_string(),
        frag: |v| {
            if v == "true" {
                a(&["--dropdtd"])
            } else {
                Frag::None
            }
        },
    },
    Opt {
        tool: "gofmt",
        id: "simplify",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.gofmt.simplify").to_string(),
        help: || t!("fopt.gofmt.simplify.help").to_string(),
        frag: |v| if v == "true" { a(&["-s"]) } else { Frag::None },
    },
    Opt {
        tool: "dprint",
        id: "line_width",
        kind: Kind::Choice(&["80", "100", "120", "140"]),
        default: "80",
        label: || t!("fopt.dprint.line_width").to_string(),
        help: || t!("fopt.dprint.line_width.help").to_string(),
        frag: |v| Frag::Json("lineWidth", v.parse::<u32>().unwrap_or(80).into()),
    },
    Opt {
        tool: "dprint",
        id: "indent_width",
        kind: Kind::Choice(&["2", "3", "4", "8"]),
        default: "2",
        label: || t!("fopt.dprint.indent_width").to_string(),
        help: || t!("fopt.dprint.indent_width.help").to_string(),
        frag: |v| Frag::Json("indentWidth", v.parse::<u32>().unwrap_or(2).into()),
    },
    Opt {
        tool: "dprint",
        id: "use_tabs",
        kind: Kind::Bool,
        default: "false",
        label: || t!("fopt.dprint.use_tabs").to_string(),
        help: || t!("fopt.dprint.use_tabs.help").to_string(),
        frag: |v| Frag::Json("useTabs", (v == "true").into()),
    },
    Opt {
        tool: "dprint",
        id: "new_line_kind",
        kind: Kind::Choice(&["lf", "crlf", "auto", "system"]),
        default: "lf",
        label: || t!("fopt.dprint.new_line_kind").to_string(),
        help: || t!("fopt.dprint.new_line_kind.help").to_string(),
        frag: |v| Frag::Json("newLineKind", v.into()),
    },
    Opt {
        tool: "dprint",
        id: "quote_style",
        kind: Kind::Choice(&[
            "alwaysDouble",
            "alwaysSingle",
            "preferDouble",
            "preferSingle",
        ]),
        default: "alwaysDouble",
        label: || t!("fopt.dprint.quote_style").to_string(),
        help: || t!("fopt.dprint.quote_style.help").to_string(),
        frag: |v| Frag::Json("typescript.quoteStyle", v.into()),
    },
    Opt {
        tool: "dprint",
        id: "semicolons",
        kind: Kind::Choice(&["prefer", "always", "asi"]),
        default: "prefer",
        label: || t!("fopt.dprint.semicolons").to_string(),
        help: || t!("fopt.dprint.semicolons.help").to_string(),
        frag: |v| Frag::Json("typescript.semicolons", v.into()),
    },
    Opt {
        tool: "dprint",
        id: "trailing_commas",
        kind: Kind::Choice(&["onlyMultiLine", "always", "never"]),
        default: "onlyMultiLine",
        label: || t!("fopt.dprint.trailing_commas").to_string(),
        help: || t!("fopt.dprint.trailing_commas.help").to_string(),
        frag: |v| Frag::Json("typescript.trailingCommas", v.into()),
    },
    Opt {
        tool: "ktlint",
        id: "code_style",
        kind: Kind::Choice(&["ktlint_official", "intellij_idea", "android_studio"]),
        default: "ktlint_official",
        label: || t!("fopt.ktlint.code_style").to_string(),
        help: || t!("fopt.ktlint.code_style.help").to_string(),
        frag: |v| Frag::Line(format!("ktlint_code_style = {v}")),
    },
    Opt {
        tool: "ktlint",
        id: "indent_size",
        kind: Kind::Choice(&["2", "4", "8"]),
        default: "4",
        label: || t!("fopt.ktlint.indent_size").to_string(),
        help: || t!("fopt.ktlint.indent_size.help").to_string(),
        frag: |v| Frag::Line(format!("indent_size = {v}")),
    },
    Opt {
        tool: "ktlint",
        id: "indent_style",
        kind: Kind::Choice(&["space", "tab"]),
        default: "space",
        label: || t!("fopt.ktlint.indent_style").to_string(),
        help: || t!("fopt.ktlint.indent_style.help").to_string(),
        frag: |v| Frag::Line(format!("indent_style = {v}")),
    },
    Opt {
        tool: "ktlint",
        id: "max_line_length",
        kind: Kind::Choice(&["off", "80", "100", "120", "140"]),
        default: "off",
        label: || t!("fopt.ktlint.max_line_length").to_string(),
        help: || t!("fopt.ktlint.max_line_length.help").to_string(),
        frag: |v| Frag::Line(format!("max_line_length = {v}")),
    },
    Opt {
        tool: "ktlint",
        id: "insert_final_newline",
        kind: Kind::Choice(&["true", "false"]),
        default: "true",
        label: || t!("fopt.ktlint.insert_final_newline").to_string(),
        help: || t!("fopt.ktlint.insert_final_newline.help").to_string(),
        frag: |v| Frag::Line(format!("insert_final_newline = {v}")),
    },
];

/// The settings of a formatter, in the order they are shown.
pub fn of(tool: &str) -> impl Iterator<Item = &'static Opt> + '_ {
    OPTIONS.iter().filter(move |o| o.tool == tool)
}

/// Whether the editor has settings for the formatter.
pub fn has(tool: &str) -> bool {
    of(tool).next().is_some()
}

/// What the user chose for a setting (its default when nothing).
pub fn value<'a>(opt: &'a Opt, chosen: &'a BTreeMap<String, String>) -> &'a str {
    chosen.get(opt.id).map_or(opt.default, String::as_str)
}

/// What dprint formats when the editor gives it its configuration: the
/// plugins, by name and version.
pub const DPRINT_PLUGINS: [&str; 4] = [
    "npm:@dprint/typescript@0.101.0",
    "npm:@dprint/json@0.26.0",
    "npm:@dprint/markdown@0.29.1",
    "npm:@dprint/toml@0.10.0",
];

/// What the settings of a tool add to the way it is run.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Extra {
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// The configuration file to write for the program: its name and its
    /// text. Its path takes the place of `{file}` in the arguments.
    pub file: Option<(&'static str, String)>,
}

/// The arguments and the environment of a tool for the values chosen: only
/// those that differ from the program's own.
pub fn extra(tool: &str, chosen: &BTreeMap<String, String>) -> Extra {
    let mut out = Extra::default();
    let (mut kvs, mut cfgs) = (Vec::new(), Vec::new());
    let mut json = serde_json::Map::new();
    let mut lines: Vec<String> = Vec::new();
    for opt in of(tool) {
        let v = value(opt, chosen);
        if v == opt.default {
            continue;
        }
        match (opt.frag)(v) {
            Frag::None => {}
            Frag::Json(path, value) => {
                let mut at = &mut json;
                let mut keys = path.split('.').peekable();
                while let Some(key) = keys.next() {
                    if keys.peek().is_none() {
                        at.insert(key.to_string(), value.clone());
                    } else {
                        at = at
                            .entry(key.to_string())
                            .or_insert_with(|| serde_json::Value::Object(Default::default()))
                            .as_object_mut()
                            .expect("an object");
                    }
                }
            }
            Frag::Line(text) => lines.push(text),
            Frag::Args(args) => out.args.extend(args),
            Frag::Kv(text) => kvs.push(text),
            Frag::Cfg(text) => cfgs.push(text),
            Frag::Env(name, value) => out.env.push((name.to_string(), value)),
        }
    }
    for text in cfgs {
        out.args.extend(["--config".to_string(), text]);
    }
    // dprint knows nothing without a configuration: one is written, with the
    // languages it formats.
    if tool == "dprint" {
        let mut config = serde_json::Map::new();
        config.insert(
            "plugins".into(),
            serde_json::Value::Array(
                DPRINT_PLUGINS
                    .iter()
                    .map(|p| serde_json::Value::String((*p).to_string()))
                    .collect(),
            ),
        );
        config.extend(json);
        out.file = Some((
            "dprint.json",
            serde_json::to_string_pretty(&config).unwrap_or_default(),
        ));
        out.args
            .extend(["--config".to_string(), "{file}".to_string()]);
        return out;
    }
    if tool == "ktlint" && !lines.is_empty() {
        out.file = Some((
            ".editorconfig",
            format!("root = true\n\n[*.{{kt,kts}}]\n{}\n", lines.join("\n")),
        ));
        out.args.push("--editorconfig={file}".to_string());
    }
    if kvs.is_empty() {
        return out;
    }
    match tool {
        "rustfmt" => out.args.extend(["--config".to_string(), kvs.join(",")]),
        "clang-format" => out.args.push(format!("--style={{{}}}", kvs.join(", "))),
        _ => {
            for text in kvs {
                out.args.extend(["--option".to_string(), text]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn each_default_is_one_of_the_choices_and_nothing_chosen_adds_nothing() {
        for opt in OPTIONS {
            match opt.kind {
                Kind::Bool => assert!(["true", "false"].contains(&opt.default), "{}", opt.id),
                Kind::Choice(all) => assert!(all.contains(&opt.default), "{}", opt.id),
            }
        }
        for tool in crate::formatter::catalog::TOOLS {
            let nothing = extra(tool.id, &BTreeMap::new());
            if tool.id == "dprint" {
                // It cannot run without a configuration: one is always written.
                assert!(nothing.file.is_some() && nothing.args.contains(&"{file}".to_string()));
            } else {
                assert_eq!(nothing, Extra::default(), "{}", tool.id);
            }
        }
    }

    #[test]
    fn every_setting_belongs_to_a_known_tool_once_and_has_its_texts() {
        let mut seen = std::collections::HashSet::new();
        for locale in ["en", "fr"] {
            rust_i18n::set_locale(locale);
            for opt in OPTIONS {
                assert!(
                    crate::formatter::catalog::tool(opt.tool).is_some(),
                    "{}",
                    opt.tool
                );
                let key = format!("fopt.{}.{}", opt.tool, opt.id);
                assert!(!(opt.label)().starts_with("fopt."), "{key}");
                assert!(!(opt.help)().starts_with("fopt."), "{key}");
                if locale == "en" {
                    assert!(seen.insert((opt.tool, opt.id)), "{key} twice");
                }
            }
        }
        rust_i18n::set_locale("en");
    }

    #[test]
    fn the_values_become_the_arguments_of_each_program() {
        let rust = extra(
            "rustfmt",
            &chosen(&[("max_width", "120"), ("hard_tabs", "true")]),
        );
        assert_eq!(rust.args, ["--config", "max_width=120,hard_tabs=true"]);
        let clang = extra(
            "clang-format",
            &chosen(&[("BasedOnStyle", "Google"), ("IndentWidth", "4")]),
        );
        assert_eq!(
            clang.args,
            ["--style={BasedOnStyle: Google, IndentWidth: 4}"]
        );
        let taplo = extra(
            "taplo",
            &chosen(&[("column_width", "100"), ("crlf", "true")]),
        );
        assert_eq!(
            taplo.args,
            ["--option", "column_width=100", "--option", "crlf=true"]
        );
        let ruff = extra(
            "ruff",
            &chosen(&[("quote_style", "single"), ("line_length", "100")]),
        );
        assert_eq!(
            ruff.args,
            [
                "--line-length=100",
                "--config",
                "format.quote-style = \"single\""
            ]
        );
        let black = extra("black", &chosen(&[("skip_string_normalization", "true")]));
        assert_eq!(black.args, ["--skip-string-normalization"]);
        // A value equal to the default is not passed.
        assert_eq!(
            extra("black", &chosen(&[("line_length", "88")])),
            Extra::default()
        );
        let shfmt = extra(
            "shfmt",
            &chosen(&[("indent", "4"), ("case_indent", "true")]),
        );
        assert_eq!(shfmt.args, ["-i", "4", "-ci"]);
        let xml = extra("xmllint", &chosen(&[("indent", "tab")]));
        assert_eq!(xml.env, [("XMLLINT_INDENT".to_string(), "	".to_string())]);
    }

    /// Runs each tool that is there with every value of every setting, to see
    /// it takes them: `FORMATTERS=/dir/one:/dir/two cargo test every_value_is_taken
    /// -- --ignored --nocapture` (the folders hold the programs).
    #[test]
    #[ignore]
    fn every_value_is_taken_by_its_program() {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let Ok(dirs) = std::env::var("FORMATTERS") else {
            return;
        };
        let find = |program: &str| {
            std::env::split_paths(&dirs)
                .map(|d| d.join(program))
                .find(|p| p.is_file())
        };
        let sample = |tool: &str| {
            match tool {
            "prettier" | "biome" => ("a.tsx", "const a = {b:1,'c':2}; const f = (x) => <div className=\"a\" id='b'>{x}</div>\nlet s = 'it\\'s'\n"),
            "black" | "ruff" => ("a.py", "x = {  'a':1,\n'b':[1,2,3]}\ndef f( a,b ):\n  return a+b\n"),
            "rustfmt" => ("a.rs", "use std::fmt;use std::io;\nfn main(){let x=vec![1,2,3];}\n"),
            "shfmt" => ("a.sh", "if [ -f a ] && [ -f b ]\nthen\n  case $x in a) echo 1;; esac\nfi\n"),
            "clang-format" => ("a.cpp", "int main(){int *p=0;if(p)return 1;for(;;){}}\n"),
            "stylua" => ("a.lua", "local a = {1,2}\nprint( 'x' )\n"),
            "taplo" => ("a.toml", "b=1\n[t]\nz=[1,2]\na = 2\n"),
            "dprint" => ("a.ts", "const a = {b:1,'c':2};\nfunction f( x ){return x+1}\n"),
            _ => ("a.txt", ""),
        }
        };
        let mut failures = Vec::new();
        let mut ran = 0;
        for tool in crate::formatter::catalog::TOOLS {
            let Some(program) = find(tool.program) else {
                println!("skipped {} (not found)", tool.id);
                continue;
            };
            let (name, text) = sample(tool.id);
            for opt in of(tool.id) {
                let values: Vec<&str> = match opt.kind {
                    Kind::Bool => vec!["true", "false"],
                    Kind::Choice(all) => all.to_vec(),
                };
                for v in values {
                    let style = crate::formatter::Style {
                        prettier: Default::default(),
                        spaces: true,
                        width: 2,
                        options: BTreeMap::from([(
                            tool.id.to_string(),
                            BTreeMap::from([(opt.id.to_string(), v.to_string())]),
                        )]),
                    };
                    let dir = tempfile::tempdir().unwrap();
                    let mut args =
                        crate::formatter::arguments(tool.id, name, Some(dir.path()), &style);
                    let file = crate::formatter::config_file(tool.id, Some(dir.path()), &style);
                    let _folder = crate::formatter::place_file(&mut args, file);
                    let env = crate::formatter::environment(tool.id, Some(dir.path()), &style);
                    let mut child = Command::new(&program)
                        .args(&args)
                        .envs(env.iter().map(|(k, v)| (k, v)))
                        .current_dir(dir.path())
                        .stdin(Stdio::piped())
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .unwrap();
                    child
                        .stdin
                        .take()
                        .unwrap()
                        .write_all(text.as_bytes())
                        .unwrap();
                    let out = child.wait_with_output().unwrap();
                    ran += 1;
                    let err = String::from_utf8_lossy(&out.stderr);
                    let warned = err.contains("nstable") || err.contains("Warning");
                    if !out.status.success() || warned {
                        failures.push(format!(
                            "{} {}={v}: {args:?}: {}",
                            tool.id,
                            opt.id,
                            err.trim()
                        ));
                    }
                }
            }
        }
        println!("{ran} runs");
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
