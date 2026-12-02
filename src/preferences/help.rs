//! The help of the Preferences: a small “?” by a page, a block or a setting,
//! with a bubble that says what the setting does and what it is by default.
//! And what ties a row to the settings it changes: its dot when a change
//! waits.

use std::cell::RefCell;
use std::collections::HashMap;

use iced::widget::{button, column, container, row, text, tooltip};
use iced::{Alignment, Element, Length};

use super::groups::Group;
use super::{PreferencesMessage, PrefsPage};
use crate::app::Message;
use crate::config::Config;
use crate::theme;

/// A setting of the editor: the fields it changes, its label and its help.
pub struct Spec {
    pub fields: &'static [&'static str],
    pub label: fn() -> String,
    pub body: fn() -> String,
}

pub const SPECS: &[Spec] = &[
    Spec {
        fields: &["ui_scale"],
        label: || t!("prefs.ui_scale").to_string(),
        body: || t!("help.ui_scale").to_string(),
    },
    Spec {
        fields: &["line_height"],
        label: || t!("prefs.line_height").to_string(),
        body: || t!("help.line_height").to_string(),
    },
    Spec {
        fields: &["ligatures"],
        label: || t!("prefs.ligatures").to_string(),
        body: || t!("help.ligatures").to_string(),
    },
    Spec {
        fields: &["cursor_shape"],
        label: || t!("prefs.cursor_shape").to_string(),
        body: || t!("help.cursor_shape").to_string(),
    },
    Spec {
        fields: &["cursor_blink"],
        label: || t!("prefs.cursor_blink").to_string(),
        body: || t!("help.cursor_blink").to_string(),
    },
    Spec {
        fields: &["auto_save_delay_ms"],
        label: || t!("prefs.auto_save_delay").to_string(),
        body: || t!("help.auto_save_delay").to_string(),
    },
    Spec {
        fields: &["external_changes"],
        label: || t!("prefs.external_changes").to_string(),
        body: || t!("help.external_changes").to_string(),
    },
    Spec {
        fields: &["max_open_mb"],
        label: || t!("prefs.max_open_mb").to_string(),
        body: || t!("help.max_open_mb").to_string(),
    },
    Spec {
        fields: &["recent_files_max"],
        label: || t!("prefs.recent_files_max").to_string(),
        body: || t!("help.recent_files_max").to_string(),
    },
    Spec {
        fields: &["confirm_quit"],
        label: || t!("prefs.confirm_quit").to_string(),
        body: || t!("help.confirm_quit").to_string(),
    },
    Spec {
        fields: &["format_selection_only"],
        label: || t!("prefs.format_selection_only").to_string(),
        body: || t!("help.format_selection_only").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.history_recent_files").to_string(),
        body: || t!("help.history_recent_files").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.history_find").to_string(),
        body: || t!("help.history_find").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.history_replace").to_string(),
        body: || t!("help.history_replace").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.history_hosts").to_string(),
        body: || t!("help.history_hosts").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.snippet_new").to_string(),
        body: || t!("help.snippet_new").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.trust_title").to_string(),
        body: || t!("help.trust_title").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.abbreviations_title").to_string(),
        body: || t!("help.abbreviations_title").to_string(),
    },
    Spec {
        fields: &["prettier"],
        label: || t!("formatting.single_quote").to_string(),
        body: || t!("help.prettier_single_quote").to_string(),
    },
    Spec {
        fields: &["prettier"],
        label: || t!("formatting.semicolons").to_string(),
        body: || t!("help.prettier_semicolons").to_string(),
    },
    Spec {
        fields: &["prettier"],
        label: || t!("formatting.trailing_commas").to_string(),
        body: || t!("help.prettier_trailing_commas").to_string(),
    },
    Spec {
        fields: &["prettier"],
        label: || t!("formatting.print_width").to_string(),
        body: || t!("help.prettier_print_width").to_string(),
    },
    Spec {
        fields: &["lint_colors"],
        label: || t!("lint.color_error").to_string(),
        body: || t!("help.lint_color_error").to_string(),
    },
    Spec {
        fields: &["lint_colors"],
        label: || t!("lint.color_warning").to_string(),
        body: || t!("help.lint_color_warning").to_string(),
    },
    Spec {
        fields: &["lint_colors"],
        label: || t!("lint.color_info").to_string(),
        body: || t!("help.lint_color_info").to_string(),
    },
    Spec {
        fields: &["lint_colors"],
        label: || t!("lint.color_hint").to_string(),
        body: || t!("help.lint_color_hint").to_string(),
    },
    Spec {
        fields: &["lint_enabled"],
        label: || t!("lint.enabled").to_string(),
        body: || t!("help.lint_enabled").to_string(),
    },
    Spec {
        fields: &["lint_highlight"],
        label: || t!("lint.highlight").to_string(),
        body: || t!("help.lint_highlight").to_string(),
    },
    Spec {
        fields: &["lint_on_open"],
        label: || t!("lint.on_open").to_string(),
        body: || t!("help.lint_on_open").to_string(),
    },
    Spec {
        fields: &["lint_trigger"],
        label: || t!("lint.trigger").to_string(),
        body: || t!("help.lint_trigger").to_string(),
    },
    Spec {
        fields: &["lint_level"],
        label: || t!("lint.level").to_string(),
        body: || t!("help.lint_level").to_string(),
    },
    Spec {
        fields: &["lint_fix_level"],
        label: || t!("lint.fix_level").to_string(),
        body: || t!("help.lint_fix_level").to_string(),
    },
    Spec {
        fields: &["lint_fix_on_save"],
        label: || t!("lint.fix_on_save").to_string(),
        body: || t!("help.lint_fix_on_save").to_string(),
    },
    Spec {
        fields: &["font_size"],
        label: || t!("prefs.font_size").to_string(),
        body: || t!("help.font_size").to_string(),
    },
    Spec {
        fields: &["font_family"],
        label: || t!("prefs.font_family").to_string(),
        body: || t!("help.font_family").to_string(),
    },
    Spec {
        fields: &["show_line_numbers"],
        label: || t!("prefs.show_line_numbers").to_string(),
        body: || t!("help.show_line_numbers").to_string(),
    },
    Spec {
        fields: &["highlight_current_line"],
        label: || t!("prefs.highlight_current_line").to_string(),
        body: || t!("help.highlight_current_line").to_string(),
    },
    Spec {
        fields: &["show_minimap"],
        label: || t!("prefs.show_minimap").to_string(),
        body: || t!("help.show_minimap").to_string(),
    },
    Spec {
        fields: &["show_page_guide"],
        label: || t!("prefs.show_page_guide").to_string(),
        body: || t!("help.show_page_guide").to_string(),
    },
    Spec {
        fields: &["page_guide_column"],
        label: || t!("prefs.page_guide_column").to_string(),
        body: || t!("help.page_guide_column").to_string(),
    },
    Spec {
        fields: &["show_indent_guides"],
        label: || t!("prefs.show_indent_guides").to_string(),
        body: || t!("help.show_indent_guides").to_string(),
    },
    Spec {
        fields: &["show_whitespace"],
        label: || t!("prefs.show_whitespace").to_string(),
        body: || t!("help.show_whitespace").to_string(),
    },
    Spec {
        fields: &["word_wrap"],
        label: || t!("prefs.word_wrap").to_string(),
        body: || t!("help.word_wrap").to_string(),
    },
    Spec {
        fields: &["tab_width"],
        label: || t!("prefs.tab_width").to_string(),
        body: || t!("help.tab_width").to_string(),
    },
    Spec {
        fields: &["use_spaces"],
        label: || t!("prefs.use_spaces").to_string(),
        body: || t!("help.use_spaces").to_string(),
    },
    Spec {
        fields: &["auto_indent"],
        label: || t!("prefs.auto_indent").to_string(),
        body: || t!("help.auto_indent").to_string(),
    },
    Spec {
        fields: &["detect_indent"],
        label: || t!("prefs.detect_indent").to_string(),
        body: || t!("help.detect_indent").to_string(),
    },
    Spec {
        fields: &["autocomplete_brackets"],
        label: || t!("prefs.autocomplete_brackets").to_string(),
        body: || t!("help.autocomplete_brackets").to_string(),
    },
    Spec {
        fields: &["autocomplete_quotes"],
        label: || t!("prefs.autocomplete_quotes").to_string(),
        body: || t!("help.autocomplete_quotes").to_string(),
    },
    Spec {
        fields: &["match_brackets"],
        label: || t!("prefs.match_brackets").to_string(),
        body: || t!("help.match_brackets").to_string(),
    },
    Spec {
        fields: &["highlight_word"],
        label: || t!("prefs.highlight_word").to_string(),
        body: || t!("help.highlight_word").to_string(),
    },
    Spec {
        fields: &["camel_double_click"],
        label: || t!("prefs.camel_double_click").to_string(),
        body: || t!("help.camel_double_click").to_string(),
    },
    Spec {
        fields: &["camel_keyboard"],
        label: || t!("prefs.camel_keyboard").to_string(),
        body: || t!("help.camel_keyboard").to_string(),
    },
    Spec {
        fields: &["completion_enabled"],
        label: || t!("prefs.completion").to_string(),
        body: || t!("help.completion").to_string(),
    },
    Spec {
        fields: &["completion_auto"],
        label: || t!("prefs.completion_auto").to_string(),
        body: || t!("help.completion_auto").to_string(),
    },
    Spec {
        fields: &["completion_options"],
        label: || t!("prefs.completion_ts_imports").to_string(),
        body: || t!("help.completion_ts_imports").to_string(),
    },
    Spec {
        fields: &["completion_options"],
        label: || t!("prefs.completion_rust_imports").to_string(),
        body: || t!("help.completion_rust_imports").to_string(),
    },
    Spec {
        fields: &["completion_options"],
        label: || t!("prefs.completion_rust_postfix").to_string(),
        body: || t!("help.completion_rust_postfix").to_string(),
    },
    Spec {
        fields: &["completion_options"],
        label: || t!("prefs.completion_rust_arguments").to_string(),
        body: || t!("help.completion_rust_arguments").to_string(),
    },
    Spec {
        fields: &["completion_options"],
        label: || t!("prefs.completion_python_imports").to_string(),
        body: || t!("help.completion_python_imports").to_string(),
    },
    Spec {
        fields: &["auto_save"],
        label: || t!("prefs.auto_save").to_string(),
        body: || t!("help.auto_save").to_string(),
    },
    Spec {
        fields: &["format_on_save"],
        label: || t!("prefs.format_on_save").to_string(),
        body: || t!("help.format_on_save").to_string(),
    },
    Spec {
        fields: &["trim_trailing_whitespace"],
        label: || t!("prefs.trim_trailing_whitespace").to_string(),
        body: || t!("help.trim_trailing_whitespace").to_string(),
    },
    Spec {
        fields: &["final_newline_on_save"],
        label: || t!("prefs.final_newline_on_save").to_string(),
        body: || t!("help.final_newline_on_save").to_string(),
    },
    Spec {
        fields: &["default_encoding"],
        label: || t!("prefs.default_encoding").to_string(),
        body: || t!("help.default_encoding").to_string(),
    },
    Spec {
        fields: &["default_line_ending"],
        label: || t!("prefs.default_line_ending").to_string(),
        body: || t!("help.default_line_ending").to_string(),
    },
    Spec {
        fields: &["everywhere_text"],
        label: || t!("prefs.everywhere_text").to_string(),
        body: || t!("help.everywhere_text").to_string(),
    },
    Spec {
        fields: &["projects_exclude"],
        label: || t!("prefs.projects_exclude").to_string(),
        body: || t!("help.projects_exclude").to_string(),
    },
    Spec {
        fields: &["scratch_dir"],
        label: || t!("prefs.scratch_dir").to_string(),
        body: || t!("help.scratch_dir").to_string(),
    },
    Spec {
        fields: &["locale"],
        label: || t!("prefs.language").to_string(),
        body: || t!("help.language").to_string(),
    },
    Spec {
        fields: &["dark_mode"],
        label: || t!("prefs.theme").to_string(),
        body: || t!("help.theme").to_string(),
    },
    Spec {
        fields: &["high_contrast"],
        label: || t!("prefs.high_contrast").to_string(),
        body: || t!("help.high_contrast").to_string(),
    },
    Spec {
        fields: &["everywhere_git"],
        label: || t!("prefs.everywhere_plugins").to_string(),
        body: || t!("help.everywhere_plugins").to_string(),
    },
    Spec {
        fields: &["projects_hide_ignored"],
        label: || t!("sidebar.hide_ignored").to_string(),
        body: || t!("help.hide_ignored").to_string(),
    },
    Spec {
        fields: &["spell_check"],
        label: || t!("prefs.spell_check").to_string(),
        body: || t!("help.spell_check").to_string(),
    },
    Spec {
        fields: &["spell_language"],
        label: || t!("prefs.spell_language").to_string(),
        body: || t!("help.spell_language").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.panel_files").to_string(),
        body: || t!("help.panel_files").to_string(),
    },
    Spec {
        fields: &[],
        label: || t!("prefs.panel_projects").to_string(),
        body: || t!("help.panel_projects").to_string(),
    },
];

