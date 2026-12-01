//! The Formatting page: the formatter of each language among all those the
//! editor knows, installed or not, the one the file in front takes and why,
//! and how Prettier lays out the projects without settings of their own.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use iced::widget::{button, column, pick_list, row, text};
use iced::{Alignment, Element};

use super::{card_of_rows, setting_row, switch, PreferencesMessage};
use crate::app::formatting::{choice_label, reason};
use crate::app::Message;
use crate::config::{Config, TrailingCommas};
use crate::formatter::catalog::{self, Language};
use crate::formatter::choose::Choice;
use crate::formatter::install::Place;
use crate::lsp_install::Installer;
use crate::theme;

/// The file in front, for its project's choice.
#[derive(Debug, Clone)]
pub struct CurrentFile {
    pub language: &'static str,
    pub project: PathBuf,
    pub choice: Choice,
    pub project_choice: Option<String>,
}

/// What was found of the formatters.
#[derive(Debug, Clone, Default)]
pub struct FormattingStatus {
    /// Where each program that is there was found.
    pub found: HashMap<&'static str, Place>,
    /// Those the editor installed.
    pub removable: HashSet<&'static str>,
    /// The languages whose language server is there.
    pub servers: HashSet<&'static str>,
    pub installing: HashSet<&'static str>,
    pub current: Option<CurrentFile>,
}

/// An entry of a list of choices.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    id: String,
    label: String,
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

/// The widths offered for Prettier's lines.
const WIDTHS: [u16; 6] = [80, 90, 100, 120, 140, 160];

/// A choice with whether it is there, as the lists show it.
fn entry(language: &Language, id: &str, status: &FormattingStatus) -> Entry {
    let there = match id {
        catalog::NONE => None,
        catalog::SERVER => Some(status.servers.contains(language.id)),
        _ => Some(status.found.contains_key(id)),
    };
    let mut label = choice_label(id);
    if id == "dprint" {
        label = format!("{label} ({})", t!("formatting.needs_dprint_json"));
    }
    match there {
        Some(true) => label = format!("{label}  ✓ {}", t!("formatting.installed")),
        Some(false) => label = format!("{label}  · {}", t!("formatting.not_installed")),
        None => {}
    }
    Entry {
        id: id.to_string(),
        label,
    }
}

fn entries(language: &Language, status: &FormattingStatus) -> Vec<Entry> {
    language
        .tools
        .iter()
        .copied()
        .chain([catalog::NONE])
        .map(|id| entry(language, id, status))
        .collect()
}

fn list<'a>(
    dark: bool,
    options: Vec<Entry>,
    selected: &str,
    chosen: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let selected = options.iter().find(|e| e.id == selected).cloned();
    pick_list(options, selected, move |e: Entry| chosen(e.id))
        .padding([5, 10])
        .width(300)
        .text_size(12.5)
        .style(theme::Select { dark }.style())
        .menu_style(theme::Select { dark }.menu_style())
        .into()
}

/// What can be done about the chosen tool: install it, remove it, or how to
/// get it.
fn action<'a>(dark: bool, tool: &str, status: &FormattingStatus) -> Option<Element<'a, Message>> {
    let info = catalog::tool(tool)?;
    let p = theme::palette(dark);
    let note =
        |label: String| -> Element<'a, Message> { text(label).size(12).color(p.muted).into() };
    let outline = |label: String, send: Message| -> Element<'a, Message> {
        button(text(label).size(12))
            .padding([6, 12])
            .on_press(send)
            .style((theme::Outline { dark }).style())
            .into()
    };
    if status.installing.contains(info.id) {
        return Some(note(t!("prefs.server_installing").to_string()));
    }
    match status.found.get(info.id) {
        Some(_) if status.removable.contains(info.id) => Some(outline(
            t!("prefs.server_uninstall").to_string(),
            Message::UninstallFormatter(info.id),
        )),
        Some(Place::Project) => Some(note(t!("formatting.from_project").to_string())),
        Some(_) => None,
        None => Some(match info.installer {
            Installer::Manual(hint) => note(hint.to_string()),
            _ => outline(
                t!("formatting.install_named", tool = info.label).to_string(),
                Message::InstallFormatter(info.id),
            ),
        }),
    }
}

