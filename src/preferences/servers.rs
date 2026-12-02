//! The Language servers page: a table to install them, and, once one that
//! has settings is there, a second tab with the settings of its language.

use iced::widget::{button, column, container, row, text, tooltip};
use iced::{Alignment, Element, Length};

use super::formatting::{by_hand_bubble, with_picto};
use super::{groups, setting_row, PreferencesMessage, ServerStatus, ServersTab};
use crate::app::Message;
use crate::config::Config;
use crate::lsp_install::{Installer, ServerInfo, SERVERS};
use crate::theme;

/// The languages whose server has settings, with the name they go by.
const WITH_SETTINGS: [(&str, &str); 3] = [
    ("typescript", "TypeScript / JavaScript"),
    ("rust", "Rust"),
    ("python", "Python"),
];

/// The languages with settings whose server is installed.
fn configurable(status: &ServerStatus) -> Vec<(&'static str, &'static str)> {
    WITH_SETTINGS
        .into_iter()
        .filter(|(language, _)| status.languages.contains(language))
        .collect()
}

/// Whether the second tab is there.
pub(super) fn has_settings_tab(status: &ServerStatus) -> bool {
    !configurable(status).is_empty()
}

/// The page. `general` is what holds for every language (completion on or
/// off), drawn by the caller with the other settings.
pub(super) fn page<'a>(
    config: &Config,
    dark: bool,
    status: &ServerStatus,
    tab: ServersTab,
    selected: &str,
    general: Element<'a, Message>,
) -> Element<'a, Message> {
    let settings_tab = has_settings_tab(status);
    // Without a server that has settings, there is only the first tab.
    let tab = if settings_tab {
        tab
    } else {
        ServersTab::Servers
    };
    let mut page = column![].spacing(18).width(Length::Fill);
    if settings_tab {
        page = page.push(super::tab_strip(
            dark,
            vec![
                (
                    t!("servers.tab_servers").to_string(),
                    tab == ServersTab::Servers,
                    PreferencesMessage::ServersTab(ServersTab::Servers),
                ),
                (
                    t!("servers.tab_settings").to_string(),
                    tab == ServersTab::Settings,
                    PreferencesMessage::ServersTab(ServersTab::Settings),
                ),
            ],
        ));
    }
    match tab {
        ServersTab::Servers => {
            page = page.push(general).push(table(dark, status));
        }
        ServersTab::Settings => {
            page = page.push(settings_view(config, dark, status, selected));
        }
    }
    page.into()
}

/// The state of a server, as a pill.
fn state<'a>(dark: bool, info: &ServerInfo, status: &ServerStatus) -> Element<'a, Message> {
    let (tone, label) = if status.installing.contains(info.binary) {
        (
            theme::Tone::Quiet,
            t!("prefs.server_installing").to_string(),
        )
    } else if status.removing.contains(info.binary) {
        (
            theme::Tone::Quiet,
            t!("prefs.server_uninstalling").to_string(),
        )
    } else if status.ready.contains(info.binary) {
        (theme::Tone::Good, t!("formatting.installed").to_string())
    } else if matches!(info.installer, Installer::Manual(_)) {
        (
            theme::Tone::Accent,
            t!("formatting.state_manual").to_string(),
        )
    } else {
        (
            theme::Tone::Warn,
            t!("formatting.not_installed").to_string(),
        )
    };
    container(text(label).size(11.5))
        .padding([3, 10])
        .style(theme::pill(dark, tone))
        .into()
}

/// What can be done about a server: install it, remove it, or how to get it.
fn action<'a>(dark: bool, info: &ServerInfo, status: &ServerStatus) -> Element<'a, Message> {
    if status.installing.contains(info.binary) || status.removing.contains(info.binary) {
        return text("…").size(13).color(theme::muted_strong(dark)).into();
    }
    theme::in_popin(|| {
        if status.ready.contains(info.binary) {
            // Only what the editor installed can be removed.
            if status.removable.contains(info.binary) {
                button(with_picto(
                    "trash-2",
                    t!("prefs.server_uninstall").to_string(),
                ))
                .padding([5, 12])
                .on_press(Message::UninstallServer(info.binary))
                .style(theme::DangerTonal { dark }.style())
                .into()
            } else {
                text("—").size(13).color(theme::muted_strong(dark)).into()
            }
        } else if let Installer::Manual(hint) = info.installer {
            tooltip(
                button(with_picto("info", t!("formatting.how_to").to_string()))
                    .padding([5, 12])
                    .on_press(Message::Preferences(PreferencesMessage::Help))
                    .style(theme::Outline { dark }.style()),
                by_hand_bubble(dark, info.label, hint),
                tooltip::Position::Left,
            )
            .gap(6)
            .into()
        } else {
            button(with_picto(
                "download",
                t!("prefs.server_install").to_string(),
            ))
            .padding([5, 12])
            .on_press(Message::InstallServer(info.binary))
            .style(theme::Tonal { dark }.style())
            .into()
        }
    })
}

