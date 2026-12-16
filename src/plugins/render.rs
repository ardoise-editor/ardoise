//! What a panel of a plugin shows, drawn with the editor's own widgets:
//! the tree of [`Node`]s the plugin sent, its controls sending back
//! [`PluginMsg::Ui`] (and [`PluginMsg::Input`] for the fields).

use ardoise_plugin::ui::{ButtonStyle, Item, Node, TextStyle, Tone, TreeItem};
use iced::widget::{
    button, checkbox, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};
use serde_json::{json, Value};

use super::{PanelKey, PluginMsg, Plugins};
use crate::app::Message;
use crate::theme as se_theme;

/// How deep a tree of nodes is drawn: deeper is cut (a plugin's bug must not
/// overflow the stack of the editor).
const MAX_DEPTH: usize = 64;

pub fn view<'a>(
    plugins: &'a Plugins,
    key: &PanelKey,
    node: &'a Node,
    dark: bool,
) -> Element<'a, Message> {
    draw(plugins, key, node, dark, 0)
}

/// A dialog of a plugin cut in the parts of the frame of a popin: the tabs
/// (the first node of its column, if it is a strip of tabs), the body, and
/// the footer (the last node, if it is one).
pub struct DialogParts<'a> {
    pub tabs: Option<Element<'a, Message>>,
    pub body: Element<'a, Message>,
    pub footer: Option<crate::popin::Actions<'a, Message>>,
    /// A note just before the footer (what a test of the form said): it
    /// stays above the footer, in sight however far the body is scrolled.
    /// Ardoise 2.23.
    pub status: Option<Element<'a, Message>>,
    /// A dialog with something to set in its body (a field, a choice, a box,
    /// a button, tabs) is a form: wider, and it stays when the backdrop is
    /// clicked. Only a question (text, and the buttons of its footer) is
    /// narrow: a dialog keeps one width, whatever its body comes to hold.
    pub form: bool,
}

pub fn dialog_parts<'a>(
    plugins: &'a Plugins,
    key: &PanelKey,
    node: &'a Node,
    dark: bool,
) -> DialogParts<'a> {
    let form = has_form(node, 0);
    let (children, spacing) = match node {
        Node::Column {
            children, spacing, ..
        } => (children.as_slice(), spacing.unwrap_or(16.0).max(12.0)),
        other => (std::slice::from_ref(other), 16.0),
    };
    let (tabs, rest) = match children.split_first() {
        Some((
            Node::Tabs {
                id,
                items,
                selected,
            },
            rest,
        )) => (
            Some(tab_strip(key, id, items, selected.as_deref(), dark)),
            rest,
        ),
        _ => (None, children),
    };
    let (footer, rest) = match rest.split_last() {
        Some((Node::Footer { start, end }, rest)) => {
            let draw_all = |nodes: &'a [Node]| -> Vec<Element<'a, Message>> {
                nodes
                    .iter()
                    .map(|n| footer_node(plugins, key, n, dark))
                    .collect()
            };
            (Some((draw_all(start), draw_all(end))), rest)
        }
        _ => (None, rest),
    };
    let (status, rest) = match rest.split_last() {
        Some((Node::Notice { text: said, tone }, rest)) if footer.is_some() => {
            (Some(notice(dark, said, *tone)), rest)
        }
        _ => (None, rest),
    };
    let body = column(rest.iter().map(|c| draw(plugins, key, c, dark, 1)))
        .spacing(spacing)
        .width(Length::Fill)
        .into();
    DialogParts {
        tabs,
        body,
        footer,
        status,
        form,
    }
}

/// Whether a node holds a field, a strip of tabs or tiles.
fn has_form(node: &Node, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    match node {
        Node::Input { .. }
        | Node::Tabs { .. }
        | Node::Tiles { .. }
        | Node::Editor { .. }
        | Node::Select { .. }
        | Node::Checkbox { .. }
        | Node::Radios { .. }
        | Node::Switch { .. }
        | Node::Button { .. } => true,
        Node::Column { children, .. } | Node::Row { children, .. } => {
            children.iter().any(|c| has_form(c, depth + 1))
        }
        Node::Scroll { child, .. } => has_form(child, depth + 1),
        Node::Split { first, second, .. } => {
            has_form(first, depth + 1) || has_form(second, depth + 1)
        }
        _ => false,
    }
}

pub(super) fn ui(key: &PanelKey, action: &str, value: Option<Value>) -> Message {
    Message::Plugin(PluginMsg::Ui(
        key.0.clone(),
        key.1.clone(),
        action.to_string(),
        value,
    ))
}

/// How a button that is only a picto looks, for the style the plugin asked.
fn icon_tone(style: ButtonStyle) -> se_theme::IconTone {
    match style {
        ButtonStyle::Primary | ButtonStyle::Accent => se_theme::IconTone::Accent,
        ButtonStyle::Outline => se_theme::IconTone::Outline,
        ButtonStyle::Ghost => se_theme::IconTone::Muted,
        ButtonStyle::Danger => se_theme::IconTone::Danger,
    }
}

