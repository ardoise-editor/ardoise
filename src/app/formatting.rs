//! The Format commands: the formatter a file takes, what to offer when it
//! can't run, installing one, and what the Formatting page shows.

use std::path::{Path, PathBuf};

use iced::Task;

use super::{fingerprint, ActiveOverlay, ArdoiseApp, FormatJob, Message};
use crate::formatter::{self, catalog, choose, install, Plan, Style};
use crate::preferences::formatting::{CurrentFile, FormattingStatus};

/// What the banner offers after a formatting that could not be done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatOffer {
    /// The formatter that is missing, when one can say.
    pub missing: Option<&'static str>,
}

/// Why a formatter is the one used, for a person.
pub(crate) fn reason(why: &choose::Why) -> String {
    match why {
        choose::Why::ProjectChoice => t!("formatting.why_project_choice").to_string(),
        choose::Why::ProjectFile(file) => {
            t!("formatting.why_project_file", file = file.as_str()).to_string()
        }
        choose::Why::Preference => t!("formatting.why_preference").to_string(),
        choose::Why::Usual => t!("formatting.why_usual").to_string(),
    }
}

/// The name of a choice: a tool, the language server, or none.
pub(crate) fn choice_label(id: &str) -> String {
    match id {
        catalog::SERVER => t!("formatting.server").to_string(),
        catalog::NONE => t!("formatting.none").to_string(),
        _ => catalog::tool(id).map_or_else(|| id.to_string(), |t| t.label.to_string()),
    }
}

impl ArdoiseApp {
    /// Whether saving formats the file in front: the setting of its language
    /// when it has one, else the general one.
    pub(super) fn format_on_save_here(&self) -> bool {
        let language = self
            .editor
            .language
            .as_deref()
            .and_then(catalog::language_of)
            .map(|l| l.id);
        language
            .and_then(|id| self.config.format_on_save_languages.get(id).copied())
            .unwrap_or(self.config.format_on_save)
    }

    fn format_style(&self) -> Style {
        let (spaces, width) = self.indent();
        Style {
            prettier: self.config.prettier,
            spaces,
            width,
            options: self.config.formatter_options.clone(),
        }
    }

    /// How the file in front gets formatted.
    fn format_plan(&self, extension: &str) -> Plan {
        formatter::plan(extension, self.format_target().as_deref(), &self.config)
    }

    pub(super) fn format_file(&mut self) -> Task<Message> {
        if self.is_formatting {
            return Task::none();
        }
        let Some(ext) = self.editor.language.clone() else {
            self.set_status(t!("status.no_language"), false);
            return Task::none();
        };
        let plan = self.format_plan(&ext);
        if !matches!(plan, Plan::Run { .. } | Plan::Server) {
            return self.format_blocked(plan);
        }
        let content = crate::editor::buffer_text(&self.editor.content);
        let job = FormatJob {
            path: self.current_file.clone(),
            source: fingerprint(&content),
        };
        let target = self.format_target();
        let style = self.format_style();
        self.is_formatting = true;
        self.set_status(t!("status.formatting"), false);
        Task::perform(
            async move {
                match plan {
                    Plan::Run { tool, program } => {
                        formatter::run(content, tool, program, ext, target, style).await
                    }
                    _ => match target {
                        Some(path) => {
                            crate::lsp::format(&ext, &path, &content, style.spaces, style.width)
                                .await
                        }
                        None => Err(t!("status.err_no_formatter").to_string()),
                    },
                }
            },
            move |result| Message::FileFormatted(job.clone(), result),
        )
    }

    pub(super) fn format_selection(&mut self) -> Task<Message> {
        if self.is_formatting {
            return Task::none();
        }
        let (Some(ext), Some(selected)) = (
            self.editor.language.clone(),
            self.editor.content.selection(),
        ) else {
            return Task::none();
        };
        let plan = self.format_plan(&ext);
        if !matches!(plan, Plan::Run { .. } | Plan::Server) {
            return self.format_blocked(plan);
        }
        let job = FormatJob {
            path: self.current_file.clone(),
            source: fingerprint(&selected),
        };
        let target = self.format_target();
        // Formatters end their output with a newline; a fragment that didn't
        // end with one shouldn't gain one.
        let had_newline = selected.ends_with('\n');
        // A language server formats the range, in the file.
        let range = target.clone().zip(self.editor.content.selection_range());
        let content = crate::editor::buffer_text(&self.editor.content);
        let style = self.format_style();
        self.is_formatting = true;
        self.set_status(t!("status.formatting"), false);
        Task::perform(
            async move {
                let Plan::Run { tool, program } = plan else {
                    let Some((path, (start, end))) = range else {
                        return Err(t!("status.err_no_formatter").to_string());
                    };
                    return crate::lsp::format_range(
                        &ext,
                        &path,
                        &content,
                        start,
                        end,
                        style.spaces,
                        style.width,
                    )
                    .await;
                };
                formatter::run(selected, tool, program, ext, target, style)
                    .await
                    .map(|f| {
                        if had_newline {
                            f
                        } else {
                            f.trim_end_matches('\n').to_string()
                        }
                    })
            },
            move |result| Message::SelectionFormatted(job.clone(), result),
        )
    }

