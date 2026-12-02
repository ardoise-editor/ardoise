//! The Formatting page: the formatter of each language among all those the
//! editor knows, installed or not, the one the file in front takes and why,
//! and how Prettier lays out the projects without settings of their own.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use iced::widget::{button, column, container, pick_list, row, text, tooltip};
use iced::{Alignment, Element, Length};

use super::{card_of_rows, setting_row, switch, FormatTab, PreferencesMessage};
use crate::app::formatting::{choice_label, reason};
use crate::app::Message;
use crate::config::{Config, TrailingCommas};
use crate::formatter::catalog::{self, Language};
use crate::formatter::choose::Choice;
use crate::formatter::install::Place;
use crate::formatter::options;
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

/// A choice, as the lists show it: its name (the state is in the pill).
fn entry(_language: &Language, id: &str, _status: &FormattingStatus) -> Entry {
    let label = choice_label(id);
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
    width: f32,
    chosen: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let selected = options.iter().find(|e| e.id == selected).cloned();
    pick_list(options, selected, move |e: Entry| chosen(e.id))
        .padding([5, 10])
        .width(width)
        .text_size(12.5)
        .style(theme::Select { dark }.style())
        .menu_style(theme::Select { dark }.menu_style())
        .into()
}

/// A label with a Lucide picto before it.
pub(super) fn with_picto<'a>(icon: &str, label: String) -> Element<'a, Message> {
    let mut line = row![].spacing(6).align_y(Alignment::Center);
    if let Some(glyph) = crate::popin::glyph(icon, 13.0) {
        line = line.push(glyph);
    }
    line.push(text(label).size(12)).into()
}

/// How a button of the table is drawn.
type ButtonStyle = theme::ButtonLook;

/// The state of a choice, as a pill.
fn state<'a>(
    dark: bool,
    language: &Language,
    tool: &str,
    status: &FormattingStatus,
) -> Element<'a, Message> {
    let (tone, label) = match tool {
        catalog::NONE => (theme::Tone::Quiet, t!("formatting.state_off").to_string()),
        catalog::SERVER if status.servers.contains(language.id) => {
            (theme::Tone::Good, t!("formatting.installed").to_string())
        }
        catalog::SERVER => (
            theme::Tone::Warn,
            t!("formatting.not_installed").to_string(),
        ),
        tool if status.installing.contains(tool) => (
            theme::Tone::Quiet,
            t!("prefs.server_installing").to_string(),
        ),
        tool => match (status.found.get(tool), catalog::tool(tool)) {
            (Some(Place::Project), _) => (
                theme::Tone::Good,
                t!("formatting.state_project").to_string(),
            ),
            (Some(_), _) => (theme::Tone::Good, t!("formatting.installed").to_string()),
            (None, Some(info)) if matches!(info.installer, Installer::Manual(_)) => (
                theme::Tone::Accent,
                t!("formatting.state_manual").to_string(),
            ),
            (None, _) => (
                theme::Tone::Warn,
                t!("formatting.not_installed").to_string(),
            ),
        },
    };
    container(text(label).size(11.5))
        .padding([3, 10])
        .style(theme::pill(dark, tone))
        .into()
}

/// What to do to get a tool by hand: a title, what Ardoise can't do, the
/// command to type, and where to look.
pub(super) fn by_hand_bubble<'a>(dark: bool, tool: &str, hint: &str) -> Element<'a, Message> {
    let p = theme::palette(dark);
    let mut bubble = column![
        text(t!("formatting.by_hand_title", tool = tool).to_string())
            .size(12.5)
            .font(theme::UI_BOLD)
            .color(p.text),
        text(t!("formatting.by_hand_body").to_string())
            .size(12)
            .color(theme::muted_strong(dark)),
    ]
    .spacing(6);
    for part in hint.split(" · ") {
        let link = part.starts_with("http");
        bubble = bubble.push(
            text(part.to_string())
                .size(12)
                .font(theme::MONO)
                .color(if link {
                    theme::muted_strong(dark)
                } else {
                    p.accent
                }),
        );
    }
    container(bubble)
        .padding([10, 12])
        .max_width(320)
        .style(theme::help_bubble(dark))
        .into()
}

