//! What the Preferences change is a draft of the settings: nothing reaches
//! the editor until Apply (or Close). The draft is compared with the
//! settings as they were when the window opened, field by field.

use super::PrefsPage;
use crate::config::Config;

/// What a Reset never touches, on any page: the language of the interface.
pub const LEFT_ALONE: &[&str] = &["locale"];

/// The fields of the settings a page owns: what its Reset puts back (but
/// [`LEFT_ALONE`]) and what shows it has something waiting.
pub fn fields(page: PrefsPage) -> &'static [&'static str] {
    match page {
        PrefsPage::Editor => &[
            "font_size",
            "font_family",
            "show_line_numbers",
            "highlight_current_line",
            "show_minimap",
            "show_page_guide",
            "page_guide_column",
            "show_indent_guides",
            "show_whitespace",
            "word_wrap",
            "tab_width",
            "use_spaces",
            "auto_indent",
            "detect_indent",
            "autocomplete_brackets",
            "autocomplete_quotes",
            "match_brackets",
            "highlight_word",
            "camel_double_click",
            "camel_keyboard",
            "auto_save",
            "format_on_save",
            "trim_trailing_whitespace",
            "final_newline_on_save",
            "default_encoding",
            "default_line_ending",
            "everywhere_text",
            "projects_exclude",
            "scratch_dir",
            "locale",
            "ui_scale",
            "line_height",
            "ligatures",
            "cursor_shape",
            "cursor_blink",
            "auto_save_delay_ms",
            "external_changes",
            "max_open_mb",
            "recent_files_max",
            "confirm_quit",
            "format_selection_only",
        ],
        PrefsPage::Appearance => &["dark_mode", "high_contrast"],
        PrefsPage::Snippets => &["snippets"],
        PrefsPage::Shortcuts => &["shortcuts"],
        PrefsPage::Lint => &[
            "lint_enabled",
            "lint_highlight",
            "lint_on_open",
            "lint_trigger",
            "lint_level",
            "lint_fix_level",
            "lint_fix_on_save",
            "lint_markings",
            "lint_colors",
        ],
        PrefsPage::Formatting => &[
            "formatters",
            "project_formatters",
            "prettier",
            "formatter_options",
            "format_on_save_languages",
        ],
        PrefsPage::Servers => &[
            "completion_enabled",
            "completion_auto",
            "completion_options",
        ],
        // The page of the Git plugin, the one of the spelling plugin.
        PrefsPage::PluginSettings => &[
            "everywhere_git",
            "projects_hide_ignored",
            "spell_check",
            "spell_language",
        ],
        PrefsPage::Plugins => &[],
    }
}

/// The settings the editor keeps for a plugin, shown on its page: what a
/// Reset there puts back (the plugin puts back its own).
pub fn plugin_fields(plugin: &str) -> &'static [&'static str] {
    match plugin {
        crate::plugins::migrate::GIT => &["everywhere_git", "projects_hide_ignored"],
        crate::plugins::migrate::SPELL => &["spell_check", "spell_language"],
        _ => &[],
    }
}

/// What Reset leaves alone on a page: the lists the user wrote, which have
/// no default to go back to.
pub fn resettable(page: PrefsPage) -> bool {
    !matches!(page, PrefsPage::Snippets | PrefsPage::Plugins)
}

fn value(config: &Config) -> serde_json::Value {
    serde_json::to_value(config).unwrap_or(serde_json::Value::Null)
}

/// The fields in which `draft` is not `baseline`.
pub fn changed(baseline: &Config, draft: &Config) -> Vec<String> {
    let (a, b) = (value(baseline), value(draft));
    let (Some(a), Some(b)) = (a.as_object(), b.as_object()) else {
        return Vec::new();
    };
    b.iter()
        .filter(|(key, v)| a.get(*key) != Some(*v))
        .map(|(key, _)| key.clone())
        .collect()
}

/// `config` with the fields in `keys` taken from `from`.
pub fn take(config: &mut Config, from: &Config, keys: &[&str]) {
    let (Some(mut now), Some(from)) = (
        value(config).as_object().cloned(),
        value(from).as_object().cloned(),
    ) else {
        return;
    };
    for key in keys {
        if let Some(v) = from.get(*key) {
            now.insert((*key).to_string(), v.clone());
        }
    }
    if let Ok(next) = serde_json::from_value(serde_json::Value::Object(now)) {
        *config = next;
    }
}

/// The settings of a plugin's page back to the defaults, in the draft.
pub fn reset_plugin(draft: &mut Config, plugin: &str) {
    take(draft, &Config::default(), plugin_fields(plugin));
}

/// The page back to the defaults, in the draft.
pub fn reset(draft: &mut Config, page: PrefsPage) {
    let keys: Vec<&str> = fields(page)
        .iter()
        .copied()
        .filter(|f| !LEFT_ALONE.contains(f))
        .collect();
    take(draft, &Config::default(), &keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_differs_from_itself() {
        let config = Config::default();
        assert!(changed(&config, &config.clone()).is_empty());
    }

    #[test]
    fn a_changed_field_is_named() {
        let before = Config::default();
        let mut draft = before.clone();
        draft.font_size += 2.0;
        draft.show_minimap = !draft.show_minimap;
        let mut names = changed(&before, &draft);
        names.sort();
        assert_eq!(names, ["font_size", "show_minimap"]);
    }

    #[test]
    fn taking_fields_leaves_the_others() {
        let mut config = Config {
            window_width: 999.0,
            ..Config::default()
        };
        let from = Config {
            font_size: 21.0,
            window_width: 111.0,
            ..Config::default()
        };
        take(&mut config, &from, &["font_size"]);
        assert_eq!(config.font_size, 21.0);
        assert_eq!(config.window_width, 999.0);
    }

    #[test]
    fn reset_puts_the_defaults_of_the_page_in_the_draft_only() {
        let mut draft = Config::default();
        draft.tab_width = 7;
        draft.dark_mode = !draft.dark_mode;
        reset(&mut draft, PrefsPage::Editor);
        assert_eq!(draft.tab_width, Config::default().tab_width);
        // Another page keeps what it has.
        assert_eq!(draft.dark_mode, !Config::default().dark_mode);
    }

    #[test]
    fn reset_leaves_the_language_alone() {
        let mut draft = Config {
            locale: "fr".into(),
            tab_width: 7,
            ..Config::default()
        };
        reset(&mut draft, PrefsPage::Editor);
        assert_eq!(draft.locale, "fr");
        assert_eq!(draft.tab_width, Config::default().tab_width);
    }

    #[test]
    fn every_field_named_is_a_field_of_the_settings() {
        let all = value(&Config::default());
        let all = all.as_object().unwrap();
        for page in [
            PrefsPage::Editor,
            PrefsPage::Appearance,
            PrefsPage::Snippets,
            PrefsPage::Shortcuts,
            PrefsPage::Lint,
            PrefsPage::Formatting,
            PrefsPage::Servers,
            PrefsPage::PluginSettings,
            PrefsPage::Plugins,
        ] {
            for key in fields(page) {
                assert!(all.contains_key(*key), "{key} is not a setting");
            }
        }
    }
}