fn draw<'a>(
    plugins: &'a Plugins,
    key: &PanelKey,
    node: &'a Node,
    dark: bool,
    depth: usize,
) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    if depth > MAX_DEPTH {
        return Space::new().into();
    }
    match node {
        Node::Column {
            children,
            spacing,
            padding,
            width,
        } => column(
            children
                .iter()
                .map(|c| draw(plugins, key, c, dark, depth + 1)),
        )
        .spacing(spacing.unwrap_or(6.0))
        .padding(padding.unwrap_or(0.0))
        .width(width.map_or(Length::Fill, Length::Fixed))
        .into(),
        Node::Row {
            children,
            spacing,
            top,
        } => row(children
            .iter()
            .map(|c| draw(plugins, key, c, dark, depth + 1)))
        .spacing(spacing.unwrap_or(6.0))
        .align_y(if *top {
            Alignment::Start
        } else {
            Alignment::Center
        })
        .into(),
        Node::Text {
            text: t,
            style,
            icon,
        } => {
            let label = text(t.as_str()).shaping(iced::widget::text::Shaping::Advanced);
            let drawn: Element<'a, Message> = match style {
                TextStyle::Normal => label.size(13).color(p.text),
                TextStyle::Muted => label.size(12).color(se_theme::secondary(dark)),
                TextStyle::Error => label.size(12.5).color(se_theme::error_color(dark)),
                TextStyle::Bold => label.size(13).font(se_theme::UI_SEMIBOLD).color(p.text),
                TextStyle::Heading => label.size(15).font(se_theme::UI_BOLD).color(p.text),
                TextStyle::Mono => label.size(12.5).font(se_theme::MONO).color(p.text),
                // Small capitals: the title of a block.
                TextStyle::Caption => text(t.to_uppercase())
                    .shaping(iced::widget::text::Shaping::Advanced)
                    .size(11)
                    .font(se_theme::UI_SEMIBOLD)
                    .color(se_theme::muted_strong(dark)),
            }
            .into();
            // Its picto before it, in the accent (the title of a branch).
            let size = if *style == TextStyle::Heading {
                18.0
            } else {
                14.0
            };
            match icon
                .as_deref()
                .and_then(|name| crate::popin::glyph(name, size))
            {
                Some(g) => row![g.color(p.accent), drawn]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into(),
                None => drawn,
            }
        }
        Node::Card { children, spacing } => container(
            column(
                children
                    .iter()
                    .map(|c| draw(plugins, key, c, dark, depth + 1)),
            )
            .spacing(spacing.unwrap_or(10.0)),
        )
        .padding([12, 14])
        .width(Length::Fill)
        .style(se_theme::plugin_card(dark))
        .into(),
        Node::Badge { text: t, tone } => pill(dark, t, *tone),
        Node::Divider => {
            let p = se_theme::palette(dark);
            row![
                Space::new().width(4),
                container(Space::new().width(1).height(20)).style(move |_: &iced::Theme| {
                    container::Style {
                        background: Some(iced::Background::Color(p.border)),
                        ..container::Style::default()
                    }
                }),
                Space::new().width(4),
            ]
            .into()
        }
        Node::Group { children } => {
            let p = se_theme::palette(dark);
            container(
                row(children
                    .iter()
                    .map(|c| draw(plugins, key, c, dark, depth + 1)))
                .spacing(2)
                .align_y(Alignment::Center),
            )
            .padding(3)
            .style(move |_: &iced::Theme| container::Style {
                border: iced::Border {
                    color: p.border,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            })
            .into()
        }
        Node::Switch {
            id,
            checked,
            enabled,
        } => crate::preferences::switch_with(
            dark,
            *checked,
            enabled.then(|| ui(key, id, Some(json!(!checked)))),
        ),
        Node::Radios {
            id,
            items,
            selected,
        } => row(items.iter().map(|item| {
            let on = selected.as_deref() == Some(item.id.as_str());
            radio_card(item, on, dark, ui(key, id, Some(json!(item.id))))
        }))
        .spacing(10)
        .into(),
        Node::Notice { text: t, tone } => notice(dark, t, *tone),
        Node::Help { title, text: t } => {
            crate::preferences::help::button_for(dark, title.clone(), t.clone(), None)
        }
        Node::Button {
            label,
            action,
            style,
            enabled,
            icon,
            tooltip,
            show_label,
            badge,
            active,
            menu,
            ..
        } if badge.is_some() || *active || !menu.is_empty() => rich_button(
            plugins,
            key,
            node,
            label,
            action,
            *style,
            *enabled,
            icon,
            tooltip,
            *show_label,
            badge,
            *active,
            menu,
            dark,
        ),
        Node::Button {
            label,
            action,
            style,
            enabled,
            icon,
            tooltip,
            show_label,
            ..
        } => {
            // A picto: a square button, its label the tooltip. An icon the
            // editor doesn't know is drawn as the plain button.
            if let Some(picto) = icon.as_deref().filter(|_| !show_label).and_then(|name| {
                crate::popin::icon_button(
                    dark,
                    name,
                    tooltip.as_deref().unwrap_or(label),
                    enabled.then(|| ui(key, action, None)),
                    icon_tone(*style),
                )
            }) {
                return picto;
            }
            let style = *style;
            let shown: Element<'a, Message> = match icon
                .as_deref()
                .filter(|_| *show_label)
                .and_then(|name| crate::popin::glyph(name, 14.0))
            {
                // The picto and its label.
                Some(picto) => row![picto, text(label.as_str()).size(12.5)]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .into(),
                None => text(label.as_str()).size(12.5).into(),
            };
            let b = button(shown)
                .padding([5, 12])
                .on_press_maybe(enabled.then(|| ui(key, action, None)))
                .style(button_look(style, dark, false, on_card(plugins, key)));
            // What it does, when its label does not say it all (`Σ`, a key).
            match tooltip {
                Some(tip) => se_theme::with_tip(dark, Element::from(b), tip.clone()),
                None => b.into(),
            }
        }
        Node::Input {
            id,
            value,
            placeholder,
            submit,
            secret,
            width,
            focus,
            submit_back,
            cancel,
            browse,
            icon,
        } => {
            let shown = plugins.input_text(key, id, value);
            let (k, field) = (key.clone(), id.clone());
            let revealed = plugins.revealed.contains(&(key.clone(), id.clone()));
            let mut input = text_input(placeholder, shown)
                .on_input(move |v| {
                    Message::Plugin(PluginMsg::Input(k.0.clone(), k.1.clone(), field.clone(), v))
                })
                .secure(*secret && !revealed)
                .padding([6, 10])
                .size(13)
                .style(se_theme::Field::new(dark).style());
            // A picto at its left (the design's magnifier of a search).
            if let Some(code_point) = icon.as_deref().and_then(crate::popin::lucide) {
                input = input.icon(iced::widget::text_input::Icon {
                    font: iced_fonts::LUCIDE_FONT,
                    code_point,
                    size: Some(iced::Pixels(13.0)),
                    spacing: 6.0,
                    side: iced::widget::text_input::Side::Left,
                });
            }
            if let Some(action) = submit {
                input = input.on_submit(ui(key, action, Some(json!(shown))));
            }
            // A search: the keyboard at once, and its keys.
            let grab =
                (*focus && !plugins.autofocused.contains(&(key.clone(), id.clone()))).then(|| {
                    Message::Plugin(PluginMsg::FieldFocused(
                        key.0.clone(),
                        key.1.clone(),
                        id.clone(),
                    ))
                });
            let keys = super::field::Keys {
                next: submit_back
                    .as_ref()
                    .and(submit.as_ref())
                    .map(|action| ui(key, action, Some(json!(shown)))),
                previous: submit_back
                    .as_ref()
                    .map(|action| ui(key, action, Some(json!(shown)))),
                cancel: cancel.as_ref().map(|action| {
                    Message::Plugin(PluginMsg::FieldCancel(
                        key.0.clone(),
                        key.1.clone(),
                        action.clone(),
                    ))
                }),
            };
            let (k, name) = (key.clone(), id.clone());
            let slot = (key.clone(), id.clone());
            let asked = plugins.field_act.as_ref().filter(|(of, _)| *of == slot);
            let field = super::field::Field::new(input, grab, keys).menu(super::field::Menu {
                value: shown,
                opens: Box::new(move |selected| {
                    Message::Plugin(PluginMsg::FieldMenu(
                        k.0.clone(),
                        k.1.clone(),
                        name.clone(),
                        selected,
                    ))
                }),
                act: asked.map(|(_, act)| (*act, Message::Plugin(PluginMsg::FieldActed))),
            });
            // What is hidden is not copied.
            let copied = plugins.field_selected && (!*secret || revealed);
            let filled = !shown.is_empty();
            let mut field = crate::pointer_area::context_menu(field, move || {
                use super::field::Act;
                use crate::app::context_menus::{grouped, keyed, plain, platform_key};
                let entry = |on: bool, label, letter: &str, act| {
                    let ((plugin, panel), id) = slot.clone();
                    let message = Message::Plugin(PluginMsg::FieldAct(plugin, panel, id, act));
                    keyed(on, label, platform_key(letter), message)
                };
                let entries = grouped(vec![
                    vec![
                        entry(copied, t!("ctx.cut"), "X", Act::Cut),
                        entry(copied, t!("ctx.copy"), "C", Act::Copy),
                        entry(true, t!("ctx.paste"), "V", Act::Paste),
                    ],
                    vec![entry(filled, t!("ctx.select_all"), "A", Act::SelectAll)],
                ]);
                plain(&entries, 220.0, dark)
            });
            if *secret {
                // The eye shows what is typed, or hides it again.
                let msg =
                    Message::Plugin(PluginMsg::Reveal(key.0.clone(), key.1.clone(), id.clone()));
                let name = if revealed { "eye-off" } else { "eye" };
                let tip = if revealed {
                    t!("plugins.hide_secret")
                } else {
                    t!("plugins.show_secret")
                };
                if let Some(eye) = crate::popin::icon_button(
                    dark,
                    name,
                    &tip,
                    Some(msg),
                    se_theme::IconTone::Muted,
                ) {
                    field = iced::widget::stack![
                        field,
                        container(eye)
                            .width(Length::Fill)
                            .align_x(iced::alignment::Horizontal::Right)
                            .padding(iced::Padding {
                                top: 1.0,
                                right: 1.0,
                                ..iced::Padding::ZERO
                            })
                    ]
                    .into();
                }
            }
            // A folder button inside the field, at its right.
            if let Some(action) = browse {
                if let Some(folder) = crate::popin::icon_button(
                    dark,
                    "folder-open",
                    &t!("plugins.browse"),
                    Some(ui(key, action, None)),
                    se_theme::IconTone::Muted,
                ) {
                    field = iced::widget::stack![
                        field,
                        container(folder)
                            .width(Length::Fill)
                            .align_x(iced::alignment::Horizontal::Right)
                            .padding(iced::Padding {
                                top: 1.0,
                                right: 1.0,
                                ..iced::Padding::ZERO
                            })
                    ]
                    .into();
                }
            }
            match width {
                Some(w) => container(field).width(Length::Fixed(*w)).into(),
                None => field,
            }
        }
        Node::Checkbox { id, label, checked } => {
            let (k, id) = (key.clone(), id.clone());
            checkbox(*checked)
                .label(label.as_str())
                .size(15)
                .text_size(13)
                .on_toggle(move |on| ui(&k, &id, Some(json!(on))))
                .into()
        }
        Node::Select {
            id,
            options,
            selected,
            placeholder,
            monospace_fonts,
            width,
            tone,
        } => {
            let (k, id) = (key.clone(), id.clone());
            let fonts: &[String] = if *monospace_fonts {
                se_theme::installed_mono_fonts()
            } else {
                &[]
            };
            let offered = offered(options, fonts, selected.as_deref());
            pick_list(offered, selected.clone(), move |v: String| {
                ui(&k, &id, Some(json!(v)))
            })
            .placeholder(placeholder.as_str())
            .padding([6, 12])
            .text_size(13)
            .style(se_theme::Select { dark }.inked(tone.map(tone_of)))
            .menu_style(se_theme::Select { dark }.menu_style())
            .width(width.map_or(Length::Shrink, Length::Fixed))
            .into()
        }
        Node::List {
            id,
            items,
            selected,
        } => column(items.iter().map(|item| {
            let on = selected.as_deref() == Some(item.id.as_str());
            let line = list_row(item, on, dark, ui(key, id, Some(json!(item.id))));
            if item.menu.is_empty() {
                return line;
            }
            // Its context menu: an item picked sends its action with the row.
            let (k, entries, row_id) = (key.clone(), item.menu.clone(), item.id.clone());
            crate::pointer_area::context_menu(line, move || {
                menu_card(&k, &entries, Some(json!({"item": row_id})), dark)
            })
        }))
        .width(Length::Fill)
        .into(),
        Node::Fill => Space::new().width(Length::Fill).into(),
        Node::Tabs {
            id,
            items,
            selected,
        } => tab_strip(key, id, items, selected.as_deref(), dark),
        Node::Tiles {
            id,
            items,
            selected,
        } => row(items.iter().map(|item| {
            let on = selected.as_deref() == Some(item.id.as_str());
            tile(item, on, dark, ui(key, id, Some(json!(item.id))))
        }))
        .spacing(8)
        .width(Length::Fill)
        .into(),
        Node::Footer { start, end } => column![
            container(Space::new().height(1))
                .width(Length::Fill)
                .style(se_theme::popin_rule(dark)),
            footer_bar(plugins, key, start, end, dark),
        ]
        .into(),
        Node::Tree { id, items } => {
            let mut rows = Vec::new();
            flatten(items, 0, None, &mut rows);
            column(rows.into_iter().map(|(item, level, tint)| {
                let row = tree_row(key, id, item, level, dark);
                match tint {
                    // The row and all under it on the color of its source.
                    Some(tint) => container(row)
                        .width(Length::Fill)
                        .style(move |_: &iced::Theme| container::Style {
                            background: Some(se_theme::tinted(None, tint, dark)),
                            ..container::Style::default()
                        })
                        .into(),
                    None => row,
                }
            }))
            .width(Length::Fill)
            .into()
        }
        Node::Editor {
            id,
            language,
            read_only,
            height,
            regions,
            mark,
            submit,
            resize,
            attach,
            line,
            placeholder,
            tint,
            ..
        } => {
            let (line, tint) = (*line, *tint);
            // The text of a code editor is drawn whole in a frame that
            // scrolls: what is drawn over it by line (the statement framed,
            // the mark, the list) goes up and down with it.
            let scrolled = scrolls(line, submit);
            let slot = (key.clone(), id.clone());
            let Some((content, _)) = plugins.editors.get(&slot) else {
                return Space::new().into();
            };
            let height = plugins.field_heights.get(&slot).copied().or(*height);
            let open = plugins.completion.as_ref().filter(|c| c.editor == slot);
            let (k, id) = (key.clone(), id.clone());
            let read_only = *read_only;
            let editor = iced::widget::text_editor(content)
                .id(editor_text_id(&slot))
                .on_action(move |action| {
                    Message::Plugin(PluginMsg::EditorAction(
                        k.0.clone(),
                        k.1.clone(),
                        id.clone(),
                        action,
                    ))
                })
                .font(se_theme::MONO)
                .size(EDITOR_SIZE)
                .placeholder(placeholder.as_str())
                // One line: as high as the fields beside it.
                .padding(if line {
                    iced::Padding::from([LINE_PAD, 10.0])
                } else {
                    iced::Padding::from(EDITOR_PAD)
                })
                .height(if line {
                    Length::Fixed(EDITOR_LINE + 2.0 * LINE_PAD)
                } else if scrolled {
                    Length::Shrink
                } else {
                    height.map_or(Length::Fill, Length::Fixed)
                })
                .highlight_with::<crate::editor::highlighter::Highlighter>(
                    crate::editor::highlighter::Settings {
                        dark,
                        extension: language.clone(),
                    },
                    crate::editor::highlighter::to_format,
                );
            // Its frame is the one that scrolls (drawn as the editor's).
            let editor = if scrolled {
                editor.style(|theme, status| iced::widget::text_editor::Style {
                    background: iced::Background::Color(iced::Color::TRANSPARENT),
                    border: iced::Border::default(),
                    ..iced::widget::text_editor::default(theme, status)
                })
            } else if let Some(tint) = tint {
                editor.style(move |theme, status| {
                    let look = iced::widget::text_editor::default(theme, status);
                    iced::widget::text_editor::Style {
                        background: se_theme::tinted(Some(look.background), tint, dark),
                        ..look
                    }
                })
            } else {
                editor
            };
            // The list open takes its keys; in a chat, Enter sends and
            // Shift+Enter starts a line; what takes files has its own paste.
            let keys = EditorKeys {
                slot: slot.clone(),
                listed: open.is_some(),
                submit: submit.clone(),
                attach: attach.is_some(),
                line,
            };
            let editor = editor.key_binding(move |press| keys.binding(press));
            // A frame or a mark is placed by logical line, which wrapping
            // would shift.
            let placed = !regions.is_empty() || mark.is_some() || line;
            let editor = if placed {
                editor.wrapping(iced::widget::text::Wrapping::None)
            } else {
                editor
            };
            let cursor = content.cursor();
            let selects = cursor.selection.is_some_and(|s| s != cursor.position);
            let framed = (!selects)
                .then(|| framed_region(regions, cursor.position.line))
                .flatten();
            // Always the same tree of widgets, whatever is drawn over the
            // editor or under it: a new shape would take its focus away.
            let editor: Element<Message> = {
                let mut layers = iced::widget::Stack::new().push(editor);
                if let Some((first, last)) = framed {
                    layers = layers.push(
                        container(
                            container(Space::new().width(Length::Fill).height(Length::Fixed(
                                (last - first + 1) as f32 * EDITOR_LINE + 2.0,
                            )))
                            .style(move |_: &iced::Theme| {
                                container::Style {
                                    background: Some(iced::Background::Color(iced::Color {
                                        a: 0.07,
                                        ..p.accent
                                    })),
                                    border: iced::Border {
                                        color: p.accent,
                                        width: 1.0,
                                        radius: 0.0.into(),
                                    },
                                    ..container::Style::default()
                                }
                            }),
                        )
                        .padding(iced::Padding {
                            top: EDITOR_PAD + first as f32 * EDITOR_LINE - 1.0,
                            left: 4.0,
                            right: 4.0,
                            bottom: 0.0,
                        })
                        .width(Length::Fill)
                        .height(Length::Fill),
                    );
                }
                // The completions, over the text under the line of the
                // cursor: the editor keeps its height (in a short console the
                // list under it left no room for the text).
                if let Some(open) = open.filter(|_| submit.is_none() && !line) {
                    layers = layers.push(container(completion_list(open, dark)).padding(
                        iced::Padding {
                            top: EDITOR_PAD
                                + (cursor.position.line as f32 + 1.0) * EDITOR_LINE
                                + 2.0,
                            left: 4.0,
                            right: 4.0,
                            bottom: 0.0,
                        },
                    ));
                }
                if let Some(mark) = mark {
                    let red = se_theme::error_color(dark);
                    layers = layers.push(
                        container(
                            container(Space::new().height(2))
                                .width(Length::Fixed(mark.len.max(1) as f32 * EDITOR_CHAR))
                                .style(move |_: &iced::Theme| container::Style {
                                    background: Some(iced::Background::Color(red)),
                                    ..container::Style::default()
                                }),
                        )
                        .padding(iced::Padding {
                            top: EDITOR_PAD + (mark.line as f32 + 1.0) * EDITOR_LINE - 1.0,
                            left: EDITOR_PAD + mark.column as f32 * EDITOR_CHAR,
                            ..iced::Padding::ZERO
                        }),
                    );
                }
                // Its right-click menu: what one does with its text, only
                // copy and select when it is only read.
                let selected = content.selection().is_some_and(|s| !s.is_empty());
                let menu_slot = slot.clone();
                crate::pointer_area::context_menu(layers, move || {
                    use super::field::Act;
                    use crate::app::context_menus::{grouped, keyed, plain, platform_key};
                    let entry = |on: bool, label, letter: &str, act| {
                        let ((plugin, panel), id) = menu_slot.clone();
                        let message = Message::Plugin(PluginMsg::EditorAct(plugin, panel, id, act));
                        keyed(on, label, platform_key(letter), message)
                    };
                    let entries = grouped(vec![
                        vec![
                            entry(selected && !read_only, t!("ctx.cut"), "X", Act::Cut),
                            entry(selected, t!("ctx.copy"), "C", Act::Copy),
                            entry(!read_only, t!("ctx.paste"), "V", Act::Paste),
                        ],
                        vec![entry(true, t!("ctx.select_all"), "A", Act::SelectAll)],
                    ]);
                    plain(&entries, 220.0, dark)
                })
            };
            let editor: Element<Message> = if scrolled {
                let (seen, below) = (slot.clone(), slot.clone());
                // A column in between: it gives its child no minimum height. Alone,
                // a field that shrinks to its text was made as high as the frame
                // (plus its padding) and always showed a scrollbar.
                let view = iced::widget::scrollable(column![editor])
                    .id(editor_scroll_id(&slot))
                    .height(height.map_or(Length::Fill, Length::Fixed))
                    .on_scroll(move |v| {
                        Message::Plugin(PluginMsg::EditorScrolled(
                            seen.clone(),
                            v.absolute_offset().y,
                            v.bounds().height,
                        ))
                    });
                let view = iced::widget::mouse_area(view)
                    .on_press(Message::Plugin(PluginMsg::EditorBelow(below)));
                let focused = plugins.editor_focus.as_ref() == Some(&slot);
                container(view)
                    .style(move |theme: &iced::Theme| {
                        let status = if focused {
                            iced::widget::text_editor::Status::Focused { is_hovered: false }
                        } else {
                            iced::widget::text_editor::Status::Active
                        };
                        let look = iced::widget::text_editor::default(theme, status);
                        let background = match tint {
                            Some(tint) => se_theme::tinted(Some(look.background), tint, dark),
                            None => look.background,
                        };
                        container::Style {
                            background: Some(background),
                            border: look.border,
                            ..container::Style::default()
                        }
                    })
                    .into()
            } else {
                editor
            };
            let over = plugins.attach_over.as_ref() == Some(&slot);
            let editor = container(editor)
                .id(field_id(&slot))
                .width(Length::Fill)
                .padding(if attach.is_some() { 1 } else { 0 })
                .style(move |_: &iced::Theme| container::Style {
                    background: over.then_some(iced::Background::Color(p.accent)),
                    ..container::Style::default()
                });
            let edge: Element<Message> = match resize {
                Some(_) => field_edge(&slot, dark),
                None => Space::new().into(),
            };
            // The completions the plugin gave: under its editor, or above a
            // field one sends from, which is at the bottom. Always as many
            // children, as above.
            // Above a field one sends from (at the bottom); over the text
            // of the others (see the layers).
            let above = match open.filter(|_| submit.is_some() && !line) {
                Some(open) => completion_list(open, dark),
                None => Space::new().into(),
            };
            let under: Element<Message> = Space::new().into();
            // A field of one line: its list under it, over what follows (a
            // grid under a condition does not move).
            let editor: Element<Message> = if line {
                let list: Element<Message> = match open {
                    Some(open) => completion_list(open, dark),
                    None => Space::new().into(),
                };
                super::anchored::anchored(
                    // As wide as the field (its width when none is said).
                    iced_aw::DropDown::new(editor, list, open.is_some())
                        .on_dismiss(Message::Plugin(PluginMsg::CompletionKey("Escape")))
                        .alignment(iced_aw::drop_down::Alignment::Bottom),
                    plugins.window,
                )
            } else {
                editor.into()
            };
            column![above, edge, editor, under].into()
        }
        Node::Grid(grid) => {
            let view = plugins.grids.get(&(key.clone(), grid.id.clone()));
            super::grid::view(key, grid, view, dark)
        }
        Node::Markdown { text } => column(
            crate::preview::markdown::parse(text)
                .iter()
                .map(|block| crate::preview::markdown::block_view(block, dark, None)),
        )
        .spacing(8)
        .width(Length::Fill)
        .into(),
        Node::Picture { path, height } => {
            let Some(Some(picture)) = plugins.pictures.get(path) else {
                return Space::new().height(*height).into();
            };
            let (w, h) = picture.size;
            let width = height * w as f32 / h.max(1) as f32;
            iced::widget::image(picture.handle.clone())
                .content_fit(iced::ContentFit::Contain)
                .width(width.min(2.0 * height))
                .height(*height)
                .into()
        }
        Node::Image { svg, height } => {
            let handle = iced::widget::svg::Handle::from_memory(svg.clone().into_bytes());
            let image = iced::widget::svg(handle).width(Length::Fill);
            match height {
                Some(h) => image.height(Length::Fixed(*h)).into(),
                None => image.height(Length::Shrink).into(),
            }
        }
        Node::Screen(grid) => {
            let focused = plugins
                .screen_focus
                .as_ref()
                .is_some_and(|(k, id)| k == key && *id == grid.id);
            let selected = plugins
                .screen_selections
                .get(key)
                .filter(|(of, _)| *of == grid.id)
                .map(|(_, text)| text.clone());
            super::screen::view(key, grid, dark, focused, selected)
        }
        Node::Separator => container(Space::new().height(1))
            .width(Length::Fill)
            .style(se_theme::rule(dark))
            .into(),
        Node::Space { height } => Space::new().height(height.clamp(0.0, 400.0)).into(),
        Node::Diff { id, .. } => match plugins.diffs.get(key) {
            Some(d) if d.node.id == *id => {
                let key = key.clone();
                let shown = crate::diff_view::view::view(
                    &d.viewer,
                    &crate::diff_view::view::Nav {
                        badge: d
                            .node
                            .badge
                            .as_ref()
                            .map(|b| (b.text.clone(), tone_of(b.tone))),
                        notes: d
                            .node
                            .comment
                            .as_ref()
                            .map(|_| (d.node.notes.clone(), d.node.line)),
                        ..crate::diff_view::view::Nav::plugin(
                            d.node.rollback.is_some(),
                            d.node.options.is_some(),
                        )
                    },
                    dark,
                    String::new(),
                );
                // What is asked of it is asked of the diff of this panel.
                let shown = shown.map(move |message| match message {
                    Message::PluginDiff(_, nav) => Message::PluginDiff(key.clone(), nav),
                    message => message,
                });
                container(shown)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into()
            }
            _ => Space::new().into(),
        },
        Node::Commits {
            id,
            rows,
            selected,
            menu,
            marked,
            reorder,
        } => super::commit_graph::view(
            plugins,
            key,
            id,
            rows,
            selected.as_deref(),
            menu,
            (marked, *reorder),
            dark,
        ),
        Node::Split {
            first,
            second,
            vertical,
            ratio,
            id,
        } => {
            let ratio = plugins.split_ratio(key, id.as_deref(), *ratio);
            // The share of each part, in thousandths.
            let first_part = (ratio * 1000.0).round() as u16;
            let vertical = *vertical;
            let parts = move |a: Element<'a, Message>,
                              b: Element<'a, Message>,
                              line: Element<'a, Message>|
                  -> Element<'a, Message> {
                if vertical {
                    column![
                        container(a)
                            .width(Length::Fill)
                            .height(Length::FillPortion(first_part)),
                        line,
                        container(b)
                            .width(Length::Fill)
                            .height(Length::FillPortion(1000 - first_part)),
                    ]
                    .height(Length::Fill)
                    .into()
                } else {
                    row![
                        container(a)
                            .height(Length::Fill)
                            .width(Length::FillPortion(first_part)),
                        line,
                        container(b)
                            .height(Length::Fill)
                            .width(Length::FillPortion(1000 - first_part)),
                    ]
                    .width(Length::Fill)
                    .into()
                }
            };
            let rule = move |dark: bool| {
                let line = container(Space::new().width(1).height(1)).style(se_theme::rule(dark));
                if vertical {
                    line.width(Length::Fill)
                } else {
                    line.height(Length::Fill)
                }
            };
            let Some(id) = id.clone() else {
                return parts(
                    draw(plugins, key, first, dark, depth + 1),
                    draw(plugins, key, second, dark, depth + 1),
                    rule(dark).into(),
                );
            };
            // A line that can be dragged: a wider band around it takes the
            // pointer.
            let key = key.clone();
            iced::widget::responsive(move |size| {
                let length = if vertical { size.height } else { size.width };
                let start = Message::Plugin(PluginMsg::SplitStart(
                    key.0.clone(),
                    key.1.clone(),
                    id.clone(),
                    length,
                    ratio,
                    vertical,
                ));
                let band = container(rule(dark))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill);
                let band = if vertical {
                    band.width(Length::Fill).height(7)
                } else {
                    band.width(7).height(Length::Fill)
                };
                let handle =
                    iced::widget::mouse_area(band)
                        .on_press(start)
                        .interaction(if vertical {
                            iced::mouse::Interaction::ResizingVertically
                        } else {
                            iced::mouse::Interaction::ResizingHorizontally
                        });
                parts(
                    draw(plugins, &key, first, dark, depth + 1),
                    draw(plugins, &key, second, dark, depth + 1),
                    handle.into(),
                )
            })
            .into()
        }
        Node::Scroll {
            child,
            bottom,
            height,
        } => {
            // A little room above the first line: the accent of a capital
            // (the É of "État") rises above it, and the edge of the scroll
            // cut it off.
            let content = container(draw(plugins, key, child, dark, depth + 1))
                .padding(iced::Padding::ZERO.top(SCROLL_TOP));
            // The bar beside the lines, not over them: the buttons at the
            // end of a line stay whole.
            let s = scrollable(content)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().spacing(4.0),
                ))
                .style(se_theme::Scrollbar { dark }.style())
                .height(height.map_or(Length::Fill, Length::Fixed))
                .width(Length::Fill);
            if *bottom {
                s.anchor_bottom().into()
            } else {
                s.into()
            }
        }
    }
}