/// The servers, one per line: language, state, action.
fn table<'a>(dark: bool, status: &ServerStatus) -> Element<'a, Message> {
    let head = |label: String, width: Length, right: bool| -> Element<'a, Message> {
        container(
            text(label.to_uppercase())
                .size(11)
                .font(theme::UI_SEMIBOLD)
                .color(theme::muted_strong(dark)),
        )
        .width(width)
        .align_x(if right {
            iced::alignment::Horizontal::Right
        } else {
            iced::alignment::Horizontal::Left
        })
        .into()
    };
    let compact = super::help::room() < 640.0;
    let head: Element<'a, Message> = row![
        head(
            t!("formatting.col_language").to_string(),
            Length::Fill,
            false
        ),
        head(
            t!("formatting.col_state").to_string(),
            Length::Fixed(140.0),
            false
        ),
        head(
            t!("formatting.col_action").to_string(),
            Length::Fixed(180.0),
            true
        ),
    ]
    .spacing(12)
    .padding([10, 16])
    .width(Length::Fill)
    .into();
    let mut rows: Vec<Element<'a, Message>> = if compact { Vec::new() } else { vec![head] };
    rows.extend(SERVERS.iter().map(|info| {
        let name = format!("{} ({})", info.label, info.extensions.join(" "));
        if compact {
            return column![
                row![
                    container(text(name).size(13)).width(Length::Fill),
                    state(dark, info, status),
                ]
                .align_y(Alignment::Center),
                row![
                    iced::widget::Space::new().width(Length::Fill),
                    action(dark, info, status)
                ],
            ]
            .spacing(8)
            .padding([10, 16])
            .width(Length::Fill)
            .into();
        }
        row![
            container(text(name).size(13)).width(Length::Fill),
            container(state(dark, info, status)).width(140),
            container(action(dark, info, status))
                .width(180)
                .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(12)
        .padding([8, 16])
        .width(Length::Fill)
        .align_y(Alignment::Center)
        .into()
    }));
    column![
        row![
            text(t!("prefs.nav_servers").to_string())
                .size(14)
                .font(theme::UI_SEMIBOLD),
            super::help::button_for(
                dark,
                t!("prefs.nav_servers").to_string(),
                t!("prefs.servers_intro").to_string(),
                None,
            ),
            super::help::immediate(dark),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        super::card_of_rows(dark, rows),
    ]
    .spacing(8)
    .width(Length::Fill)
    .into()
}

/// The installed servers that have settings in a card, and in another the
/// settings of the one chosen.
fn settings_view<'a>(
    config: &Config,
    dark: bool,
    status: &ServerStatus,
    selected: &str,
) -> Element<'a, Message> {
    let languages = configurable(status);
    let chosen = languages
        .iter()
        .find(|(language, _)| *language == selected)
        .or(languages.first())
        .copied();
    let list = column(languages.iter().map(|(language, name)| {
        let on = chosen.is_some_and(|(c, _)| c == *language);
        let line = row![
            text(*name).size(13),
            iced::widget::Space::new().width(Length::Fill),
            container(text(t!("formatting.installed").to_string()).size(11.5))
                .padding([3, 10])
                .style(theme::pill(dark, theme::Tone::Good)),
        ]
        .align_y(Alignment::Center);
        button(line)
            .padding([7, 10])
            .width(Length::Fill)
            .on_press(Message::Preferences(PreferencesMessage::ServerSelected(
                language.to_string(),
            )))
            .style((theme::SidebarRow { dark, selected: on }).style())
            .into()
    }))
    .spacing(2);
    let left = container(
        column![
            text(t!("servers.configurable").to_string())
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
        Some((language, name)) => {
            let rows: Vec<Element<Message>> = groups::server_options()
                .into_iter()
                .filter(|(key, _)| key.split_once('.').is_some_and(|(l, _)| l == language))
                .map(|(key, label)| {
                    let on = config.completion_options.get(key).copied().unwrap_or(true);
                    setting_row(
                        label,
                        super::switch(
                            dark,
                            on,
                            Message::Preferences(PreferencesMessage::CompletionOption(
                                key.to_string(),
                                !on,
                            )),
                        ),
                    )
                })
                .collect();
            column![
                row![
                    text(name).size(15).font(theme::UI_BOLD),
                    super::help::button_for(
                        dark,
                        name.to_string(),
                        t!("servers.settings_note", language = name).to_string(),
                        None,
                    ),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                super::card_of_rows(dark, rows),
            ]
            .spacing(12)
            .into()
        }
        None => text(t!("servers.none_to_set").to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_tab_is_there_only_with_a_server_that_has_settings() {
        let mut status = ServerStatus::default();
        assert!(!has_settings_tab(&status));
        // A server with no setting of its own does not bring the tab.
        status.ready.insert("gopls");
        assert!(!has_settings_tab(&status));
        status.languages.insert("rust");
        assert!(has_settings_tab(&status));
        assert_eq!(configurable(&status), [("rust", "Rust")]);
        // Both tabs draw, the second falling back to the first when needed.
        let config = Config::default();
        for tab in [ServersTab::Servers, ServersTab::Settings] {
            let _ = page(&config, true, &status, tab, "rust", text("general").into());
            let _ = page(
                &config,
                true,
                &ServerStatus::default(),
                tab,
                "rust",
                text("general").into(),
            );
        }
    }
}
