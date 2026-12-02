//! Preferences › Plugins: the official plugins to install or remove, the
//! plugins of others (from their GitHub repository), the updates, and a
//! folder to link while writing one.

use iced::widget::{button, column, container, row, text, text_input, Space};
use iced::{Alignment, Element, Length};

use super::{card_of_rows, plain, setting_row, PreferencesMessage};
use crate::app::Message;
use crate::plugins::{PluginMsg, Plugins, Registry};
use crate::theme;

fn msg(m: PluginMsg) -> Message {
    Message::Plugin(m)
}

/// How a button of the page looks: what it does, in a word.
#[derive(Clone, Copy)]
enum Kind {
    /// Important, and it ends nothing (Install, Update).
    Tonal(&'static str),
    /// A loss (Uninstall).
    Danger(&'static str),
    /// The rest.
    Outline(&'static str),
}

/// A small green pill: what is installed.
fn pill(dark: bool, label: String) -> Element<'static, Message> {
    container(text(label).size(11.5))
        .padding([3, 10])
        .style(theme::pill(dark, theme::Tone::Good))
        .into()
}

fn small_button(
    label: String,
    on: Option<Message>,
    dark: bool,
    kind: Kind,
) -> Element<'static, Message> {
    let (icon, style): (
        &str,
        Box<dyn Fn(&iced::Theme, button::Status) -> button::Style>,
    ) = match kind {
        Kind::Tonal(i) => (i, Box::new(theme::Tonal { dark }.style())),
        Kind::Danger(i) => (i, Box::new(theme::DangerTonal { dark }.style())),
        Kind::Outline(i) => (i, Box::new(theme::Outline { dark }.style())),
    };
    let mut line = row![].spacing(6).align_y(Alignment::Center);
    if let Some(glyph) = crate::popin::glyph(icon, 13.0).filter(|_| !icon.is_empty()) {
        line = line.push(glyph);
    }
    theme::in_popin(|| {
        button(line.push(text(label).size(12)))
            .padding([6, 12])
            .on_press_maybe(on)
            .style(style)
    })
    .into()
}

/// A plugin of a list: its label and its controls. Its settings are a page of
/// their own in the preferences.
fn entry<'a>(
    label: iced::widget::Column<'a, Message>,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    row![label.width(Length::Fill), control]
        .spacing(10)
        .align_y(Alignment::Center)
        .padding([12, 16])
        .into()
}

/// Whether a plugin has every word of the search in its id, name or
/// description (accents and capitals apart); nothing typed: all of them.
fn matches(filter: &str, texts: &[&str]) -> bool {
    let hay = plain(&texts.join(" "));
    filter
        .split_whitespace()
        .map(plain)
        .all(|word| hay.contains(word.as_str()))
}