/// The room above the first line of a scroll, for the accents of capitals.
const SCROLL_TOP: f32 = 2.0;

/// What finds an editor of a panel in the window.
/// Whether an editor scrolls in a frame of its own (a code editor, not a
/// field one sends from).
pub fn scrolls(line: bool, submit: &Option<String>) -> bool {
    !line && submit.is_none()
}

pub fn editor_scroll_id(slot: &super::grid::GridKey) -> iced::widget::Id {
    let ((plugin, panel), id) = slot;
    iced::widget::Id::from(format!("editor-scroll:{plugin}:{panel}:{id}"))
}

pub fn editor_text_id(slot: &super::grid::GridKey) -> iced::widget::Id {
    let ((plugin, panel), id) = slot;
    iced::widget::Id::from(format!("editor-text:{plugin}:{panel}:{id}"))
}

pub fn field_id(slot: &super::grid::GridKey) -> iced::widget::Id {
    let ((plugin, panel), id) = slot;
    iced::widget::Id::from(format!("field:{plugin}:{panel}:{id}"))
}

/// The top edge of a field, which makes it higher or lower when dragged.
fn field_edge<'a>(slot: &super::grid::GridKey, dark: bool) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    let grip = container(Space::new().width(36).height(3)).style(move |_: &iced::Theme| {
        container::Style {
            background: Some(iced::Background::Color(iced::Color { a: 0.5, ..p.muted })),
            border: iced::border::rounded(1.5),
            ..container::Style::default()
        }
    });
    let band = container(grip)
        .center_x(Length::Fill)
        .center_y(Length::Fixed(9.0));
    iced::widget::mouse_area(band)
        .on_press(Message::Plugin(PluginMsg::FieldResizeStart(slot.clone())))
        .on_double_click(Message::Plugin(PluginMsg::FieldResizeReset(slot.clone())))
        .interaction(iced::mouse::Interaction::ResizingVertically)
        .into()
}

