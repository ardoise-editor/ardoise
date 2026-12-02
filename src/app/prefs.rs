//! The Preferences keep a draft: what is changed there waits for Apply (or
//! Close), and Cancel gives it up.

use super::*;
use crate::preferences::draft;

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
            let before = self.config.clone();
            self.preferences.update(msg, &mut self.config);
            let keys = draft::changed(&before, &self.config);
            if keys.is_empty() {
                return Task::none();
            }
            self.config_dirty = true;
            return self.settings_changed(&keys);
        }
        let mut draft = std::mem::take(&mut self.preferences.draft);
        self.preferences.update(msg, &mut draft);
        self.preferences.draft = draft;
        Task::none()
    }

    /// What the fields set going once they have changed in the settings.
    fn settings_changed(&mut self, keys: &[String]) -> Task<Message> {
        let has = |key: &str| keys.iter().any(|k| k == key);
        let mut tasks: Vec<Task<Message>> = Vec::new();
        if has("locale") {
            rust_i18n::set_locale(&self.config.locale);
        }
        if has("completion_options") {
            crate::lsp::set_completion_options(&self.config.completion_options);
            self.completion_servers_restarted();
            tasks.push(Task::future(crate::lsp::restart_servers()).discard());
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
}