/// What can be done about the chosen tool: install it, remove it, or how to
/// get it. Nothing to do: a dash.
fn action<'a>(dark: bool, tool: &str, status: &FormattingStatus) -> Element<'a, Message> {
    let nothing =
        || -> Element<'a, Message> { text("—").size(13).color(theme::muted_strong(dark)).into() };
    let Some(info) = catalog::tool(tool) else {
        return nothing();
    };
    let small = |icon: &str, label: String, style: ButtonStyle| {
        button(with_picto(icon, label))
            .padding([5, 12])
            .style(style)
    };
    if status.installing.contains(info.id) {
        return text(t!("prefs.server_installing").to_string())
            .size(12)
            .color(theme::muted_strong(dark))
            .into();
    }
    theme::in_popin(|| match status.found.get(info.id) {
        Some(_) if status.removable.contains(info.id) => small(
            "trash-2",
            t!("prefs.server_uninstall").to_string(),
            Box::new(theme::DangerTonal { dark }.style()),
        )
        .on_press(Message::UninstallFormatter(info.id))
        .into(),
        Some(_) => nothing(),
        None => match info.installer {
            // How to get it, in a bubble: the command and where to look.
            Installer::Manual(hint) => tooltip(
                small(
                    "info",
                    t!("formatting.how_to").to_string(),
                    Box::new(theme::Outline { dark }.style()),
                )
                .on_press(Message::Preferences(PreferencesMessage::Help)),
                by_hand_bubble(dark, info.label, hint),
                tooltip::Position::Left,
            )
            .gap(6)
            .into(),
            _ => small(
                "download",
                t!("formatting.install_named", tool = info.label).to_string(),
                Box::new(theme::Tonal { dark }.style()),
            )
            .on_press(Message::InstallFormatter(info.id))
            .into(),
        },
    })
}