/// What a block says of itself.
pub fn group_body(group: Group) -> String {
    match group {
        Group::Display => t!("help.group_display"),
        Group::Indentation => t!("help.group_indentation"),
        Group::Typing => t!("help.group_typing"),
        Group::Completion | Group::ServerCompletion => t!("help.group_completion"),
        Group::Files => t!("help.group_files"),
        Group::Search => t!("help.group_search"),
        Group::Panels => t!("help.group_panels"),
        Group::Projects => t!("help.group_projects"),
        Group::Scratch => t!("help.group_scratch"),
        Group::Snippets => t!("help.group_snippets"),
        Group::Trust => t!("help.group_trust"),
        Group::History => t!("help.group_history"),
        Group::Language => t!("help.group_language"),
        Group::Appearance => t!("help.group_appearance"),
        Group::Git => t!("help.group_git"),
        Group::Spelling => t!("help.group_spelling"),
    }
    .to_string()
}

/// What a page says of itself (the page of a plugin says nothing).
pub fn page_body(page: PrefsPage) -> Option<String> {
    Some(
        match page {
            PrefsPage::Editor => t!("help.page_editor"),
            PrefsPage::Appearance => t!("help.page_appearance"),
            PrefsPage::Snippets => t!("help.page_snippets"),
            PrefsPage::Shortcuts => t!("help.page_shortcuts"),
            PrefsPage::Formatting => t!("help.page_formatting"),
            PrefsPage::Servers => t!("help.page_servers"),
            PrefsPage::Plugins => t!("help.page_plugins"),
            PrefsPage::Lint => t!("help.page_lint"),
            PrefsPage::PluginSettings => return None,
        }
        .to_string(),
    )
}