/// The keys of an editor of a panel that are not those of any text.
pub(crate) struct EditorKeys {
    pub slot: super::grid::GridKey,
    /// The list of completions is open.
    pub listed: bool,
    pub submit: Option<String>,
    pub attach: bool,
    /// A field of one line: never a new line.
    pub line: bool,
}

impl EditorKeys {
    pub fn binding(
        &self,
        press: iced::widget::text_editor::KeyPress,
    ) -> Option<iced::widget::text_editor::Binding<Message>> {
        use iced::keyboard::{key::Named, Key};
        use iced::widget::text_editor::{Binding, Status};
        if !matches!(press.status, Status::Focused { .. }) {
            return Binding::from_key_press(press);
        }
        let custom = |message| Some(Binding::Custom(Message::Plugin(message)));
        let modifiers = press.modifiers;
        if self.listed && modifiers.is_empty() {
            let key = match press.key {
                Key::Named(Named::ArrowDown) => Some("ArrowDown"),
                Key::Named(Named::ArrowUp) => Some("ArrowUp"),
                Key::Named(Named::Enter) => Some("Enter"),
                Key::Named(Named::Tab) => Some("Tab"),
                // Heard by the window, which closes the list: the editor
                // keeps the keyboard.
                Key::Named(Named::Escape) => return Some(Binding::Sequence(Vec::new())),
                _ => None,
            };
            if let Some(key) = key {
                return custom(PluginMsg::CompletionKey(key));
            }
        }
        if let (Some(action), Key::Named(Named::Enter)) = (&self.submit, &press.key) {
            if modifiers.shift() && !self.line {
                return Some(Binding::Enter);
            }
            let ((plugin, panel), id) = self.slot.clone();
            return custom(PluginMsg::EditorSubmit(plugin, panel, id, action.clone()));
        }
        // Ctrl+Enter presses the button of the panel (Run, heard by the
        // window): it is not a new line too.
        if press.key == Key::Named(Named::Enter) && (modifiers.command() || self.line) {
            return Some(Binding::Sequence(Vec::new()));
        }
        let pastes = self.attach
            && modifiers.command()
            && !modifiers.alt()
            && press.key.to_latin(press.physical_key) == Some('v');
        if pastes {
            return custom(PluginMsg::FieldPaste(self.slot.clone()));
        }
        Binding::from_key_press(press)
    }
}