    /// Nothing formats the file: says why, and what can be done. A save that
    /// waited for it goes ahead.
    fn format_blocked(&mut self, plan: Plan) -> Task<Message> {
        let save = if std::mem::take(&mut self.format_on_save_pending) {
            self.skip_format_once = true;
            self.handle(Message::SaveFile)
        } else {
            Task::none()
        };
        match plan {
            Plan::Off(language) => {
                self.set_status(t!("formatting.off", language = language), false);
            }
            Plan::Several(tools) => {
                let names: Vec<String> = tools.iter().map(|t| choice_label(t)).collect();
                self.set_status(
                    t!("formatting.several", tools = names.join(", ").as_str()),
                    true,
                );
                self.format_offer = Some(FormatOffer { missing: None });
            }
            Plan::Missing { tool, why } => {
                let name = choice_label(tool);
                let mut message = t!(
                    "formatting.missing",
                    tool = name.as_str(),
                    reason = reason(&why).as_str()
                )
                .to_string();
                if let Some(info) = catalog::tool(tool) {
                    if let crate::lsp_install::Installer::Manual(hint) = info.installer {
                        message = format!("{message} {hint}");
                    }
                }
                self.set_status(message, true);
                self.format_offer = Some(FormatOffer {
                    missing: Some(tool),
                });
            }
            Plan::Untrusted(root) => {
                let folder = root.display().to_string();
                self.set_status(t!("formatting.untrusted", folder = folder.as_str()), true);
                if self.overlay == ActiveOverlay::None {
                    self.overlay = ActiveOverlay::ConfirmTrust(root);
                }
            }
            Plan::Unsupported | Plan::Run { .. } | Plan::Server => {
                self.set_status(t!("status.err_no_formatter"), true);
            }
        }
        save
    }

    /// The buttons of the banner after a formatting that could not be done:
    /// (label, what it sends).
    pub(super) fn format_offers(&self) -> Vec<(String, Message)> {
        let Some(offer) = self.format_offer else {
            return Vec::new();
        };
        let installable = offer
            .missing
            .and_then(catalog::tool)
            .filter(|info| !matches!(info.installer, crate::lsp_install::Installer::Manual(_)));
        installable
            .map(|info| {
                (
                    t!("formatting.install_named", tool = info.label).to_string(),
                    Message::InstallFormatter(info.id),
                )
            })
            .into_iter()
            .chain([(
                t!("formatting.choose_other").to_string(),
                Message::OpenFormatting,
            )])
            .collect()
    }

    pub(super) fn install_formatter(&mut self, tool: &'static str) -> Task<Message> {
        if !self.servers.formatting.installing.insert(tool) {
            return Task::none();
        }
        let name = choice_label(tool);
        self.set_status(t!("status.server_installing", name = name.as_str()), false);
        Task::perform(install::install(tool), move |result| {
            Message::FormatterInstalled(tool, result)
        })
    }

    pub(super) fn uninstall_formatter(&mut self, tool: &'static str) -> Task<Message> {
        if !self.servers.formatting.installing.insert(tool) {
            return Task::none();
        }
        Task::perform(install::uninstall(tool), move |result| {
            Message::FormatterInstalled(tool, result)
        })
    }

    /// An install or a removal ended.
    pub(super) fn formatter_installed(&mut self, tool: &str, result: Result<(), String>) {
        self.servers
            .formatting
            .installing
            .retain(|busy| *busy != tool);
        let name = choice_label(tool);
        match result {
            Ok(()) => self.set_status(t!("formatting.done", tool = name.as_str()), false),
            Err(error) => self.set_status(
                t!(
                    "status.server_install_failed",
                    name = name.as_str(),
                    error = error
                ),
                true,
            ),
        }
        self.refresh_formatting();
    }

    /// The folder a choice made for "this project" is kept under: the
    /// project of the sidebar the file is in, else the one it belongs to.
    fn project_of(&self, file: &Path) -> Option<PathBuf> {
        self.projects
            .roots
            .iter()
            .filter(|root| file.starts_with(root))
            .max_by_key(|root| root.as_os_str().len())
            .cloned()
            .or_else(|| crate::definition::project_root(file))
    }