thread_local! {
    /// The label of each setting, in the language of the moment, to the
    /// place of its spec.
    static BY_LABEL: RefCell<(String, HashMap<String, usize>)> =
        RefCell::new((String::new(), HashMap::new()));
    /// Whether the theme is dark, and the fields changed and not applied,
    /// while a page is made.
    static PENDING: RefCell<(bool, Vec<String>, f32)> = const { RefCell::new((true, Vec::new(), 1000.0)) };
}

/// Runs `make` knowing which fields wait for Apply.
pub fn with_pending<T>(
    dark: bool,
    pending: Vec<String>,
    width: f32,
    make: impl FnOnce() -> T,
) -> T {
    let before = PENDING.with(|p| p.replace((dark, pending, width)));
    let made = make();
    PENDING.with(|p| *p.borrow_mut() = before);
    made
}

/// The spec of the setting that has this label.
pub fn spec_of(label: &str) -> Option<&'static Spec> {
    BY_LABEL.with(|cache| {
        let mut cache = cache.borrow_mut();
        let locale = rust_i18n::locale().to_string();
        if cache.0 != locale {
            cache.1 = SPECS
                .iter()
                .enumerate()
                .map(|(i, spec)| ((spec.label)(), i))
                .collect();
            cache.0 = locale;
        }
        cache.1.get(label).map(|i| &SPECS[*i])
    })
}