/// The completions under an editor: the one picked is lit; a click takes it.
fn completion_list<'a>(open: &'a super::NodeCompletion, dark: bool) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    let mut list = column![].spacing(1).padding(4);
    let start = open.picked.saturating_sub(7);
    for (i, item) in open.items.iter().enumerate().skip(start).take(8) {
        let picked = i == open.picked;
        let line = row![
            text(item.label.as_str()).size(12.5).font(se_theme::MONO),
            Space::new().width(Length::Fill),
            text(item.detail.as_str()).size(11.5).color(p.muted),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        list = list.push(
            button(line)
                .padding([2, 8])
                .width(Length::Fill)
                .on_press(Message::Plugin(PluginMsg::CompletionPick(i)))
                .style(
                    (se_theme::GhostButton {
                        dark,
                        active: picked,
                    })
                    .style(),
                ),
        );
    }
    container(list)
        .width(Length::Fill)
        .style(se_theme::card(dark))
        .into()
}

/// One character before a label, in the font of the icons.
fn glyph(icon: &Option<String>, color: iced::Color) -> Element<'static, Message> {
    // The marks of a state wear its colour: `●` good, `‖` to look at,
    // `⬤` wrong; `○` stays as the row's own.
    let dark = color.r + color.g + color.b > 1.5;
    let color = match icon.as_deref() {
        Some("●") => se_theme::pill_ink(dark, tone_of(Tone::Good)),
        Some("‖") => se_theme::pill_ink(dark, tone_of(Tone::Warn)),
        Some("⬤") => se_theme::error_color(dark),
        _ => color,
    };
    // A Lucide name (`file`, `folder-tree`), else a glyph of the Nerd Fonts.
    if let Some(lucide) = icon
        .as_deref()
        .filter(|i| i.chars().count() > 1)
        .and_then(|name| crate::popin::glyph(name, 14.0))
    {
        return container(lucide.color(color)).width(16).into();
    }
    match icon {
        Some(icon) => text(icon.clone())
            .font(iced_fonts::NERD_FONT)
            .size(13)
            .color(color)
            .width(16)
            .into(),
        None => Space::new().width(0).into(),
    }
}

/// The letter of a file's state (M, A, D…) in a small square of its tone.
fn status_square<'a>(dark: bool, letter: &str, tone: Tone) -> Element<'a, Message> {
    let tone = tone_of(tone);
    container(
        text(letter.to_string())
            .font(se_theme::MONO)
            .size(10.5)
            .color(se_theme::pill_ink(dark, tone)),
    )
    .width(16)
    .align_x(iced::alignment::Horizontal::Center)
    .style(move |theme: &iced::Theme| iced::widget::container::Style {
        border: iced::Border {
            radius: 3.0.into(),
            ..iced::Border::default()
        },
        ..se_theme::pill(dark, tone)(theme)
    })
    .into()
}

/// A small pill that tells a state.
fn pill<'a>(dark: bool, label: &str, tone: Tone) -> Element<'a, Message> {
    container(
        text(label.to_string())
            .size(11.5)
            .shaping(iced::widget::text::Shaping::Advanced),
    )
    .padding([3, 10])
    .style(se_theme::pill(dark, tone_of(tone)))
    .into()
}

pub(crate) fn tone_of(tone: Tone) -> se_theme::Tone {
    match tone {
        Tone::Quiet => se_theme::Tone::Quiet,
        Tone::Good => se_theme::Tone::Good,
        Tone::Warn => se_theme::Tone::Warn,
        Tone::Accent => se_theme::Tone::Accent,
        Tone::Info => se_theme::Tone::Info,
        Tone::Danger => se_theme::Tone::Danger,
        Tone::Violet => se_theme::Tone::Violet,
    }
}

/// A note across the panel: a warning in amber, a success in green, the
/// rest as information.
fn notice<'a>(dark: bool, label: &str, tone: Tone) -> Element<'a, Message> {
    // A warning in amber, what went well in green with a check, the rest
    // as information.
    let (ink, picto) = match tone {
        Tone::Warn => (
            se_theme::pill_ink(dark, se_theme::Tone::Warn),
            "triangle-alert",
        ),
        Tone::Good => (se_theme::pill_ink(dark, se_theme::Tone::Good), "check"),
        _ => (se_theme::secondary(dark), "info"),
    };
    let mut line = row![].spacing(10).align_y(Alignment::Center);
    if let Some(mark) = crate::popin::glyph(picto, 15.0) {
        line = line.push(mark.color(ink));
    }
    line = line.push(
        text(label.to_string())
            .size(12.5)
            .color(se_theme::palette(dark).text)
            .shaping(iced::widget::text::Shaping::Advanced)
            .width(Length::Fill),
    );
    container(line)
        .padding([10, 14])
        .width(Length::Fill)
        .style(se_theme::notice(dark, tone_of(tone)))
        .into()
}

/// A card to choose, with a round mark: the item in bold, what it does under.
fn radio_card<'a>(item: &'a Item, selected: bool, dark: bool, on: Message) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    let mark = container(container(Space::new().width(8).height(8)).style(
        move |_: &iced::Theme| container::Style {
            background: selected.then_some(iced::Background::Color(p.accent)),
            border: iced::Border {
                radius: 4.0.into(),
                ..iced::Border::default()
            },
            ..container::Style::default()
        },
    ))
    .padding(3)
    .style(move |_: &iced::Theme| container::Style {
        border: iced::Border {
            color: if selected { p.accent } else { p.muted },
            width: 1.5,
            radius: 8.0.into(),
        },
        ..container::Style::default()
    });
    let mut words = column![text(item.label.as_str())
        .size(13)
        .font(se_theme::UI_SEMIBOLD)
        .color(p.text)]
    .spacing(2)
    .width(Length::Fill);
    if let Some(detail) = &item.detail {
        words = words.push(
            text(detail.as_str())
                .size(12)
                .color(se_theme::muted_strong(dark)),
        );
    }
    se_theme::in_popin(|| {
        button(row![mark, words].spacing(10))
            .padding([10, 12])
            .width(Length::FillPortion(1))
            .on_press(on)
            .style((se_theme::RadioCard { dark, selected }).style())
    })
    .into()
}

fn list_row<'a>(item: &'a Item, selected: bool, dark: bool, on: Message) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    let mut line = row![
        glyph(&item.icon, p.muted),
        text(item.label.as_str()).size(13).color(if item.dim {
            se_theme::muted_strong(dark).scale_alpha(0.6)
        } else {
            p.text
        })
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    if let Some(detail) = &item.detail {
        line = line.push(text(detail.as_str()).size(11.5).color(p.muted));
    }
    // A second line under the label (a stash: its branch and when).
    let line: iced::widget::Row<'a, Message> = match &item.note {
        Some(note) => row![column![
            line,
            row![
                Space::new().width(if item.icon.is_some() { 22 } else { 0 }),
                text(note.as_str())
                    .size(11.5)
                    .color(p.muted)
                    .wrapping(iced::widget::text::Wrapping::None),
            ],
        ]
        .spacing(1)]
        .align_y(Alignment::Center),
        None => line,
    };
    let mut line = line;
    if let Some(badge) = &item.badge {
        // A file's letter in its square; any other badge, a pill.
        let mark = if badge.text.chars().count() == 1
            && badge.text.chars().all(|c| c.is_ascii_uppercase())
        {
            status_square(dark, &badge.text, badge.tone)
        } else {
            pill(dark, &badge.text, badge.tone)
        };
        line = line.push(Space::new().width(Length::Fill)).push(mark);
    }
    button(line)
        .padding([4, 8])
        .width(Length::Fill)
        .on_press(on)
        .style((se_theme::SidebarRow { dark, selected }).style())
        .into()
}

/// A node of a footer: a text button is the button of a popin (Cancel with a
/// hairline, the main action in the accent, a loss in red); the rest as usual.
fn footer_node<'a>(
    plugins: &'a Plugins,
    key: &PanelKey,
    node: &'a Node,
    dark: bool,
) -> Element<'a, Message> {
    use crate::popin::{action, Action};
    match node {
        Node::Button {
            label,
            action: act,
            style,
            enabled,
            icon: None,
            ..
        } => action(
            dark,
            label.clone(),
            enabled.then(|| ui(key, act, None)),
            match style {
                ButtonStyle::Primary => Action::Primary,
                ButtonStyle::Accent => Action::Tonal,
                ButtonStyle::Danger => Action::Danger,
                _ => Action::Cancel,
            },
        ),
        other => draw(plugins, key, other, dark, 1),
    }
}