    /// Looks again at what the Formatting page shows.
    pub(super) fn refresh_formatting(&mut self) {
        let file = self.format_target();
        let dir = file.as_deref().and_then(Path::parent);
        let found = catalog::TOOLS
            .iter()
            .filter_map(|tool| Some((tool.id, install::find(tool.program, dir)?.1)))
            .collect();
        let removable = catalog::TOOLS
            .iter()
            .filter(|tool| install::installed_here(tool.id))
            .map(|tool| tool.id)
            .collect();
        let servers = catalog::LANGUAGES
            .iter()
            .filter(|language| language.tools.contains(&catalog::SERVER))
            .filter(|language| crate::lsp::installed(language.extensions[0]))
            .map(|language| language.id)
            .collect();
        let current = file.as_deref().and_then(|file| {
            let language = catalog::language_of(self.editor.language.as_deref()?)?;
            let project = self.project_of(file)?;
            Some(CurrentFile {
                language: language.id,
                choice: choose::choose(
                    language,
                    Some(file),
                    &self.prefs_config().formatters,
                    &self.prefs_config().project_formatters,
                ),
                project_choice: project
                    .to_str()
                    .and_then(|p| self.prefs_config().project_formatters.get(p))
                    .and_then(|chosen| chosen.get(language.id))
                    .cloned(),
                project,
            })
        });
        let installing = std::mem::take(&mut self.servers.formatting.installing);
        self.servers.formatting = FormattingStatus {
            found,
            removable,
            servers,
            current,
            installing,
        };
    }

    /// The Formatting page of the preferences, from the banner.
    pub(super) fn open_formatting(&mut self) -> Task<Message> {
        self.open_preferences();
        self.format_offer = None;
        self.handle(Message::Preferences(
            crate::preferences::PreferencesMessage::PageSelected(
                crate::preferences::PrefsPage::Formatting,
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    /// An app with a Kotlin file of a folder of its own in front (ktlint is
    /// seldom installed, and never by these tests).
    fn app_with(dir: &Path) -> ArdoiseApp {
        let mut app = ArdoiseApp::blank(Config::default());
        let file = dir.join("a.kt");
        std::fs::write(&file, "fun main() {}\n").unwrap();
        app.current_file = Some(file);
        app.editor.language = Some("kt".into());
        app
    }

    #[test]
    fn a_missing_formatter_is_offered_and_another_can_be_chosen() {
        if install::find("ktlint", None).is_some() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let mut app = app_with(dir.path());
        let _ = app.update(Message::FormatFile);
        assert!(!app.is_formatting && app.status_is_error);
        assert!(
            app.status_message.contains("ktlint"),
            "{}",
            app.status_message
        );
        // No install of its own: how to get it is said, and another offered.
        assert!(app.status_message.contains("github.com/pinterest"));
        let offers = app.format_offers();
        assert_eq!(offers.len(), 1);
        assert!(matches!(offers[0].1, Message::OpenFormatting));
        let _ = app.update(offers[0].1.clone());
        assert!(app.show_preferences);
        assert_eq!(
            app.preferences.page,
            crate::preferences::PrefsPage::Formatting
        );
        let current = app.servers.formatting.current.clone().expect("the file");
        assert_eq!(current.language, "kotlin");
        // Anything else said clears the offer.
        app.set_status("x", false);
        assert!(app.format_offers().is_empty());
    }

    #[test]
    fn a_choice_for_the_project_is_kept_and_can_be_taken_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = app_with(dir.path());
        let root = dir.path().to_str().unwrap().to_string();
        let choose = |app: &mut ArdoiseApp, tool: Option<&str>| {
            let _ = app.update(Message::Preferences(
                crate::preferences::PreferencesMessage::ProjectFormatterChosen(
                    root.clone(),
                    "kotlin",
                    tool.map(str::to_string),
                ),
            ));
        };
        choose(&mut app, Some(catalog::NONE));
        let _ = app.update(Message::FormatFile);
        assert!(!app.status_is_error, "{}", app.status_message);
        assert!(app.status_message.contains("Kotlin"));
        choose(&mut app, None);
        assert!(app.config.project_formatters.is_empty());
    }

    #[test]
    fn a_save_goes_ahead_when_nothing_can_format() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = app_with(dir.path());
        app.config
            .formatters
            .insert("kotlin".into(), catalog::NONE.into());
        app.format_on_save_pending = true;
        let _ = app.update(Message::FormatFile);
        assert!(!app.format_on_save_pending && !app.is_formatting);
    }
}
