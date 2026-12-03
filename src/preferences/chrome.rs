//! What surrounds the pages of the Preferences: the footer with Cancel,
//! Apply and Close, the Reset of a page, and the dot that marks what waits.

use iced::widget::{button, container, row, stack, text, tooltip, Space};
use iced::{Alignment, Element, Length};

use super::{PreferencesMessage, PrefsPage};
use crate::app::Message;
use crate::popin::{self, Action};
use crate::theme;

/// The footer: what waits at the left, Cancel, Apply and Close at the right.
/// Cancel and Apply are dimmed while nothing waits.
pub fn footer(
    dark: bool,
    pending: usize,
    notice: Option<&(String, bool)>,
) -> Element<'static, Message> {
    let waiting = pending > 0;
    let said: Element<Message> = if let Some((words, error)) = notice {
        // What the editor just said, in the window it concerns.
        let tone = if *error {
            theme::Tone::Warn
        } else {
            theme::Tone::Good
        };
        let ink = theme::pill_ink(dark, tone);
        text(words.clone()).size(12).color(ink).into()
    } else if waiting {
        let words = if pending == 1 {
            t!("prefs.pending_one").to_string()
        } else {
            t!("prefs.pending_many", n = pending).to_string()
        };
        row![
            container(dot(dark)).padding([0, 4]),
            text(words).size(12).color(theme::muted_strong(dark)),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        // Nothing waits: a check and a word, in the green of the good.
        let ink = theme::pill_ink(dark, theme::Tone::Good);
        let mut line = row![].spacing(8).align_y(Alignment::Center);
        if let Some(mark) = popin::glyph("check", 14.0) {
            line = line.push(mark.color(ink));
        }
        line.push(
            text(t!("prefs.all_applied").to_string())
                .size(12)
                .color(ink),
        )
        .into()
    };
    // Carry the preferences to a file, or bring them from one.
    let carry = |label: String, message: Message| -> Element<'static, Message> {
        iced::widget::button(text(label).size(12))
            .padding([5, 10])
            .on_press(message)
            .style(theme::Outline { dark }.style())
            .into()
    };
    popin::footer(
        dark,
        vec![
            carry(t!("prefs.export").to_string(), Message::PrefsExport),
            carry(t!("prefs.import").to_string(), Message::PrefsImport),
            said,
        ],
        vec![
            popin::action(
                dark,
                t!("prefs.cancel").to_string(),
                waiting.then_some(Message::PrefsCancel),
                Action::Cancel,
            ),
            popin::action(
                dark,
                t!("prefs.apply").to_string(),
                waiting.then_some(Message::PrefsApply),
                Action::Tonal,
            ),
            popin::action(
                dark,
                t!("popin.close").to_string(),
                Some(Message::TogglePreferences),
                Action::Primary,
            ),
        ],
    )
}

/// The small round dot of the accent.
pub fn dot(dark: bool) -> Element<'static, Message> {
    let accent = theme::palette(dark).accent;
    container(Space::new().width(6).height(6))
        .style(move |_: &iced::Theme| container::Style {
            background: Some(iced::Background::Color(accent)),
            border: iced::Border {
                radius: 3.0.into(),
                ..iced::Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// `row` with the dot of a change waiting, in its left margin.
pub fn marked<'a>(row: Element<'a, Message>, dark: bool, waiting: bool) -> Element<'a, Message> {
    if !waiting {
        return row;
    }
    stack![
        row,
        container(dot(dark))
            .height(Length::Fill)
            .padding(iced::Padding {
                left: 5.0,
                ..iced::Padding::ZERO
            })
            .align_y(Alignment::Center),
    ]
    .into()
}

/// “Reset” at the top of a page: its settings go back to the defaults, in
/// the draft.
pub fn reset_button(dark: bool, page: PrefsPage) -> Element<'static, Message> {
    let label = t!("prefs.reset").to_string();
    let mut content = row![].spacing(6).align_y(Alignment::Center);
    if let Some(glyph) = popin::glyph("rotate-ccw", 14.0) {
        content = content.push(glyph.color(theme::muted_strong(dark)));
    }
    content = content.push(text(label).size(12.5).color(theme::muted_strong(dark)));
    let b = button(content)
        .padding([6, 10])
        .on_press(Message::Preferences(PreferencesMessage::ResetPage(page)))
        .style(
            theme::GhostButton {
                dark,
                active: false,
            }
            .style(),
        );
    tooltip(
        b,
        container(text(t!("prefs.reset_tip").to_string()).size(12))
            .padding([6, 10])
            .max_width(260)
            .style(theme::tooltip(dark)),
        tooltip::Position::Bottom,
    )
    .gap(6)
    .delay(std::time::Duration::from_millis(400))
    .into()
}