/// The formatter the file in front takes, why, and the choice for its
/// project.
fn current_card<'a>(dark: bool, status: &FormattingStatus) -> Option<Element<'a, Message>> {
    let current = status.current.as_ref()?;
    let language = catalog::language(current.language)?;
    let (line, why, tool): (String, Option<String>, Option<&'static str>) = match &current.choice {
        Choice::Use { tool, why } => (
            t!("formatting.used_here", tool = choice_label(tool).as_str()).to_string(),
            Some(reason(why)),
            Some(*tool),
        ),
        Choice::Several(tools) => {
            let names: Vec<String> = tools.iter().map(|t| choice_label(t)).collect();
            (
                t!("formatting.several", tools = names.join(", ").as_str()).to_string(),
                None,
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
        220.0,
        move |tool| {
            Message::Preferences(PreferencesMessage::ProjectFormatterChosen(
                root.clone(),
                id,
                (!tool.is_empty()).then_some(tool),
            ))
        },
    );
    // What is used here, and why, as a pill.
    let mut said = row![text(line).size(12.5).color(theme::muted_strong(dark))]
        .spacing(8)
        .align_y(Alignment::Center);
    if let Some(why) = why {
        said = said.push(
            container(text(why).size(11.5))
                .padding([2, 10])
                .style(theme::pill(dark, theme::Tone::Quiet)),
        );
    }
    let said = said.wrap();
    let picto: Element<Message> = crate::popin::glyph("file", 20.0)
        .map(|g| Element::from(g.color(theme::palette(dark).accent)))
        .unwrap_or_else(|| text("").into());
    let tile = container(picto)
        .width(40)
        .height(40)
        .center_x(40)
        .center_y(40)
        .style(theme::popin_tile(dark, false));
    let title = column![
        text(t!("formatting.open_file", language = language.label).to_string())
            .size(14)
            .font(theme::UI_SEMIBOLD),
        said,
    ]
    .spacing(4)
    .width(Length::Fill);
    let mut control = row![
        text(t!("formatting.for_project", project = name.as_str()).to_string())
            .size(13)
            .color(theme::muted_strong(dark)),
        super::help::button_for(
            dark,
            t!("formatting.project_help_title").to_string(),
            t!("formatting.project_help").to_string(),
            None,
        ),
        choose,
    ]
    .spacing(10)
    .align_y(Alignment::Center);
    if let Some(tool) = tool {
        // What is missing can be had from here.
        if !status.found.contains_key(tool) && catalog::tool(tool).is_some() {
            control = control.push(action(dark, tool, status));
        }
    }
    // Too narrow for one line: the title above, what is set under it.
    let inside: Element<Message> = if super::help::room() < CARD_ROOM {
        column![
            row![tile, title].spacing(14).align_y(Alignment::Center),
            control,
        ]
        .spacing(12)
        .into()
    } else {
        row![tile, title, control]
            .spacing(14)
            .align_y(Alignment::Center)
            .into()
    };
    Some(
        container(inside)
            .padding([14, 16])
            .width(Length::Fill)
            .style(theme::settings_card(dark))
            .into(),
    )
}

/// Under this width the card of the open file folds in two: its title and
/// what is said of it need room next to the project's choice.
const CARD_ROOM: f32 = 1150.0;

/// Whether the page is too narrow for the table: each line folds in two.
fn compact() -> bool {
    super::help::room() < 860.0
}

/// The columns of the table: the formatter, the state and the action have a
/// width of their own, the language takes what is left (190 px at best).
const COLUMNS: [f32; 5] = [170.0, 240.0, 112.0, 160.0, 84.0];

fn languages_card<'a>(
    config: &Config,
    dark: bool,
    status: &FormattingStatus,
) -> Element<'a, Message> {
    let head = row![
        column_head(
            t!("formatting.col_language").to_string(),
            Length::Fill,
            false,
            dark,
            None,
        ),
        column_head(
            t!("formatting.col_tool").to_string(),
            COLUMNS[1],
            false,
            dark,
            Some("formatting.col_tool_help"),
        ),
        column_head(
            t!("formatting.col_state").to_string(),
            COLUMNS[2],
            false,
            dark,
            Some("formatting.col_state_help"),
        ),
        column_head(
            t!("formatting.col_save").to_string(),
            COLUMNS[4],
            false,
            dark,
            Some("formatting.col_save_help"),
        ),
        column_head(
            t!("formatting.col_action").to_string(),
            COLUMNS[3],
            true,
            dark,
            None,
        ),
    ]
    .spacing(12)
    .padding([10, 16])
    .width(Length::Fill);
    let compact = compact();
    let mut rows: Vec<Element<'a, Message>> = if compact {
        Vec::new()
    } else {
        vec![head.into()]
    };
    rows.extend(catalog::LANGUAGES.iter().map(|language| {
        let chosen = config
            .formatters
            .get(language.id)
            .map_or(language.tools[0], String::as_str);
        let id = language.id;
        let choose = list(
            dark,
            entries(language, status),
            chosen,
            COLUMNS[1],
            move |tool| Message::Preferences(PreferencesMessage::FormatterChosen(id, tool)),
        );
        let general = config.format_on_save;
        let now = config
            .format_on_save_languages
            .get(language.id)
            .copied()
            .unwrap_or(general);
        let on_save = switch(
            dark,
            now,
            Message::Preferences(PreferencesMessage::FormatOnSaveLanguage(
                language.id.to_string(),
                !now,
            )),
        );
        if compact {
            return column![
                row![
                    container(text(language.label.to_string()).size(13)).width(Length::Fill),
                    state(dark, language, chosen, status),
                ]
                .align_y(Alignment::Center),
                row![
                    choose,
                    iced::widget::Space::new().width(Length::Fill),
                    text(t!("formatting.col_save").to_string())
                        .size(12)
                        .color(theme::muted_strong(dark)),
                    on_save,
                    action(dark, chosen, status),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(8)
            .padding([10, 16])
            .width(Length::Fill)
            .into();
        }
        let line: Element<Message> = row![
            container(text(language.label.to_string()).size(13)).width(Length::Fill),
            container(choose).width(COLUMNS[1]),
            container(state(dark, language, chosen, status)).width(COLUMNS[2]),
            container(on_save).width(COLUMNS[4]),
            container(action(dark, chosen, status))
                .width(COLUMNS[3])
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(12)
        .padding([8, 16])
        .width(Length::Fill)
        .align_y(Alignment::Center)
        .into();
        line
    }));
    let table = card_of_rows(dark, rows);
    column![
        row![
            text(t!("formatting.by_language").to_string())
                .size(14)
                .font(theme::UI_SEMIBOLD),
            super::help::button_for(
                dark,
                t!("formatting.by_language").to_string(),
                t!("formatting.by_language_help").to_string(),
                None,
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        table,
    ]
    .spacing(8)
    .width(Length::Fill)
    .into()
}

/// The title of a column; the ones that need it have a “?”.
fn column_head<'a>(
    label: String,
    width: impl Into<Length>,
    right: bool,
    dark: bool,
    help: Option<&'static str>,
) -> Element<'a, Message> {
    let mut line = row![text(label.to_uppercase())
        .size(11)
        .font(theme::UI_SEMIBOLD)
        .color(theme::muted_strong(dark))]
    .spacing(6)
    .align_y(Alignment::Center);
    if let Some(key) = help {
        let (title, body) = match key {
            "formatting.col_tool_help" => (
                t!("formatting.col_tool").to_string(),
                t!("formatting.col_tool_help").to_string(),
            ),
            "formatting.col_save_help" => (
                t!("formatting.col_save").to_string(),
                t!("formatting.col_save_help").to_string(),
            ),
            _ => (
                t!("formatting.col_state").to_string(),
                t!("formatting.col_state_help").to_string(),
            ),
        };
        line = line.push(super::help::button_for(dark, title, body, None));
    }
    container(line)
        .width(width)
        .align_x(if right {
            iced::alignment::Horizontal::Right
        } else {
            iced::alignment::Horizontal::Left
        })
        .into()
}

/// The rows of Prettier's settings.
fn prettier_rows<'a>(config: &Config, dark: bool) -> Vec<Element<'a, Message>> {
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
    vec![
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
            list(dark, commas, style.trailing_commas.flag(), 300.0, |flag| {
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
    ]
}

/// A setting of a formatter: its name with its “?”, then a switch or a list.
fn option_row<'a>(
    dark: bool,
    tool: &'static str,
    opt: &'static options::Opt,
    config: &Config,
) -> Element<'a, Message> {
    let chosen = config
        .formatter_options
        .get(tool)
        .cloned()
        .unwrap_or_default();
    let value = options::value(opt, &chosen).to_string();
    let id = opt.id;
    choice_row(
        dark,
        (opt.label)(),
        (opt.help)(),
        opt.kind,
        opt.default,
        value,
        move |picked| {
            Message::Preferences(PreferencesMessage::FormatOption(
                tool.to_string(),
                id.to_string(),
                picked,
            ))
        },
    )
}

/// A setting that is a switch or a choice: its name with its “?” (which says
/// its default), then the control. `set` makes the message for a value.
pub(super) fn choice_row<'a>(
    dark: bool,
    label: String,
    help: String,
    kind: options::Kind,
    default: &str,
    value: String,
    set: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let said = match kind {
        options::Kind::Bool => {
            if default == "true" {
                t!("help.on").to_string()
            } else {
                t!("help.off").to_string()
            }
        }
        options::Kind::Choice(_) => default.to_string(),
    };
    let control: Element<Message> = match kind {
        options::Kind::Bool => {
            let on = value == "true";
            switch(dark, on, set((!on).to_string()))
        }
        options::Kind::Choice(all) => {
            let mut values: Vec<&str> = all.to_vec();
            // A value written by hand in the settings stays in the list.
            if !values.contains(&value.as_str()) {
                values.push(value.as_str());
            }
            let entries: Vec<Entry> = values
                .into_iter()
                .map(|v| Entry {
                    id: v.to_string(),
                    label: v.to_string(),
                })
                .collect();
            list(dark, entries, &value, 220.0, set)
        }
    };
    row![
        container(
            row![
                text(label.clone()).size(13),
                super::help::button_for(dark, label, help, Some(said)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .width(Length::Fill),
        control,
    ]
    .spacing(16)
    .padding([12, 16])
    .align_y(Alignment::Center)
    .into()
}

/// The formatters that have settings of the editor's own, and are there.
fn configurable(status: &FormattingStatus) -> Vec<&'static catalog::Tool> {
    catalog::TOOLS
        .iter()
        .filter(|tool| has_settings(tool.id) && status.found.contains_key(tool.id))
        .collect()
}

/// The settings of the formatters: a list of them in a card, and in another
/// the settings of the one chosen.
fn settings_view<'a>(
    config: &Config,
    dark: bool,
    status: &FormattingStatus,
    selected: &str,
) -> Element<'a, Message> {
    let tools = configurable(status);
    let chosen = tools
        .iter()
        .find(|tool| tool.id == selected)
        .or(tools.first())
        .copied();
    let list = column(tools.iter().map(|tool| {
        let on = chosen.is_some_and(|c| c.id == tool.id);
        let line = row![
            text(tool.label).size(13),
            iced::widget::Space::new().width(Length::Fill),
            container(text(t!("formatting.installed").to_string()).size(11.5))
                .padding([3, 10])
                .style(theme::pill(dark, theme::Tone::Good)),
        ]
        .align_y(Alignment::Center);
        button(line)
            .padding([7, 10])
            .width(Length::Fill)
            .on_press(Message::Preferences(PreferencesMessage::FormatSelected(
                tool.id.to_string(),
            )))
            .style((theme::SidebarRow { dark, selected: on }).style())
            .into()
    }))
    .spacing(2);
    let left = container(
        column![
            text(t!("formatting.configurable").to_string())
                .size(12)
                .font(theme::UI_SEMIBOLD)
                .color(theme::muted_strong(dark)),
            list,
        ]
        .spacing(8),
    )
    .padding([12, 12])
    .width(240)
    .style(theme::plugin_card(dark));
    let detail: Element<Message> = match chosen {
        Some(tool) => {
            let mut rows = if tool.id == "prettier" {
                prettier_rows(config, dark)
            } else {
                Vec::new()
            };
            rows.extend(options::of(tool.id).map(|opt| option_row(dark, tool.id, opt, config)));
            let note = if tool.id == "prettier" {
                t!("formatting.prettier_note").to_string()
            } else {
                t!("formatting.settings_note", tool = tool.label).to_string()
            };
            let mut body = column![row![
                text(tool.label).size(15).font(theme::UI_BOLD),
                super::help::button_for(dark, tool.label.to_string(), note, None,),
            ]
            .spacing(8)
            .align_y(Alignment::Center)]
            .spacing(12);
            body = body.push(card_of_rows(dark, rows));
            body.into()
        }
        None => text(t!("formatting.none_to_set").to_string())
            .size(12.5)
            .color(theme::muted_strong(dark))
            .into(),
    };
    let detail = container(detail)
        .padding([14, 16])
        .width(Length::Fill)
        .style(theme::plugin_card(dark));
    row![left, detail]
        .spacing(14)
        .align_y(Alignment::Start)
        .into()
}

/// Whether a formatter has settings of the editor's own once it is there.
/// Only Prettier does: the editor gives it a style for the projects that
/// have none. The others read the configuration of the project (a
/// `rustfmt.toml`, a `[tool.black]`, an `.editorconfig`…).
fn has_settings(tool: &str) -> bool {
    tool == "prettier" || options::has(tool)
}

/// Whether there is a formatter installed that has settings to show.
pub(super) fn has_settings_tab(status: &FormattingStatus) -> bool {
    status.found.keys().any(|tool| has_settings(tool))
}

pub(super) fn page<'a>(
    config: &Config,
    dark: bool,
    status: &FormattingStatus,
    tab: FormatTab,
    selected: &str,
) -> Element<'a, Message> {
    let settings_tab = has_settings_tab(status);
    // The settings are only there once something to set is installed.
    let tab = if settings_tab { tab } else { FormatTab::Tools };
    let mut page = column![].spacing(18).width(Length::Fill);
    if settings_tab {
        page = page.push(super::tab_strip(
            dark,
            vec![
                (
                    t!("formatting.tab_tools").to_string(),
                    tab == FormatTab::Tools,
                    PreferencesMessage::FormatTab(FormatTab::Tools),
                ),
                (
                    t!("formatting.tab_settings").to_string(),
                    tab == FormatTab::Settings,
                    PreferencesMessage::FormatTab(FormatTab::Settings),
                ),
            ],
        ));
    }
    match tab {
        FormatTab::Tools => {
            if let Some(card) = current_card(dark, status) {
                page = page.push(card);
            }
            page = page.push(languages_card(config, dark, status));
        }
        FormatTab::Settings => {
            // Prettier's, the only one the editor sets (the others follow
            // the project).
            page = page
                .push(settings_view(config, dark, status, selected))
                .push(
                    text(t!("formatting.others_follow_project").to_string())
                        .size(12)
                        .color(theme::muted_strong(dark)),
                );
        }
    }
    page.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_tab_is_there_only_with_a_formatter_that_has_settings() {
        let mut status = FormattingStatus::default();
        assert!(!has_settings_tab(&status));
        status.found.insert("rustfmt", Place::Machine);
        assert!(has_settings_tab(&status));
        status.found.insert("prettier", Place::Editor);
        assert!(has_settings_tab(&status));
        assert_eq!(configurable(&status).len(), 2);
        // Both tabs draw, and the settings one falls back when nothing is there.
        let config = Config::default();
        for tab in [FormatTab::Tools, FormatTab::Settings] {
            let _ = page(&config, true, &status, tab, "prettier");
            let _ = page(&config, true, &FormattingStatus::default(), tab, "prettier");
        }
    }
}