/// The room the page has, in pixels: the tables fold their lines when it is
/// short.
pub fn room() -> f32 {
    PENDING.with(|p| p.borrow().2)
}

/// Whether the theme of the page being made is dark.
pub fn dark() -> bool {
    PENDING.with(|p| p.borrow().0)
}

/// Whether a change waits in one of the fields.
pub fn waiting(fields: &[&str]) -> bool {
    PENDING.with(|p| {
        let pending = &p.borrow().1;
        fields.iter().any(|f| pending.iter().any(|p| p == f))
    })
}

/// How the default of a field reads, if it can be said in a few words.
pub fn default_of(field: &str) -> Option<String> {
    let all = serde_json::to_value(Config::default()).ok()?;
    match all.get(field)? {
        serde_json::Value::Bool(true) => Some(t!("help.on").to_string()),
        serde_json::Value::Bool(false) => Some(t!("help.off").to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::String(s) if !s.is_empty() && s.len() < 24 => Some(s.clone()),
        _ => None,
    }
}

/// The round “?”: its bubble comes when the pointer is over it.
pub fn button_for<'a>(
    dark: bool,
    title: String,
    body: String,
    default: Option<String>,
) -> Element<'a, Message> {
    let p = theme::palette(dark);
    let mut bubble = column![
        text(title).size(12.5).font(theme::UI_BOLD).color(p.text),
        text(body).size(12).color(theme::muted_strong(dark)),
    ]
    .spacing(6);
    if let Some(default) = default {
        bubble = bubble.push(
            text(t!("help.default", value = default.as_str()).to_string())
                .size(12)
                .font(theme::MONO)
                .color(p.accent),
        );
    }
    let mark = button(
        container(text("?").size(11).font(theme::UI_SEMIBOLD))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .padding(0)
    .width(18)
    .height(18)
    .on_press(Message::Preferences(PreferencesMessage::Help))
    .style(theme::HelpMark { dark }.style());
    tooltip(
        mark,
        container(bubble)
            .padding([10, 12])
            .width(292)
            .style(theme::help_bubble(dark)),
        tooltip::Position::Bottom,
    )
    .gap(6)
    .into()
}