pub(super) fn page<'a>(plugins: &'a Plugins, dark: bool, filter: &str) -> Element<'a, Message> {
    let p = theme::palette(dark);
    let note = move |label: String| text(label).size(12).color(p.muted);
    let error = move |label: String| text(label).size(12).color(theme::error_color(dark));
    let locale = rust_i18n::locale();

    // ── The official plugins ──────────────────────────────────────────
    // The ones installed and the ones that are not, apart.
    let mut official_installed: Vec<Element<Message>> = Vec::new();
    let mut official_available: Vec<Element<Message>> = Vec::new();
    let official: Option<Element<Message>> = match &plugins.registry {
        Registry::Unknown | Registry::Loading => {
            Some(note(t!("plugins.loading_list").to_string()).into())
        }
        Registry::Failed(e) => Some(
            row![
                error(t!("plugins.err_list", error = e.as_str()).to_string()),
                Space::new().width(Length::Fill),
                small_button(
                    t!("plugins.retry").to_string(),
                    Some(msg(PluginMsg::LoadRegistry)),
                    dark,
                    Kind::Outline("rotate-ccw")
                ),
            ]
            .align_y(Alignment::Center)
            .into(),
        ),
        Registry::Loaded(list) => {
            for listed in list.iter().filter(|l| {
                matches(
                    filter,
                    &[&l.id, l.name.get(&locale), l.description.get(&locale)],
                )
            }) {
                let element = {
                    let installed = plugins.get(&listed.id);
                    let busy = plugins.busy.contains(&listed.id);
                    let control: Element<Message> = if busy {
                        note(t!("plugins.working").to_string()).into()
                    } else if let Some(installed) = installed {
                        let v = installed.manifest.version.as_str();
                        let mut r = row![pill(
                            dark,
                            t!("plugins.installed_version", version = v).to_string()
                        )]
                        .spacing(10)
                        .align_y(Alignment::Center);
                        if let Some(newer) = plugins.updates.get(&listed.id) {
                            r = r.push(small_button(
                                t!("plugins.update_to", version = newer.as_str()).to_string(),
                                Some(msg(PluginMsg::InstallOfficial(listed.id.clone()))),
                                dark,
                                Kind::Tonal("refresh-cw"),
                            ));
                        }
                        r.push(small_button(
                            t!("plugins.uninstall").to_string(),
                            Some(msg(PluginMsg::AskUninstall(listed.id.clone()))),
                            dark,
                            Kind::Danger("trash-2"),
                        ))
                        .into()
                    } else {
                        small_button(
                            t!("plugins.install").to_string(),
                            Some(msg(PluginMsg::InstallOfficial(listed.id.clone()))),
                            dark,
                            Kind::Tonal("download"),
                        )
                    };
                    let mut label =
                        column![text(listed.name.get(&locale).to_string()).size(13)].spacing(2);
                    let description = listed.description.get(&locale);
                    if !description.is_empty() {
                        label = label.push(note(description.to_string()));
                    }
                    if let Some(e) = plugins.errors.get(&listed.id) {
                        label = label.push(error(e.clone()));
                    }
                    entry(label, control)
                };
                if plugins.get(&listed.id).is_some() {
                    official_installed.push(element);
                } else {
                    official_available.push(element);
                }
            }
            None
        }
    };

    // ── The other plugins installed ───────────────────────────────────
    let listed = |id: &str| match &plugins.registry {
        Registry::Loaded(list) => list.iter().any(|l| l.id == id),
        _ => false,
    };
    let others: Vec<Element<Message>> = plugins
        .installed
        .iter()
        .filter(|i| !(i.origin.official && listed(i.id())))
        .filter(|i| matches(filter, &[i.id(), &i.name(), &i.description()]))
        .map(|installed| {
            let id = installed.id().to_string();
            let source = if let Some(folder) = &installed.origin.linked {
                let f = folder.display().to_string();
                t!("plugins.linked", folder = f.as_str()).to_string()
            } else if let Some(repo) = &installed.origin.repository {
                repo.clone()
            } else {
                String::new()
            };
            let mut label = column![row![
                text(installed.name()).size(13),
                note(format!("v{}", installed.manifest.version)),
            ]
            .spacing(8)]
            .spacing(2);
            let description = installed.description();
            if !description.is_empty() {
                label = label.push(note(description));
            }
            if !source.is_empty() {
                label = label.push(note(source).font(theme::MONO));
            }
            if let Some(e) = plugins.errors.get(&id) {
                label = label.push(error(e.clone()));
            }
            let mut control = row![].spacing(10).align_y(Alignment::Center);
            if plugins.busy.contains(&id) {
                control = control.push(note(t!("plugins.working").to_string()));
            } else {
                if let Some(newer) = plugins.updates.get(&id) {
                    control = control.push(small_button(
                        t!("plugins.update_to", version = newer.as_str()).to_string(),
                        Some(msg(PluginMsg::Update(id.clone()))),
                        dark,
                        Kind::Tonal("refresh-cw"),
                    ));
                }
                control = control.push(small_button(
                    t!("plugins.uninstall").to_string(),
                    Some(msg(PluginMsg::AskUninstall(id.clone()))),
                    dark,
                    Kind::Danger("trash-2"),
                ));
            }
            entry(label, control.into())
        })
        .chain(
            plugins
                .broken
                .iter()
                .filter(|(name, _)| matches(filter, &[name]))
                .map(|(name, why)| {
                    setting_row(
                        name.clone(),
                        error(why.clone()).width(Length::FillPortion(2)).into(),
                    )
                }),
        )
        .collect();

    // ── A plugin of someone else ──────────────────────────────────────
    let fetching = plugins.busy.contains("repo");
    let field = text_input(&t!("plugins.repo_hint"), &plugins.repo_input)
        .on_input(|v| msg(PluginMsg::RepoTyped(v)))
        .on_submit(msg(PluginMsg::FetchRepo))
        .padding([6, 10])
        .size(13)
        .width(Length::Fill)
        .style(theme::Field::new(dark).style());
    let mut add = column![row![
        field,
        small_button(
            t!("plugins.fetch").to_string(),
            (!fetching).then(|| msg(PluginMsg::FetchRepo)),
            dark,
            Kind::Outline("refresh-cw")
        ),
    ]
    .spacing(10)
    .align_y(Alignment::Center),]
    .spacing(8)
    .padding([12, 16]);
    if fetching {
        add = add.push(note(t!("plugins.working").to_string()));
    }
    if let Some(e) = plugins.errors.get("repo") {
        add = add.push(error(e.clone()));
    }
    if let Some(review) = &plugins.review {
        let m = &review.manifest;
        let mut what = Vec::new();
        for c in &m.contributes.commands {
            what.push(t!("plugins.adds_command", name = c.title.get(&locale)).to_string());
        }
        for panel in &m.contributes.panels {
            what.push(t!("plugins.adds_panel", name = panel.title.get(&locale)).to_string());
        }
        if m.starts_with_editor() {
            what.push(t!("plugins.adds_startup").to_string());
        }
        let mut card = column![
            row![
                text(m.name.get(&locale).to_string())
                    .size(14)
                    .font(theme::UI_SEMIBOLD),
                note(format!("v{}", m.version)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            note(format!(
                "{} · {}",
                m.author
                    .clone()
                    .unwrap_or_else(|| t!("plugins.unknown_author").to_string()),
                review.repository
            )),
        ]
        .spacing(6);
        let description = m.description.get(&locale);
        if !description.is_empty() {
            card = card.push(text(description.to_string()).size(12.5));
        }
        for line in what {
            card = card.push(note(format!("• {line}")));
        }
        card = card.push(error(t!("plugins.warning").to_string())).push(
            row![
                small_button(
                    t!("confirm.cancel").to_string(),
                    Some(msg(PluginMsg::CancelReview)),
                    dark,
                    Kind::Outline("")
                ),
                Space::new().width(Length::Fill),
                small_button(
                    t!("plugins.install_anyway").to_string(),
                    Some(msg(PluginMsg::AcceptReview)),
                    dark,
                    Kind::Tonal("download")
                ),
            ]
            .align_y(Alignment::Center),
        );
        add = add.push(
            container(card.padding(14))
                .width(Length::Fill)
                .style(theme::card(dark)),
        );
    }

    let mut tools = row![
        small_button(
            if plugins.checking_updates {
                t!("plugins.checking").to_string()
            } else {
                t!("plugins.check_updates").to_string()
            },
            (!plugins.checking_updates).then(|| msg(PluginMsg::CheckUpdates)),
            dark,
            Kind::Outline(""),
        ),
        small_button(
            t!("plugins.guide").to_string(),
            Some(msg(PluginMsg::OpenGuide)),
            dark,
            Kind::Outline("book-open")
        ),
    ]
    .spacing(10)
    .align_y(Alignment::Center);
    if cfg!(unix) {
        tools = tools.push(small_button(
            t!("plugins.link").to_string(),
            Some(msg(PluginMsg::LinkFolder)),
            dark,
            Kind::Outline("folder-open"),
        ));
    }

    let heading = |label: String| text(label).size(13).font(theme::UI_SEMIBOLD);
    let search = text_input(&t!("plugins.search_placeholder"), filter)
        .on_input(|v| Message::Preferences(PreferencesMessage::PluginFilter(v)))
        .padding([7, 10])
        .size(13)
        .width(Length::Fill)
        .style(theme::Field::new(dark).style());
    let mut page = column![note(t!("plugins.intro").to_string()), tools, search].spacing(12);
    // What the official list says (loading, failed) before the plugins.
    if let Some(state) = official {
        page = page.push(state);
    }
    // Installed: the official ones, then the others and the broken ones.
    let mut installed = official_installed;
    installed.extend(others);
    let none_found = installed.is_empty() && official_available.is_empty();
    if !installed.is_empty() {
        page = page
            .push(heading(t!("plugins.section_installed").to_string()))
            .push(card_of_rows(dark, installed));
    }
    if !official_available.is_empty() {
        page = page
            .push(heading(t!("plugins.section_available").to_string()))
            .push(card_of_rows(dark, official_available));
    }
    if !filter.trim().is_empty() && none_found {
        page = page.push(note(t!("plugins.search_none").to_string()));
    }
    page.push(heading(t!("plugins.add_other").to_string()))
        .push(
            container(add)
                .width(Length::Fill)
                .style(theme::settings_card(dark)),
        )
        .into()
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn the_search_of_the_plugins_wants_every_word_in_the_id_the_name_or_the_description() {
        let git = ["acme.git", "Git", "Branches et commits"];
        assert!(matches("", &git), "nothing typed: every plugin");
        assert!(matches("GIT", &git));
        assert!(matches("branche commit", &git));
        assert!(matches("acme", &git));
        assert!(!matches("terminal", &git));
        assert!(!matches("git terminal", &git), "every word must be there");
    }
}
