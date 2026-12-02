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
            "servers_off",
            "server_paths",
            "server_args",
            "server_options",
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

/// The fields that are preferences (what a person would carry to another
/// machine): those of every page, but the language.
fn portable() -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = PrefsPage::ALL
        .iter()
        .chain([&PrefsPage::PluginSettings])
        .flat_map(|page| fields(*page).iter().copied())
        .filter(|f| !LEFT_ALONE.contains(f))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

/// What a file of preferences says it is.
const KIND: &str = "ardoise-preferences";

/// The preferences as a file: only the settings of the pages (not the
/// windows, the recent files or the language).
pub fn export(config: &Config) -> String {
    let all = value(config);
    let mut out = serde_json::Map::new();
    out.insert("kind".into(), serde_json::json!(KIND));
    out.insert(
        "version".into(),
        serde_json::json!(env!("CARGO_PKG_VERSION")),
    );
    if let Some(all) = all.as_object() {
        for key in portable() {
            if let Some(v) = all.get(key) {
                out.insert(key.to_string(), v.clone());
            }
        }
    }
    serde_json::to_string_pretty(&serde_json::Value::Object(out)).unwrap_or_default()
}

/// Puts the preferences of a file in the draft; says how many fields it
/// changes. Anything else in the file is ignored; a file that is not one of
/// preferences is refused.
pub fn import(draft: &mut Config, text: &str) -> Result<usize, String> {
    let read: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let object = read
        .as_object()
        .filter(|o| o.get("kind").and_then(|k| k.as_str()) == Some(KIND))
        .ok_or_else(|| "not a file of preferences".to_string())?;
    let before = draft.clone();
    let mut merged = value(draft)
        .as_object()
        .cloned()
        .ok_or_else(|| "settings".to_string())?;
    let known = portable();
    for (key, v) in object {
        if known.contains(&key.as_str()) {
            merged.insert(key.clone(), v.clone());
        }
    }
    let next: Config =
        serde_json::from_value(serde_json::Value::Object(merged)).map_err(|e| e.to_string())?;
    *draft = next;
    draft.sanitize();
    Ok(changed(&before, draft).len())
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

    #[test]
    fn preferences_go_to_a_file_and_come_back_without_the_language_or_the_rest() {
        let mut from = Config {
            tab_width: 7,
            font_size: 19.0,
            locale: "fr".into(),
            window_width: 1234.0,
            ..Config::default()
        };
        from.servers_off.insert("gopls".into());
        let file = export(&from);
        assert!(file.contains("\"tab_width\": 7"));
        assert!(!file.contains("locale") && !file.contains("window_width"));
        let mut there = Config {
            locale: "en".into(),
            window_width: 800.0,
            ..Config::default()
        };
        let n = import(&mut there, &file).unwrap();
        assert_eq!(n, 3);
        assert_eq!((there.tab_width, there.font_size), (7, 19.0));
        assert!(there.servers_off.contains("gopls"));
        assert_eq!(there.locale, "en");
        assert_eq!(there.window_width, 800.0);
    }

    #[test]
    fn a_file_that_is_not_preferences_is_refused_and_changes_nothing() {
        let mut draft = Config::default();
        assert!(import(&mut draft, "{\"tab_width\": 9}").is_err());
        assert!(import(&mut draft, "nonsense").is_err());
        assert!(import(
            &mut draft,
            "{\"kind\":\"ardoise-preferences\",\"tab_width\":\"x\"}"
        )
        .is_err());
        assert!(changed(&Config::default(), &draft).is_empty());
    }

    #[test]
    fn the_page_of_the_servers_resets_what_it_owns() {
        let mut draft = Config::default();
        draft.servers_off.insert("gopls".into());
        draft.server_args.insert("clangd".into(), "-j=2".into());
        reset(&mut draft, PrefsPage::Servers);
        assert!(draft.servers_off.is_empty() && draft.server_args.is_empty());
    }
}