/// The pill of what acts at once: it does not wait for Apply.
pub fn immediate<'a>(dark: bool) -> Element<'a, Message> {
    let tag = container(text(t!("prefs.immediate").to_string()).size(11))
        .padding([2, 9])
        .style(theme::pill(dark, theme::Tone::Accent));
    let bubble = container(
        text(t!("help.immediate").to_string())
            .size(12)
            .color(theme::muted_strong(dark)),
    )
    .padding([10, 12])
    .width(260)
    .style(theme::help_bubble(dark));
    tooltip(tag, bubble, tooltip::Position::Bottom)
        .gap(6)
        .into()
}

/// The “?” of a setting, from its label.
pub fn for_label<'a>(dark: bool, label: &str) -> Option<Element<'a, Message>> {
    let spec = spec_of(label)?;
    let default = spec.fields.first().and_then(|f| default_of(f));
    Some(button_for(dark, label.to_string(), (spec.body)(), default))
}

/// A label with its “?”.
pub fn labelled<'a>(label: String) -> Element<'a, Message> {
    let dark = PENDING.with(|p| p.borrow().0);
    let help = for_label(dark, &label);
    let mut line = row![text(label).size(13)]
        .spacing(8)
        .align_y(Alignment::Center);
    if let Some(help) = help {
        line = line.push(help);
    }
    line.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The language is shared by the tests: those that set it take turns.
    static LANGUAGE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn every_help_says_something_in_each_language() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        for locale in ["en", "fr"] {
            rust_i18n::set_locale(locale);
            for spec in SPECS {
                let (label, body) = ((spec.label)(), (spec.body)());
                assert!(
                    !label.starts_with("prefs.") && !label.is_empty(),
                    "{}",
                    spec.fields.join(",")
                );
                assert!(
                    !body.starts_with("help.") && body.len() > 12,
                    "{}",
                    spec.fields.join(",")
                );
            }
        }
        rust_i18n::set_locale("en");
    }

    #[test]
    fn what_a_setting_changes_is_a_field_of_the_settings() {
        let all = serde_json::to_value(Config::default()).unwrap();
        for spec in SPECS {
            for field in spec.fields {
                assert!(all.get(*field).is_some(), "{}: {field}", (spec.label)());
            }
        }
    }

    #[test]
    fn a_default_is_said_for_a_switch_and_for_a_number() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        rust_i18n::set_locale("en");
        assert_eq!(default_of("page_guide_column").as_deref(), Some("80"));
        assert!(default_of("show_line_numbers").is_some());
        assert!(default_of("snippets").is_none());
        assert!(default_of("not_a_field").is_none());
    }

    #[test]
    fn the_label_finds_its_setting_and_a_pending_field_is_seen() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        // The tests share the language: another may change it between two
        // lines, so the label is asked again until it is the same.
        let found = (0..50).any(|_| {
            rust_i18n::set_locale("en");
            spec_of(&t!("prefs.tab_width")).is_some()
        });
        assert!(found);
        assert!(!waiting(&["tab_width"]));
        with_pending(true, vec!["tab_width".into()], 1000.0, || {
            assert!(waiting(&["tab_width"]));
            assert!(!waiting(&["font_size"]));
        });
        assert!(!waiting(&["tab_width"]));
    }

    #[test]
    fn every_block_and_page_has_its_help() {
        let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
        rust_i18n::set_locale("en");
        for group in [
            Group::Display,
            Group::Indentation,
            Group::Typing,
            Group::Completion,
            Group::ServerCompletion,
            Group::Files,
            Group::Search,
            Group::Panels,
            Group::Projects,
            Group::Scratch,
            Group::Snippets,
            Group::Trust,
            Group::History,
            Group::Language,
            Group::Appearance,
            Group::Git,
            Group::Spelling,
        ] {
            assert!(!group_body(group).starts_with("help."));
        }
        assert!(page_body(PrefsPage::Editor).is_some());
        assert!(page_body(PrefsPage::PluginSettings).is_none());
    }
}
