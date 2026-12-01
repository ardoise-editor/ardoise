//! What stands at the top of the editor and over it: the banner of an error
//! or of an offer, the card to go to a line, and the name and folder of the
//! file, which can be selected and copied.

use iced::widget::{button, container, row, stack, text, text_input, Space};
use iced::{Alignment, Color, Element, Length};

use super::*;

/// The amber of what asks for attention without being an error.
const ATTENTION: Color = Color::from_rgb(0.90, 0.65, 0.23);

fn tinted(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// A text one can select and copy, as wide as it is: a field that nothing
/// types in, laid over the same text unseen, which gives it its width.
pub(super) fn selectable<'a>(
    value: String,
    size: f32,
    font: iced::Font,
    color: Color,
    selection: Color,
) -> Element<'a, Message> {
    use iced::widget::text::{Shaping, Wrapping};
    let width = text(value.clone())
        .size(size)
        .font(font)
        .shaping(Shaping::Advanced)
        .wrapping(Wrapping::None)
        .color(Color::TRANSPARENT);
    let field = text_input("", &value)
        .on_input(|_| Message::ReadOnlyTyped)
        .size(size)
        .font(font)
        .padding(0)
        .style(move |_, _| iced::widget::text_input::Style {
            background: iced::Background::Color(Color::TRANSPARENT),
            border: iced::Border::default(),
            icon: color,
            placeholder: color,
            value: color,
            selection,
        });
    stack![width, field].into()
}

impl ArdoiseApp {
    /// The banner under the tabs: the last error, else what is offered.
    pub(super) fn notice_bar(&self, dark: bool) -> Option<Element<'_, Message>> {
        let (color, message, action) = if self.status_is_error {
            let red = se_theme::error_color(dark);
            (red, self.status_message.clone(), None)
        } else {
            let (message, label, message_to_send) = self.status_offer()?;
            (ATTENTION, message, Some((label, message_to_send)))
        };
        let p = se_theme::palette(dark);
        let mut line = row![
            container(Space::new().width(8).height(8)).style(se_theme::dot(color)),
            text(message)
                .size(13)
                .shaping(iced::widget::text::Shaping::Advanced)
                .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        for (label, send) in action.into_iter().chain(self.format_offers()) {
            line = line.push(
                button(text(label).size(12.5).font(se_theme::UI_SEMIBOLD))
                    .padding([4, 12])
                    .on_press(send)
                    .style((se_theme::Primary { dark }).style()),
            );
        }
        line = line.push(close_button(
            dark,
            t!("notice.close").to_string(),
            Message::DismissNotice,
        ));
        let card =
            container(line)
                .width(Length::Fill)
                .padding([7, 12])
                .style(move |_: &iced::Theme| iced::widget::container::Style {
                    text_color: Some(p.text),
                    background: Some(iced::Background::Color(tinted(color, 0.18))),
                    border: iced::Border {
                        color: tinted(color, 0.65),
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                });
        Some(container(card).padding([6, 8]).into())
    }

    /// The cross of the banner: it goes until there is something new.
    pub(super) fn dismiss_notice(&mut self) {
        if self.status_is_error {
            self.status_is_error = false;
            self.status_message = t!("status.ready").to_string();
        } else if let Some(offer) = self.server_offer.take() {
            self.dismissed_offers.insert(offer.binary);
        }
    }

    /// The card to go to a line, where the search card stands.
    pub(super) fn goto_line_card(&self, dark: bool) -> Element<'_, Message> {
        let field = container(
            text_input(t!("goto_line.placeholder").as_ref(), &self.goto_line_input)
                .id(goto_line_id())
                .on_input(Message::GotoLineInputChanged)
                .on_submit(Message::GotoLineSubmit)
                .size(13)
                .padding(0)
                .style((se_theme::BareField { dark }).style()),
        )
        .padding([0, 10])
        .width(Length::Fill)
        .height(30)
        .align_y(iced::alignment::Vertical::Center)
        .style(se_theme::field(dark, true, se_theme::R_ROW));
        let go = button(
            text(t!("goto_line.go").to_string())
                .size(12)
                .font(se_theme::UI_SEMIBOLD),
        )
        .padding([6, 10])
        .on_press(Message::GotoLineSubmit)
        .style((se_theme::Primary { dark }).style());
        container(
            row![
                field,
                go,
                close_button(dark, t!("notice.close").to_string(), Message::CloseOverlay)
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding(10)
        .width(320)
        .style(se_theme::card(dark))
        .into()
    }
}

/// The small cross that closes a card or a banner.
pub fn close_button<'a>(dark: bool, tip: String, message: Message) -> Element<'a, Message> {
    se_theme::with_tip(
        dark,
        button(text("×").size(15))
            .padding([2, 8])
            .on_press(message)
            .style(
                (se_theme::GhostButton {
                    dark,
                    active: false,
                })
                .style(),
            ),
        tip,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_and_an_offer_stand_in_a_banner_until_closed() {
        let mut app = ArdoiseApp::blank(Config::default());
        assert!(app.notice_bar(true).is_none());
        app.set_status("a plain message", false);
        assert!(app.notice_bar(true).is_none(), "it stays in the bar");
        app.set_status("it failed", true);
        assert!(app.notice_bar(true).is_some());
        let _ = app.view();
        let _ = app.update(Message::DismissNotice);
        assert!(app.notice_bar(true).is_none());
        app.server_offer = crate::lsp_install::SERVERS.first();
        assert!(app.notice_bar(true).is_some());
        let binary = app.server_offer.unwrap().binary;
        let _ = app.update(Message::DismissNotice);
        assert!(app.notice_bar(true).is_none());
        assert!(app.dismissed_offers.contains(binary), "not offered again");
    }

    #[test]
    fn the_card_to_go_to_a_line_goes_when_the_text_is_clicked() {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        let _ = app.update(Message::OpenGotoLine);
        assert_eq!(app.overlay, ActiveOverlay::GotoLine);
        let _ = app.view();
        let _ = app.update(Message::EditorAction(
            iced::widget::text_editor::Action::Click(iced::Point::ORIGIN),
        ));
        assert_eq!(app.overlay, ActiveOverlay::None);
    }
}