/// A strip of tabs: the open one lit, with a line of the accent under it.
pub fn tab_strip<'a>(
    key: &PanelKey,
    id: &str,
    items: &'a [Item],
    selected: Option<&str>,
    dark: bool,
) -> Element<'a, Message> {
    row(items.iter().map(|item| {
        let open = selected == Some(item.id.as_str());
        column![
            button(
                text(item.label.as_str())
                    .size(13)
                    .font(se_theme::UI_MEDIUM)
                    .shaping(iced::widget::text::Shaping::Advanced)
                    .wrapping(iced::widget::text::Wrapping::None)
            )
            .padding([9, 12])
            .on_press(ui(key, id, Some(json!(item.id))))
            .style(se_theme::PopinTab { dark, open }.style()),
            container(Space::new().height(2))
                .width(Length::Fill)
                .style(se_theme::popin_tab_line(dark, open)),
        ]
        // As wide as its label (the line under it too), not a share of the
        // strip: a long label is not cut onto two lines.
        .width(Length::Shrink)
        .into()
    }))
    .spacing(2)
    .into()
}

/// A tile of a choice: its picto above its label.
fn tile<'a>(item: &'a Item, on: bool, dark: bool, msg: Message) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    let mut face = column![].spacing(6).align_x(Alignment::Center);
    if let Some(picto) = item
        .icon
        .as_deref()
        .and_then(|i| crate::popin::glyph(i, 20.0))
    {
        face = face.push(picto.color(if on { p.accent } else { p.muted }));
    }
    face = face.push(
        text(item.label.as_str())
            .size(12)
            .font(se_theme::UI_MEDIUM)
            .shaping(iced::widget::text::Shaping::Advanced),
    );
    button(
        container(face)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fill)
    .height(64)
    .padding(0)
    .on_press(msg)
    .style(se_theme::Tile { dark, on }.style())
    .into()
}

/// The bar of a footer: what is secondary at the left, the actions at the
/// right.
pub fn footer_bar<'a>(
    plugins: &'a Plugins,
    key: &PanelKey,
    start: &'a [Node],
    end: &'a [Node],
    dark: bool,
) -> Element<'a, Message> {
    let draw_all = |nodes: &'a [Node]| {
        row(nodes.iter().map(|n| footer_node(plugins, key, n, dark)))
            .spacing(8)
            .align_y(Alignment::Center)
    };
    container(
        row![
            draw_all(start),
            Space::new().width(Length::Fill),
            draw_all(end)
        ]
        .align_y(Alignment::Center),
    )
    .height(56)
    .padding([0, 20])
    .align_y(Alignment::Center)
    .into()
}

/// The rows of a tree that show: the children of the open ones, with
/// their depth.
/// The rows of a tree as they are shown, with their depth and the color
/// they are drawn on (theirs, or that of a row above them).
fn flatten<'a>(
    items: &'a [TreeItem],
    level: usize,
    tint: Option<[u8; 3]>,
    out: &mut Vec<(&'a TreeItem, usize, Option<[u8; 3]>)>,
) {
    for item in items {
        let tint = item.tint.or(tint);
        out.push((item, level, tint));
        if item.expanded && level < MAX_DEPTH {
            flatten(&item.children, level + 1, tint, out);
        }
    }
}

/// The size of the text of an editor of a panel, and so the height of its
/// lines, the width of its characters (monospace) and its padding.
const EDITOR_SIZE: f32 = 12.5;
pub(crate) const EDITOR_LINE: f32 = EDITOR_SIZE * 1.3;
const EDITOR_CHAR: f32 = EDITOR_SIZE * 0.6;
pub(crate) const EDITOR_PAD: f32 = 8.0;
/// Above and under the text of an editor of one line (as in a field).
const LINE_PAD: f32 = 6.0;

/// The span of lines (both ends in) to frame: the one the cursor is in,
/// else the next one, else the last (what a Run would run).
fn framed_region(regions: &[[usize; 2]], line: usize) -> Option<(usize, usize)> {
    let spans: Vec<(usize, usize)> = regions.iter().map(|&[a, b]| (a.min(b), a.max(b))).collect();
    spans
        .iter()
        .find(|&&(first, last)| (first..=last).contains(&line))
        .or_else(|| spans.iter().find(|&&(first, _)| first > line))
        .or_else(|| spans.last())
        .copied()
}

/// How a button of a plugin looks, lit or not.
/// Whether `key` is drawn in a dialog: on its raised card, whose colour is
/// that of the frame of a button.
fn on_card(plugins: &Plugins, key: &PanelKey) -> bool {
    plugins.dialogs.iter().any(|(k, _)| k == key)
}

/// The look of a button; on a dialog's card, its frame is marked more (the
/// usual one has the card's colour, and would not be seen).
fn button_look(
    style: ButtonStyle,
    dark: bool,
    lit: bool,
    card: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |theme: &iced::Theme, status| {
        let mut look = plain_look(style, dark, lit)(theme, status);
        let framed = matches!(style, ButtonStyle::Outline | ButtonStyle::Danger) && !lit;
        if card && framed && status == iced::widget::button::Status::Active {
            look.border.color = se_theme::palette(dark).border_strong;
        }
        look
    }
}

fn plain_look(
    style: ButtonStyle,
    dark: bool,
    lit: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |theme: &iced::Theme, status| match style {
        ButtonStyle::Primary => (se_theme::Primary { dark }).style()(theme, status),
        ButtonStyle::Accent => (se_theme::Tonal { dark }).style()(theme, status),
        ButtonStyle::Outline if lit => (se_theme::Tonal { dark }).style()(theme, status),
        ButtonStyle::Outline => (se_theme::Outline { dark }).style()(theme, status),
        ButtonStyle::Ghost => (se_theme::GhostButton { dark, active: lit }).style()(theme, status),
        ButtonStyle::Danger => {
            let mut look = (se_theme::Outline { dark }).style()(theme, status);
            look.text_color = se_theme::error_color(dark);
            look
        }
    }
}

/// A half of a split button: no frame of its own (the pill around has it),
/// only a veil when the pointer is on it.
fn inside_look(
    style: ButtonStyle,
    dark: bool,
    lit: bool,
    card: bool,
    theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    let base = button_look(style, dark, lit, card)(theme, iced::widget::button::Status::Active);
    let mut look = iced::widget::button::Style {
        text_color: base.text_color,
        border: iced::Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        ..Default::default()
    };
    if matches!(
        status,
        iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
    ) {
        look.background = Some(iced::Background::Color(base.text_color.scale_alpha(0.14)));
    }
    look
}

/// Which button's menu is open: its label and action, and what its menu
/// does (two arrows named alike, one per line, are two buttons).
fn dropdown_id(label: &str, action: &str, menu: &[ardoise_plugin::ui::MenuItem]) -> String {
    let mut id = format!("{label}|{action}");
    if let Some(first) = menu.first() {
        id.push('|');
        id.push_str(&first.action);
    }
    id
}

/// A button with a count on it, drawn lit, or with a menu (opened by the
/// button itself when it has no action, else by an arrow beside it).
#[allow(clippy::too_many_arguments)]
fn rich_button<'a>(
    plugins: &'a Plugins,
    key: &PanelKey,
    _node: &'a Node,
    label: &'a str,
    action: &'a str,
    style: ButtonStyle,
    enabled: bool,
    icon: &'a Option<String>,
    tooltip: &'a Option<String>,
    show_label: bool,
    badge: &'a Option<ardoise_plugin::ui::Badge>,
    active: bool,
    menu: &'a [ardoise_plugin::ui::MenuItem],
    dark: bool,
) -> Element<'a, Message> {
    let id = dropdown_id(label, action, menu);
    let open = plugins
        .dropdown
        .as_ref()
        .is_some_and(|(k, b)| k == key && *b == id);
    let toggle = Message::Plugin(PluginMsg::Dropdown(Some((
        key.0.clone(),
        key.1.clone(),
        id.clone(),
    ))));
    let picto = icon
        .as_deref()
        .and_then(|name| crate::popin::glyph(name, 16.0));
    let has_picto = picto.is_some();
    let mut inside = row![].spacing(6).align_y(Alignment::Center);
    if let Some(picto) = picto {
        inside = inside.push(picto);
    }
    if show_label || !has_picto {
        inside = inside.push(text(label).size(12.5));
    }
    // A picto alone wears its badge on its corner; a label, beside it.
    let corner = has_picto && !show_label;
    if let Some(badge) = badge.as_ref().filter(|_| !corner) {
        inside = inside.push(pill(dark, &badge.text, badge.tone));
    }
    let whole_menu = action.is_empty() && !menu.is_empty();
    // A picto alone opens its menu without a chevron (the design's "More").
    if whole_menu && !corner {
        if let Some(chevron) = crate::popin::glyph("chevron-down", 12.0) {
            inside = inside.push(chevron);
        }
    }
    let press = if !enabled {
        None
    } else if whole_menu {
        Some(toggle.clone())
    } else {
        Some(ui(key, action, None))
    };
    let padding = if has_picto && !show_label {
        [5, 8]
    } else {
        [5, 12]
    };
    // Beside an arrow, the button is joined to it: no round corners there.
    let split = !menu.is_empty() && !whole_menu;
    let card = on_card(plugins, key);
    let main: Element<'a, Message> = button(inside)
        .padding(padding)
        .on_press_maybe(press)
        .style(move |theme: &iced::Theme, status| {
            if split {
                return inside_look(style, dark, active, card, theme, status);
            }
            button_look(style, dark, active, card)(theme, status)
        })
        .into();
    let tip = tooltip.as_deref().unwrap_or(label).to_string();
    let main = se_theme::with_tip(dark, main, tip);
    let main: Element<'a, Message> = match badge.as_ref().filter(|_| corner) {
        Some(badge) => iced::widget::stack![
            container(main).padding(iced::Padding {
                top: 8.0,
                right: 8.0,
                bottom: 0.0,
                left: 0.0
            }),
            container(
                container(
                    text(badge.text.clone())
                        .size(10.5)
                        .wrapping(iced::widget::text::Wrapping::None)
                )
                .padding([0, 4])
                .style(se_theme::corner_badge(dark, tone_of(badge.tone)))
            )
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right),
        ]
        .into(),
        None => main,
    };
    if menu.is_empty() {
        return main;
    }
    // A split button: the arrow beside opens the menu (seen there; a right
    // click alone would not be found).
    let under: Element<'a, Message> = if whole_menu {
        main
    } else {
        // Centred in the height of the button, and a little bolder.
        let arrow = button(
            container(
                crate::popin::glyph("chevron-down", 15.0)
                    .map_or_else(|| Element::from(text("▾").size(13)), Element::from),
            )
            .center_y(Length::Fill),
        )
        .padding([5, 8])
        .height(Length::Fill)
        .on_press_maybe(enabled.then(|| toggle.clone()))
        .style(move |theme: &iced::Theme, status| {
            inside_look(style, dark, active, card, theme, status)
        });
        // One pill, the look of the button, with two places to press.
        container(row![main, arrow].height(Length::Shrink))
            .style(move |theme: &iced::Theme| {
                let base = button_look(style, dark, active, card)(
                    theme,
                    iced::widget::button::Status::Active,
                );
                iced::widget::container::Style {
                    background: base.background,
                    border: base.border,
                    ..Default::default()
                }
            })
            .into()
    };
    let list = menu_card(key, menu, None, dark);
    // Anchored: in a window of a plugin too, the menu is under its button.
    super::anchored::anchored(
        iced_aw::DropDown::new(under, list, open)
            .width(Length::Fixed(280.0))
            .on_dismiss(Message::Plugin(PluginMsg::Dropdown(None)))
            // Under the button (BottomStart of iced_aw opens at its left,
            // over what is beside it).
            .alignment(iced_aw::drop_down::Alignment::Bottom),
        plugins.window,
    )
}

