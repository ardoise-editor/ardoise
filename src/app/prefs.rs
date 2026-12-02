//! The Preferences keep a draft: what is changed there waits for Apply (or
//! Close), and Cancel gives it up.

use super::*;
use crate::plugins::host;
use crate::preferences::draft;
use ardoise_plugin::protocol::{methods, PanelParams};

/// What the fields of a page are, with side effects of their own once they
/// are applied (they are not just copied into the settings).
const SCRATCH: &str = "scratch_dir";
const SPELL: &str = "spell_language";

impl ArdoiseApp {
    /// The settings the Preferences show: the draft while the window is open.
    pub(super) fn prefs_config(&self) -> &Config {
        if self.show_preferences {
            &self.preferences.draft
        } else {
            &self.config
        }
    }

    /// A change in the Preferences goes into the draft.
    /// Out of the window (the welcome popin has a few of these settings) it
    /// is the settings themselves that change, at once.
    pub(super) fn prefs_update(
        &mut self,
        msg: crate::preferences::PreferencesMessage,
    ) -> Task<Message> {
        if !self.show_preferences {
            return self.setting_now(msg);
        }
        let mut draft = std::mem::take(&mut self.preferences.draft);
        self.preferences.update(msg, &mut draft);
        self.preferences.draft = draft;
        Task::none()
    }

    /// A setting changed from a menu or from Search everywhere: it acts at
    /// once, whether the Preferences are open or not (the draft follows).
    pub(super) fn setting_now(
        &mut self,
        msg: crate::preferences::PreferencesMessage,
    ) -> Task<Message> {
        let before = self.config.clone();
        self.preferences.update(msg, &mut self.config);
        let keys = draft::changed(&before, &self.config);
        if keys.is_empty() {
            return Task::none();
        }
        self.config_dirty = true;
        self.settings_changed(&keys)
    }

    /// What the fields set going once they have changed in the settings.
    fn settings_changed(&mut self, keys: &[String]) -> Task<Message> {
        let has = |key: &str| keys.iter().any(|k| k == key);
        let mut tasks: Vec<Task<Message>> = Vec::new();
        if has("locale") {
            rust_i18n::set_locale(&self.config.locale);
        }
        let servers = [
            "servers_off",
            "server_paths",
            "server_args",
            "server_options",
        ];
        if servers.iter().any(|k| has(k)) {
            crate::lsp::set_server_settings(crate::lsp_options::Settings::of(&self.config));
        }
        if has("completion_options") || servers.iter().any(|k| has(k)) {
            crate::lsp::set_completion_options(&self.config.completion_options);
            self.completion_servers_restarted();
            tasks.push(Task::future(crate::lsp::restart_servers()).discard());
        }
        if has("max_open_mb") {
            super::set_max_open_mb(self.config.max_open_mb);
        }
        if has("projects_exclude") {
            self.projects
                .set_exclude(self.config.projects_exclude.clone());
        }
        Task::batch(tasks)
    }

    /// The window opens with a draft that is the settings as they are.
    pub(super) fn open_preferences(&mut self) {
        if !self.show_preferences {
            self.preferences.begin(&self.config);
        }
        self.show_preferences = true;
    }

    /// Close: what waits is applied, then the window goes.
    pub(super) fn close_preferences(&mut self) -> Task<Message> {
        let applied = self.apply_preferences();
        self.show_preferences = false;
        applied
    }

    /// Cancel: the draft is what the window opened with.
    pub(super) fn cancel_preferences(&mut self) {
        self.preferences.cancel();
        self.tell_plugins_settings(methods::SETTINGS_CANCEL);
    }

    /// The plugins that keep their settings waiting hear what the user
    /// decided (apply, cancel): the ones with something waiting, whose count
    /// then goes back to nothing.
    fn tell_plugins_settings(&mut self, method: &str) {
        let waiting: Vec<(String, String)> = self
            .plugins
            .settings_pending
            .iter()
            .filter(|(_, count)| **count > 0)
            .filter_map(|(id, _)| Some((id.clone(), self.plugins.settings_panel(id)?.id.clone())))
            .collect();
        for (id, panel) in waiting {
            host::notify(&id, method, PanelParams { panel });
            self.plugins.settings_pending.insert(id, 0);
        }
    }

    /// Reset on the page of the Lint plugin or of another plugin that keeps
    /// its settings waiting: the plugin puts its defaults in what waits.
    pub(super) fn reset_plugin_settings(&mut self, page: crate::preferences::PrefsPage) {
        use crate::preferences::PrefsPage;
        let id = match page {
            PrefsPage::Lint => self.plugins.linter().map(|p| p.id().to_string()),
            PrefsPage::PluginSettings => self.preferences.plugin_page.clone(),
            _ => None,
        };
        let Some(id) = id else { return };
        if !self.plugins.keeps_settings_waiting(&id) {
            return;
        }
        if let Some(panel) = self.plugins.settings_panel(&id).map(|p| p.id.clone()) {
            host::notify(&id, methods::SETTINGS_RESET, PanelParams { panel });
        }
    }