/// The formatter the file in front takes, why, and the choice for its
/// project.
fn current_card<'a>(dark: bool, status: &FormattingStatus) -> Option<Element<'a, Message>> {
    let current = status.current.as_ref()?;
    let language = catalog::language(current.language)?;
    let p = theme::palette(dark);
    let (line, tool) = match &current.choice {
        Choice::Use { tool, why } => (
            t!(
                "formatting.used_here",
                tool = choice_label(tool).as_str(),
                reason = reason(why).as_str()
            )
            .to_string(),
            Some(*tool),
        ),
        Choice::Several(tools) => {
            let names: Vec<String> = tools.iter().map(|t| choice_label(t)).collect();
            (
                t!("formatting.several", tools = names.join(", ").as_str()).to_string(),
                None,
            )
        }
    };
    let automatic = Entry {
        id: String::new(),
        label: t!("formatting.automatic").to_string(),
    };
    let mut options = vec![automatic];
    options.extend(entries(language, status));
    let root = current.project.to_string_lossy().into_owned();
    let name = current
        .project
        .file_name()
        .map_or_else(|| root.clone(), |n| n.to_string_lossy().into_owned());
    let id = language.id;
    let choose = list(
        dark,
        options,
        current.project_choice.as_deref().unwrap_or(""),
        move |tool| {
            Message::Preferences(PreferencesMessage::ProjectFormatterChosen(
                root.clone(),
                id,
                (!tool.is_empty()).then_some(tool),
            ))
        },
    );
    let mut control = row![choose].spacing(10).align_y(Alignment::Center);
    if let Some(action) = tool.and_then(|tool| action(dark, tool, status)) {
        control = control.push(action);
    }
    Some(
        column![
            text(t!("formatting.open_file", language = language.label).to_string())
                .size(14)
                .font(theme::UI_SEMIBOLD),
            text(line).size(12.5).color(p.muted),
            card_of_rows(
                dark,
                vec![setting_row(
                    t!("formatting.for_project", project = name.as_str()).to_string(),
                    control.into()
                )]
            ),
        ]
        .spacing(8)
        .into(),
    )
}

fn languages_card<'a>(
    config: &Config,
    dark: bool,
    status: &FormattingStatus,
) -> Element<'a, Message> {
    let rows = catalog::LANGUAGES
        .iter()
        .map(|language| {
            let chosen = config
                .formatters
                .get(language.id)
                .map_or(language.tools[0], String::as_str);
            let id = language.id;
            let choose = list(dark, entries(language, status), chosen, move |tool| {
                Message::Preferences(PreferencesMessage::FormatterChosen(id, tool))
            });
            let mut control = row![choose].spacing(10).align_y(Alignment::Center);
            if let Some(action) = action(dark, chosen, status) {
                control = control.push(action);
            }
            setting_row(language.label.to_string(), control.into())
        })
        .collect();
    column![
        text(t!("formatting.by_language").to_string())
            .size(14)
            .font(theme::UI_SEMIBOLD),
        card_of_rows(dark, rows),
    ]
    .spacing(8)
    .into()
}

fn prettier_card<'a>(config: &Config, dark: bool) -> Element<'a, Message> {
    let p = theme::palette(dark);
    let style = config.prettier;
    let commas: Vec<Entry> = TrailingCommas::ALL
        .into_iter()
        .map(|c| Entry {
            id: c.flag().to_string(),
            label: match c {
                TrailingCommas::All => t!("formatting.commas_all"),
                TrailingCommas::Es5 => t!("formatting.commas_es5"),
                TrailingCommas::None => t!("formatting.commas_none"),
            }
            .to_string(),
        })
        .collect();
    let mut widths: Vec<u16> = WIDTHS.to_vec();
    if !widths.contains(&style.print_width) {
        widths.push(style.print_width);
        widths.sort_unstable();
    }
    let rows = vec![
        setting_row(
            t!("formatting.single_quote").to_string(),
            switch(
                dark,
                style.single_quote,
                Message::Preferences(PreferencesMessage::PrettierSingleQuote(!style.single_quote)),
            ),
        ),
        setting_row(
            t!("formatting.semicolons").to_string(),
            switch(
                dark,
                style.semicolons,
                Message::Preferences(PreferencesMessage::PrettierSemicolons(!style.semicolons)),
            ),
        ),
        setting_row(
            t!("formatting.trailing_commas").to_string(),
            list(dark, commas, style.trailing_commas.flag(), |flag| {
                let value = TrailingCommas::ALL
                    .into_iter()
                    .find(|c| c.flag() == flag)
                    .unwrap_or_default();
                Message::Preferences(PreferencesMessage::PrettierTrailingCommas(value))
            }),
        ),
        setting_row(
            t!("formatting.print_width").to_string(),
            pick_list(widths, Some(style.print_width), |w| {
                Message::Preferences(PreferencesMessage::PrettierPrintWidth(w))
            })
            .padding([5, 10])
            .width(100)
            .text_size(12.5)
            .style(theme::Select { dark }.style())
            .menu_style(theme::Select { dark }.menu_style())
            .into(),
        ),
    ];
    column![
        text(t!("formatting.prettier_title").to_string())
            .size(14)
            .font(theme::UI_SEMIBOLD),
        text(t!("formatting.prettier_note").to_string())
            .size(12)
            .color(p.muted),
        card_of_rows(dark, rows),
    ]
    .spacing(8)
    .into()
}

pub(super) fn page<'a>(
    config: &Config,
    dark: bool,
    status: &FormattingStatus,
) -> Element<'a, Message> {
    let p = theme::palette(dark);
    let mut page = column![text(t!("formatting.intro").to_string())
        .size(12)
        .color(p.muted)]
    .spacing(22);
    if let Some(card) = current_card(dark, status) {
        page = page.push(card);
    }
    page.push(languages_card(config, dark, status))
        .push(prettier_card(config, dark))
        .into()
}