/// A menu of a plugin: its items with their pictos, the lines between
/// groups, what cannot be undone in red. `value` goes with each action (the
/// row it is the menu of).
pub(super) fn menu_card(
    key: &PanelKey,
    entries: &[ardoise_plugin::ui::MenuItem],
    value: Option<Value>,
    dark: bool,
) -> Element<'static, Message> {
    menu_entries(entries, (280.0, 440.0), dark, |action| {
        ui(key, action, value.clone())
    })
}

/// The items of a context menu, each its picto (or its room), its label, in
/// red when it cannot be undone, and its key; a line between groups. `on`
/// is the message of an item, from its action; past `height`, it scrolls.
pub(super) fn menu_entries(
    entries: &[ardoise_plugin::ui::MenuItem],
    (width, height): (f32, f32),
    dark: bool,
    on: impl Fn(&str) -> Message,
) -> Element<'static, Message> {
    let p = se_theme::palette(dark);
    let mut list = column![].spacing(1).padding(6).width(Length::Fixed(width));
    for entry in entries {
        if entry.separator {
            list = list.push(crate::menu_bar::separator(dark));
            continue;
        }
        let ink = if !entry.enabled {
            se_theme::muted_text(dark)
        } else if entry.danger {
            se_theme::error_color(dark)
        } else {
            p.text
        };
        let picto: Element<'static, Message> = match entry
            .icon
            .as_deref()
            .and_then(|name| crate::popin::glyph(name, 14.0))
        {
            Some(g) => container(g.color(if entry.danger { ink } else { p.muted }))
                .width(18)
                .into(),
            None => Space::new().width(18).into(),
        };
        let mut line = row![
            picto,
            text(entry.label.clone())
                .size(13)
                .color(ink)
                .shaping(iced::widget::text::Shaping::Advanced),
            Space::new().width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        if let Some(k) = &entry.key {
            line = line.push(text(k.clone()).size(11.5).color(se_theme::muted_text(dark)));
        }
        let item = button(line)
            .padding([6, 10])
            .width(Length::Fill)
            .on_press_maybe(entry.enabled.then(|| on(&entry.action)))
            .style(
                (se_theme::MenuItem {
                    dark,
                    radius: se_theme::R_SM,
                    highlighted: false,
                })
                .style(),
            );
        list = list.push(item);
    }
    container(
        scrollable(list)
            .height(Length::Shrink)
            .style(se_theme::Scrollbar { dark }.style()),
    )
    .max_height(height)
    .style(se_theme::card(dark))
    .into()
}