    /// Keeps the part of the draft the user did not touch in step with the
    /// settings (a panel shown from a menu, a shortcut, a theme from the
    /// menu bar): only the fields changed in the draft are its own.
    pub(super) fn sync_preferences(&mut self) {
        if !self.show_preferences {
            return;
        }
        let pending = self.preferences.pending();
        let keys: Vec<&str> = pending.iter().map(String::as_str).collect();
        let mut draft = self.config.clone();
        draft::take(&mut draft, &self.preferences.draft, &keys);
        self.preferences.draft = draft;
        self.preferences.baseline = self.config.clone();
    }

    /// Apply: every field changed in the draft goes to the settings, with
    /// what that sets going.
    pub(super) fn apply_preferences(&mut self) -> Task<Message> {
        let pending = self.preferences.pending();
        // What waits in the settings panels of the plugins is theirs to keep.
        self.tell_plugins_settings(methods::SETTINGS_APPLY);
        if pending.is_empty() {
            return Task::none();
        }
        let draft = self.preferences.draft.clone();
        let own = |key: &str| key == SCRATCH || key == SPELL;
        let plain: Vec<&str> = pending
            .iter()
            .map(String::as_str)
            .filter(|k| !own(k))
            .collect();
        draft::take(&mut self.config, &draft, &plain);
        let has = |key: &str| pending.iter().any(|k| k == key);
        let mut tasks: Vec<Task<Message>> = vec![self.settings_changed(&pending)];
        if has(SCRATCH) {
            tasks.push(self.set_scratch_dir(draft.scratch_dir.clone()));
        }
        if has(SPELL) {
            tasks.push(self.spell_set_language(draft.spell_language.clone()));
        }
        self.config_dirty = true;
        // What was not taken (a folder refused) is what the settings say.
        let all: Vec<&str> = pending.iter().map(String::as_str).collect();
        let live = self.config.clone();
        draft::take(&mut self.preferences.draft, &live, &all);
        draft::take(&mut self.preferences.baseline, &live, &all);
        self.preferences.scratch_draft = self.config.scratch_dir.clone();
        self.preferences.exclude_draft = self.config.projects_exclude.join(", ");
        if self.preferences.page == crate::preferences::PrefsPage::Formatting {
            self.refresh_formatting();
        }
        Task::batch(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::{PreferencesMessage, PrefsPage};

    fn open() -> ArdoiseApp {
        let mut app = ArdoiseApp::blank(Config::default());
        let _ = app.update(Message::TogglePreferences);
        assert!(app.show_preferences);
        app
    }

    fn change(app: &mut ArdoiseApp, msg: PreferencesMessage) {
        let _ = app.update(Message::Preferences(msg));
    }

    #[test]
    fn a_change_waits_in_the_draft_until_apply() {
        let mut app = open();
        let before = app.config.font_size;
        change(&mut app, PreferencesMessage::FontSizeChanged(before + 3.0));
        assert_eq!(app.config.font_size, before, "the editor is not touched");
        assert_eq!(app.preferences.draft.font_size, before + 3.0);
        assert_eq!(app.preferences.pending(), ["font_size"]);
        let _ = app.update(Message::PrefsApply);
        assert_eq!(app.config.font_size, before + 3.0);
        assert!(app.preferences.pending().is_empty());
        assert!(app.show_preferences, "Apply leaves the window open");
        assert!(app.config_dirty);
    }

    #[test]
    fn cancel_gives_the_changes_up() {
        let mut app = open();
        let before = app.config.tab_width;
        change(&mut app, PreferencesMessage::TabWidthChanged(8));
        let dark = !app.config.dark_mode;
        change(&mut app, PreferencesMessage::ThemeSet(dark));
        assert_eq!(app.preferences.pending().len(), 2);
        let _ = app.update(Message::PrefsCancel);
        assert!(app.preferences.pending().is_empty());
        assert_eq!(app.preferences.draft.tab_width, before);
        assert_eq!(app.config.tab_width, before);
    }

    #[test]
    fn close_applies_what_waits_and_closes() {
        let mut app = open();
        let wrapped = !app.config.word_wrap;
        change(&mut app, PreferencesMessage::WordWrapToggled(wrapped));
        let _ = app.update(Message::TogglePreferences);
        assert!(!app.show_preferences);
        assert_eq!(app.config.word_wrap, wrapped);
    }

    #[test]
    fn the_window_opens_again_with_the_settings_as_they_are() {
        let mut app = open();
        change(&mut app, PreferencesMessage::FontSizeChanged(30.0));
        let _ = app.update(Message::PrefsCancel);
        let _ = app.update(Message::TogglePreferences);
        let _ = app.update(Message::TogglePreferences);
        assert_eq!(app.preferences.draft.font_size, app.config.font_size);
        assert!(app.preferences.pending().is_empty());
    }

    #[test]
    fn reset_is_a_change_of_the_draft_that_apply_makes_and_cancel_undoes() {
        let mut app = ArdoiseApp::blank(Config {
            tab_width: 8,
            ..Config::default()
        });
        let _ = app.update(Message::TogglePreferences);
        change(&mut app, PreferencesMessage::ResetPage(PrefsPage::Editor));
        assert_eq!(app.config.tab_width, 8);
        assert_eq!(app.preferences.draft.tab_width, Config::default().tab_width);
        assert!(app.preferences.page_pending(PrefsPage::Editor));
        let _ = app.update(Message::PrefsCancel);
        assert_eq!(app.preferences.draft.tab_width, 8);
        change(&mut app, PreferencesMessage::ResetPage(PrefsPage::Editor));
        let _ = app.update(Message::PrefsApply);
        assert_eq!(app.config.tab_width, Config::default().tab_width);
    }

    #[test]
    fn the_language_changes_when_applied_and_not_before() {
        let mut app = ArdoiseApp::blank(Config {
            locale: "en".into(),
            ..Config::default()
        });
        rust_i18n::set_locale("en");
        let _ = app.update(Message::TogglePreferences);
        change(&mut app, PreferencesMessage::LocaleChanged("fr".into()));
        assert_eq!(rust_i18n::locale().to_string(), "en");
        let _ = app.update(Message::PrefsApply);
        assert_eq!(rust_i18n::locale().to_string(), "fr");
        rust_i18n::set_locale("en");
    }

    #[test]
    fn what_the_user_wrote_in_the_exclusions_waits_too() {
        let mut app = open();
        change(
            &mut app,
            PreferencesMessage::ExcludeTyped("dist/, *.log".into()),
        );
        assert!(app.config.projects_exclude.is_empty());
        let _ = app.update(Message::PrefsApply);
        assert_eq!(app.config.projects_exclude, ["dist/", "*.log"]);
        assert_eq!(app.projects.exclude, ["dist/", "*.log"]);
    }

    #[test]
    fn a_setting_changed_elsewhere_while_the_window_is_open_is_not_lost_nor_reverted() {
        let mut app = open();
        change(&mut app, PreferencesMessage::FontSizeChanged(30.0));
        // From the menu bar, the theme changes in the settings themselves.
        let dark = !app.config.dark_mode;
        let _ = app.update(Message::ThemeChanged(dark));
        assert_eq!(app.preferences.draft.dark_mode, dark, "the draft follows");
        assert_eq!(
            app.preferences.draft.font_size, 30.0,
            "its own change stays"
        );
        assert_eq!(app.preferences.pending(), ["font_size"]);
    }

    #[test]
    fn the_window_draws_with_things_waiting() {
        let mut app = open();
        change(&mut app, PreferencesMessage::FontSizeChanged(30.0));
        for page in [
            PrefsPage::Editor,
            PrefsPage::Appearance,
            PrefsPage::Formatting,
        ] {
            change(&mut app, PreferencesMessage::PageSelected(page));
            let _ = app.view();
        }
    }

    fn with_settings_plugin(app: &mut ArdoiseApp) {
        let manifest = ardoise_plugin::manifest::Manifest::parse(
            r#"{"id": "ardoise.lint", "name": "Lint", "version": "1.0.0", "api": 1,
                "command": ["bin/none"],
                "contributes": {"linter": {"extensions": ["rs"]},
                  "panels": [{"id": "settings", "title": {"en": "Linters"}, "location": "settings"}]}}"#,
        )
        .unwrap();
        app.plugins.installed.push(crate::plugins::Installed {
            manifest,
            dir: PathBuf::from("/nowhere"),
            origin: Default::default(),
        });
    }

    fn pending_from_plugin(app: &mut ArdoiseApp, count: usize) {
        let _ = app.plugin_incoming(
            "ardoise.lint".into(),
            ardoise_plugin::protocol::Message::notification(
                methods::SETTINGS_PENDING,
                serde_json::json!({"panel": "settings", "count": count}),
            ),
        );
    }

    #[test]
    fn what_waits_in_a_plugin_counts_with_the_rest_and_goes_with_apply_and_cancel() {
        let mut app = open();
        with_settings_plugin(&mut app);
        assert!(!app.plugins.keeps_settings_waiting("ardoise.lint"));
        pending_from_plugin(&mut app, 2);
        assert!(app.plugins.keeps_settings_waiting("ardoise.lint"));
        assert_eq!(app.plugins.pending_settings(), 2);
        let _ = app.update(Message::PrefsCancel);
        assert_eq!(app.plugins.pending_settings(), 0, "the plugin is told");
        pending_from_plugin(&mut app, 1);
        let _ = app.update(Message::PrefsApply);
        assert_eq!(app.plugins.pending_settings(), 0);
        // A plugin that says it for a panel it does not have is not heard.
        let _ = app.plugin_incoming(
            "ardoise.lint".into(),
            ardoise_plugin::protocol::Message::notification(
                methods::SETTINGS_PENDING,
                serde_json::json!({"panel": "other", "count": 5}),
            ),
        );
        assert_eq!(app.plugins.pending_settings(), 0);
        // Its page is drawn with something waiting.
        pending_from_plugin(&mut app, 3);
        change(&mut app, PreferencesMessage::PageSelected(PrefsPage::Lint));
        let _ = app.view();
    }

    #[test]
    fn quitting_asks_first_when_the_setting_says_so() {
        let mut app = ArdoiseApp::blank(Config {
            confirm_quit: true,
            ..Config::default()
        });
        let _ = app.update(Message::Quit);
        assert!(matches!(app.overlay, ActiveOverlay::ConfirmQuit(_)));
    }

    #[test]
    fn saving_formats_where_the_language_says_so() {
        let mut app = ArdoiseApp::blank(Config::default());
        app.editor.language = Some("rs".into());
        assert!(!app.format_on_save_here());
        app.config
            .format_on_save_languages
            .insert("rust".into(), true);
        assert!(app.format_on_save_here());
        // Another language follows the general setting.
        app.editor.language = Some("py".into());
        assert!(!app.format_on_save_here());
        app.config.format_on_save = true;
        app.config
            .format_on_save_languages
            .insert("python".into(), false);
        assert!(!app.format_on_save_here());
    }

    #[test]
    fn a_setting_of_the_table_waits_in_the_draft_and_acts_when_applied() {
        let mut app = open();
        change(
            &mut app,
            PreferencesMessage::Set("max_open_mb", "16 MB".into()),
        );
        change(&mut app, PreferencesMessage::Set("ui_scale", "125%".into()));
        assert_eq!(app.config.max_open_mb, 64);
        assert_eq!(app.preferences.draft.ui_scale, 1.25);
        let _ = app.update(Message::PrefsApply);
        assert_eq!((app.config.max_open_mb, app.config.ui_scale), (16, 1.25));
        assert_eq!(max_open_bytes(), 16 * 1024 * 1024);
        assert_eq!(app.scale(), 1.25);
        // Back to the default (the limit is shared by the tests).
        set_max_open_mb(8);
        assert_eq!(max_open_bytes(), 8 * 1024 * 1024);
        set_max_open_mb(Config::default().max_open_mb);
        assert_eq!(max_open_bytes(), 64 * 1024 * 1024);
    }

    #[test]
    fn what_is_set_for_a_server_waits_then_reaches_the_servers() {
        let mut app = open();
        change(
            &mut app,
            PreferencesMessage::ServerEnabled("gopls".into(), false),
        );
        change(
            &mut app,
            PreferencesMessage::ServerOption("gopls".into(), "staticcheck".into(), "true".into()),
        );
        change(
            &mut app,
            PreferencesMessage::ServerArgs("clangd".into(), "--log=error".into()),
        );
        assert!(app.config.servers_off.is_empty());
        assert_eq!(app.preferences.pending().len(), 3);
        let _ = app.update(Message::PrefsApply);
        assert!(app.config.servers_off.contains("gopls"));
        assert_eq!(app.config.server_options["gopls"]["staticcheck"], "true");
        // The default is not kept; empty arguments are not either.
        change(
            &mut app,
            PreferencesMessage::ServerOption("gopls".into(), "staticcheck".into(), "false".into()),
        );
        change(
            &mut app,
            PreferencesMessage::ServerArgs("clangd".into(), "  ".into()),
        );
        assert!(!app.preferences.draft.server_options.contains_key("gopls"));
        assert!(app.preferences.draft.server_args.is_empty());
        // Put back as it was.
        crate::lsp::set_server_settings(Default::default());
    }

    #[test]
    fn what_the_editor_says_while_the_window_is_open_shows_in_its_footer() {
        let mut app = open();
        app.set_status("Installed", false);
        let (words, error) = app.preferences.notice.clone().expect("a notice");
        assert_eq!((words.as_str(), error), ("Installed", false));
        app.set_status("It failed", true);
        assert!(app.preferences.notice.as_ref().is_some_and(|n| n.1));
        // Opened again, the window starts without it.
        let _ = app.update(Message::TogglePreferences);
        app.set_status("Outside", false);
        assert!(app
            .preferences
            .notice
            .as_ref()
            .is_none_or(|n| n.0 != "Outside"));
        app.open_preferences();
        assert!(app.preferences.notice.is_none());
    }
}