/// The box of a row of a tree: on, off or partly.
fn check_box<'a>(
    check: ardoise_plugin::ui::Check,
    dark: bool,
    on_press: Message,
) -> Element<'a, Message> {
    use ardoise_plugin::ui::Check;
    let p = se_theme::palette(dark);
    let (fill, mark) = match check {
        Check::On => (Some(p.accent), Some("check")),
        Check::Mixed => (Some(p.accent), Some("minus")),
        Check::Off => (None, None),
    };
    let ink = p.accent_ink;
    let inside: Element<'a, Message> = match mark.and_then(|m| crate::popin::glyph(m, 11.0)) {
        Some(g) => g.color(ink).into(),
        None => Space::new().into(),
    };
    let border = if fill.is_some() {
        p.accent
    } else {
        p.border_strong
    };
    button(
        container(inside)
            .width(14)
            .height(14)
            .center_x(14)
            .center_y(14)
            .style(move |_: &iced::Theme| container::Style {
                background: fill.map(iced::Background::Color),
                border: iced::Border {
                    color: border,
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .padding([2, 3])
    .on_press(on_press)
    .style(
        (se_theme::GhostButton {
            dark,
            active: false,
        })
        .style(),
    )
    .into()
}

fn tree_row<'a>(
    key: &PanelKey,
    tree: &str,
    item: &'a TreeItem,
    level: usize,
    dark: bool,
) -> Element<'a, Message> {
    let p = se_theme::palette(dark);
    let opens = item.expandable || !item.children.is_empty();
    let chevron: Element<Message> = if opens {
        button(
            text(if item.expanded {
                "\u{eab4}"
            } else {
                "\u{eab6}"
            })
            .font(iced_fonts::NERD_FONT)
            .size(11)
            .color(p.muted),
        )
        .padding([2, 2])
        .on_press(ui(
            key,
            tree,
            Some(json!({"item": item.id, "kind": "toggle"})),
        ))
        .style(
            (se_theme::GhostButton {
                dark,
                active: false,
            })
            .style(),
        )
        .into()
    } else {
        Space::new().width(15).into()
    };
    let name = text(item.label.as_str()).size(13);
    let name = if item.strong {
        name.font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..se_theme::UI
        })
    } else {
        name
    };
    let mut label = row![glyph(&item.icon, p.muted), name]
        .spacing(6)
        .align_y(Alignment::Center);
    if let Some(detail) = &item.detail {
        label = label.push(text(detail.as_str()).size(11.5).color(p.muted));
    }
    // A heading row: its count as a pill beside the label.
    if let Some(status) = item.status.as_ref().filter(|_| item.strong) {
        label = label.push(pill(dark, &status.text, status.tone));
    }
    // The letter of its state, at the right (M, A, D…); a longer state
    // (↑65 ↓4) is a pill beside the label, as the design.
    if let Some(status) = item.status.as_ref().filter(|_| !item.strong) {
        label = if status.text.chars().count() == 1 {
            label
                .push(Space::new().width(Length::Fill))
                .push(status_square(dark, &status.text, status.tone))
        } else {
            label.push(pill(dark, &status.text, status.tone))
        };
    }
    // Its badge, at the right edge whatever its length.
    if let Some(badge) = &item.badge {
        label =
            label
                .push(Space::new().width(Length::Fill))
                .push(pill(dark, &badge.text, badge.tone));
    }
    let mut line = row![
        Space::new().width(level.min(MAX_DEPTH) as f32 * 14.0),
        chevron,
    ]
    .align_y(Alignment::Center);
    if let Some(check) = item.check {
        line = line.push(check_box(
            check,
            dark,
            ui(key, tree, Some(json!({"item": item.id, "kind": "check"}))),
        ));
    }
    let line = line.push(
        button(label)
            .padding([3, 6])
            .width(Length::Fill)
            .on_press(ui(
                key,
                tree,
                Some(json!({"item": item.id, "kind": "click"})),
            ))
            .style(
                (se_theme::SidebarRow {
                    dark,
                    selected: item.selected,
                })
                .style(),
            ),
    );
    // Its small buttons, at the right: a picto, its label as a tooltip.
    let mut line = line;
    for tool in &item.tools {
        let picto = tool
            .icon
            .as_deref()
            .and_then(|name| crate::popin::glyph(name, 14.0))
            .map_or_else(
                || Element::from(text(tool.label.clone()).size(12)),
                |g| {
                    Element::from(g.color(if tool.danger {
                        se_theme::error_color(dark)
                    } else {
                        p.muted
                    }))
                },
            );
        let b = button(picto)
            .padding([3, 5])
            .on_press_maybe(
                tool.enabled
                    .then(|| ui(key, &tool.action, Some(json!({"item": item.id})))),
            )
            .style(
                (se_theme::GhostButton {
                    dark,
                    active: false,
                })
                .style(),
            );
        line = line.push(iced::widget::tooltip(
            b,
            container(text(tool.label.clone()).size(12))
                .padding([3, 8])
                .style(se_theme::tooltip(dark)),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    if item.menu.is_empty() {
        return line.into();
    }
    // Its context menu: an item picked sends its action with the row.
    let (k, items, id) = (key.clone(), item.menu.clone(), item.id.clone());
    crate::pointer_area::context_menu(line, move || {
        menu_card(&k, &items, Some(json!({"item": id})), dark)
    })
}

/// What a choice offers: its options, then `more`, each once; the one
/// chosen stays listed even when it is none of them (a font removed since).
fn offered(options: &[String], more: &[String], selected: Option<&str>) -> Vec<String> {
    let mut all = options.to_vec();
    all.extend(
        more.iter()
            .filter(|entry| !options.contains(entry))
            .cloned(),
    );
    if let Some(chosen) = selected {
        if !more.is_empty() && !all.iter().any(|entry| entry == chosen) {
            all.push(chosen.to_string());
        }
    }
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn two_arrows_named_alike_open_their_own_menu() {
        use ardoise_plugin::ui::MenuItem;
        let first = [MenuItem::new("INTEGER", "type:0:int")];
        let second = [MenuItem::new("INTEGER", "type:1:int")];
        assert_ne!(
            super::dropdown_id("Types", "", &first),
            super::dropdown_id("Types", "", &second)
        );
        assert_eq!(super::dropdown_id("More", "", &[]), "More|");
    }

    #[test]
    fn a_dialog_with_something_to_set_is_a_form_a_question_is_narrow() {
        use ardoise_plugin::ui::{button, checkbox, column, footer, select, text};
        let form = |node| super::has_form(&node, 0);
        // A question: text and the buttons of its footer.
        assert!(!form(column([
            text("Empty the table?"),
            footer([], [button("Empty", "empty")]),
        ])));
        // A file to pick (Import), boxes (Backup), a choice (Compare): forms,
        // the width of the dialogs with fields.
        assert!(form(column([button("Choose a file…", "pick")])));
        assert!(form(column([checkbox("data", "Data only", false)])));
        assert!(form(column([select(
            "to",
            vec!["a".to_string()],
            None::<String>
        )])));
    }

    #[test]
    fn a_note_just_before_the_footer_of_a_window_is_kept_out_of_its_body() {
        use ardoise_plugin::ui::{column, footer, input, notice, text, Tone};
        let plugins = crate::plugins::Plugins::default();
        let key = ("p".to_string(), "window".to_string());
        let parts = |node| {
            let parts = super::dialog_parts(&plugins, &key, &node, true);
            (parts.status.is_some(), parts.footer.is_some())
        };
        let said = notice("Connection succeeded", Tone::Good);
        // Before the footer: above it, out of the scroll.
        assert_eq!(
            parts(column([input("a", "", ""), said.clone(), footer([], [])])),
            (true, true)
        );
        // Elsewhere, or without a footer, it is part of the body.
        assert_eq!(
            parts(column([said.clone(), input("a", "", ""), footer([], [])])),
            (false, true)
        );
        assert_eq!(parts(column([input("a", "", ""), said])), (false, false));
        assert_eq!(
            parts(column([text("no note"), footer([], [])])),
            (false, true)
        );
    }

    #[test]
    fn a_menu_has_lines_between_its_groups_and_its_items_send_their_action() {
        use ardoise_plugin::ui::MenuItem;
        let items = [
            MenuItem::new("Copy", "menu:copy").icon("copy"),
            MenuItem::separator(),
            MenuItem::new("Mettre NULL", "menu:null"),
            MenuItem::new("Off", "menu:off").enabled(false),
            MenuItem::separator(),
            MenuItem::new("Delete", "menu:delete")
                .icon("trash-2")
                .danger(),
        ];
        let sent = |label: &str| {
            let menu = super::menu_entries(&items, (260.0, 680.0), true, |action| {
                super::ui(&("p".into(), "panel".into()), action, None)
            });
            let mut ui = iced_test::Simulator::new(menu);
            ui.click(label).expect(label);
            ui.into_messages()
                .map(|m| format!("{m:?}"))
                .collect::<Vec<_>>()
        };
        assert!(sent("Delete")[0].contains("\"menu:delete\""));
        assert!(sent("Mettre NULL")[0].contains("\"menu:null\""));
        // What is off sends nothing.
        assert!(sent("Off").is_empty());
    }

    #[test]
    fn a_choice_of_font_lists_the_installed_ones_after_its_own_options() {
        let list = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let own = list(&["Default"]);
        let installed = list(&["Fira Code", "JetBrains Mono"]);
        assert_eq!(
            super::offered(&own, &installed, Some("Fira Code")),
            list(&["Default", "Fira Code", "JetBrains Mono"])
        );
        assert_eq!(
            super::offered(&own, &installed, Some("Gone Mono")),
            list(&["Default", "Fira Code", "JetBrains Mono", "Gone Mono"])
        );
        // An ordinary choice keeps its options.
        assert_eq!(super::offered(&own, &[], Some("other")), own);
    }

    use super::*;
    use ardoise_plugin::ui::tree_item;

    #[test]
    fn what_is_drawn_over_an_editor_leaves_it_where_it_was_among_the_widgets() {
        // The widget that has the focus is found again by its place: the
        // frame of a statement must not move the editor being typed in.
        let path_to_the_editor = |extra: serde_json::Value| {
            let mut node = serde_json::json!({"type": "editor", "id": "sql", "value": "select 1"});
            node.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let node: Node = serde_json::from_value(node).unwrap();
            let mut plugins = Plugins::default();
            let key: PanelKey = ("acme".into(), "panel".into());
            plugins.set_view(key.clone(), node);
            let element = view(&plugins, &key, &plugins.views[&key], true);
            let mut tree = &iced::advanced::widget::Tree::new(element.as_widget());
            let mut path = vec![tree.tag];
            while let Some(child) = tree.children.first() {
                path.push(child.tag);
                tree = child;
            }
            path
        };
        let bare = path_to_the_editor(serde_json::json!({}));
        assert_eq!(
            path_to_the_editor(serde_json::json!({"regions": [[0, 0]]})),
            bare
        );
        assert_eq!(
            path_to_the_editor(serde_json::json!({"mark": {"line": 0, "column": 0, "len": 3}})),
            bare
        );
    }

    #[test]
    fn only_the_open_rows_of_a_tree_show() {
        let items = vec![
            tree_item("a", "A")
                .expanded(true)
                .children([tree_item("a/1", "1"), tree_item("a/2", "2")]),
            tree_item("b", "B").children([tree_item("b/1", "1")]),
        ];
        let mut rows = Vec::new();
        flatten(&items, 0, None, &mut rows);
        let shown: Vec<(&str, usize)> = rows.iter().map(|(i, l, _)| (i.id.as_str(), *l)).collect();
        assert_eq!(shown, vec![("a", 0), ("a/1", 1), ("a/2", 1), ("b", 0)]);
        // A color: the row and those under it.
        let items = vec![
            tree_item("a", "A")
                .tint([200, 0, 0])
                .expanded(true)
                .children([tree_item("a/1", "1")]),
            tree_item("b", "B"),
        ];
        let mut rows = Vec::new();
        flatten(&items, 0, None, &mut rows);
        let tints: Vec<_> = rows.iter().map(|(_, _, t)| *t).collect();
        assert_eq!(tints, vec![Some([200, 0, 0]), Some([200, 0, 0]), None]);
    }

    fn size_of(node: &Node, dark: bool) -> iced::Size<Length> {
        let plugins = Plugins::default();
        let key: PanelKey = ("acme".into(), "panel".into());
        let size = view(&plugins, &key, node, dark).as_widget().size();
        size
    }

    #[test]
    fn a_button_with_a_picto_is_a_square_and_without_one_is_the_text_button() {
        use ardoise_plugin::ui::button;
        for dark in [true, false] {
            let picto = size_of(
                &button("Add", "add")
                    .icon("plus")
                    .button_style(ButtonStyle::Ghost),
                dark,
            );
            assert_eq!(picto.width, Length::Fixed(crate::popin::ICON_BUTTON));
            assert_eq!(picto.height, Length::Fixed(crate::popin::ICON_BUTTON));
            let plain = size_of(&button("Add", "add"), dark);
            assert_eq!(plain.width, Length::Shrink);
            // An icon nobody knows: the plain button, the label stays.
            let unknown = size_of(&button("Add", "add").icon("no-such-icon"), dark);
            assert_eq!(unknown.width, Length::Shrink);
        }
    }

    #[test]
    fn a_button_with_a_picto_and_its_label_is_not_a_square() {
        use ardoise_plugin::ui::button;
        let node = button("Add a column", "add")
            .icon("plus")
            .with_label()
            .button_style(ButtonStyle::Ghost);
        assert_eq!(size_of(&node, true).width, Length::Shrink);
    }

    #[test]
    fn a_picto_button_takes_the_style_it_was_asked() {
        use ardoise_plugin::ui::button;
        for style in [
            ButtonStyle::Primary,
            ButtonStyle::Outline,
            ButtonStyle::Ghost,
            ButtonStyle::Danger,
        ] {
            let node = button("Delete", "del").icon("trash-2").button_style(style);
            let side = size_of(&node, true);
            let want = if style == ButtonStyle::Outline {
                crate::popin::ICON_BUTTON_FOOTER
            } else {
                crate::popin::ICON_BUTTON
            };
            assert_eq!(side.width, Length::Fixed(want));
        }
    }

    #[test]
    fn the_region_of_the_cursor_is_framed() {
        let regions = [[0, 1], [3, 3], [6, 4]];
        assert_eq!(framed_region(&regions, 0), Some((0, 1)));
        assert_eq!(framed_region(&regions, 1), Some((0, 1)));
        assert_eq!(
            framed_region(&regions, 2),
            Some((3, 3)),
            "between: the next"
        );
        assert_eq!(framed_region(&regions, 9), Some((4, 6)), "after: the last");
        assert_eq!(framed_region(&regions, 3), Some((3, 3)));
        assert_eq!(
            framed_region(&regions, 5),
            Some((4, 6)),
            "ends in any order"
        );
        assert_eq!(framed_region(&[], 0), None);
    }
}
