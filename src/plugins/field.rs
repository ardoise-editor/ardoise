//! A field of a panel that does what a search asks: it takes the keyboard
//! when it appears, Shift+Enter and F3 go through the results, and Escape
//! closes it. Any field does what its right-click menu asks, as its own keys
//! would.

use iced::advanced::widget::{tree, Operation, Tree};
use iced::advanced::{layout, overlay, renderer, Clipboard, Layout, Shell, Widget};
use iced::keyboard::{self, key::Named, Key};
use iced::widget::text_input;
use iced::{mouse, Element, Event, Length, Rectangle, Size, Theme, Vector};

use crate::app::Message;

type Paragraph = <iced::Renderer as iced::advanced::text::Renderer>::Paragraph;

/// What the keys of the field send, when they send anything.
#[derive(Default)]
pub struct Keys {
    /// F3 (Enter is the field's own).
    pub next: Option<Message>,
    /// Shift+Enter and Shift+F3.
    pub previous: Option<Message>,
    /// Escape.
    pub cancel: Option<Message>,
}

/// What the menu of a field asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl Act {
    /// The key of the field that does it, with Ctrl (Cmd on macOS).
    fn key(self) -> (&'static str, keyboard::key::Code) {
        use keyboard::key::Code;
        match self {
            Act::Cut => ("x", Code::KeyX),
            Act::Copy => ("c", Code::KeyC),
            Act::Paste => ("v", Code::KeyV),
            Act::SelectAll => ("a", Code::KeyA),
        }
    }
}

/// The menu of a field, as far as the field is concerned.
pub struct Menu<'a> {
    /// Its text.
    pub value: &'a str,
    /// Sent when the menu opens: whether some of the text is selected.
    pub opens: Box<dyn Fn(bool) -> Message + 'a>,
    /// What the menu asked, and what is sent once it is done.
    pub act: Option<(Act, Message)>,
}

pub struct Field<'a> {
    content: Element<'a, Message>,
    menu: Option<Menu<'a>>,
    /// Sent once the field has taken the keyboard, when it has to.
    grab: Option<Message>,
    keys: Keys,
}

impl<'a> Field<'a> {
    /// `content` must be a text input. With `grab`, it takes the keyboard
    /// at once, and `grab` says it did.
    pub fn new(
        content: impl Into<Element<'a, Message>>,
        grab: Option<Message>,
        keys: Keys,
    ) -> Self {
        Field {
            content: content.into(),
            menu: None,
            grab,
            keys,
        }
    }

    pub fn menu(mut self, menu: Menu<'a>) -> Self {
        self.menu = Some(menu);
        self
    }

    /// What a key sends while the field has the keyboard.
    fn sends(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<&Message> {
        if modifiers.control() || modifiers.alt() || modifiers.logo() {
            return None;
        }
        match key {
            Key::Named(Named::Enter) if modifiers.shift() => self.keys.previous.as_ref(),
            Key::Named(Named::F3) if modifiers.shift() => self.keys.previous.as_ref(),
            Key::Named(Named::F3) => self.keys.next.as_ref(),
            Key::Named(Named::Escape) => self.keys.cancel.as_ref(),
            _ => None,
        }
    }
}

#[derive(Default)]
struct State {
    grabbed: bool,
    /// What the menu asked is done (it is asked until the app hears so).
    acted: bool,
}

impl<'a> Widget<Message, Theme, iced::Renderer> for Field<'a> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(grab) = &self.grab {
            let state = tree.state.downcast_mut::<State>();
            if !state.grabbed {
                state.grabbed = true;
                let input = tree.children[0]
                    .state
                    .downcast_mut::<text_input::State<Paragraph>>();
                input.focus();
                input.move_cursor_to_end();
                shell.publish(grab.clone());
                shell.request_redraw();
            }
        }
        if let Some(menu) = &self.menu {
            let input = tree.children[0]
                .state
                .downcast_mut::<text_input::State<Paragraph>>();
            let selected = input.is_focused()
                && input
                    .cursor()
                    .selection(&text_input::Value::new(menu.value))
                    .is_some();
            let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
            if *event == right && cursor.is_over(layout.bounds()) {
                shell.publish((menu.opens)(selected));
            }
            let state = tree.state.downcast_mut::<State>();
            let asked = menu.act.as_ref().filter(|_| !state.acted);
            state.acted = menu.act.is_some();
            if let Some((act, done)) = asked {
                if !input.is_focused() {
                    input.focus();
                }
                let (letter, code) = act.key();
                let key = Key::Character(letter.into());
                let physical_key = keyboard::key::Physical::Code(code);
                let modifiers = keyboard::Modifiers::COMMAND;
                let location = keyboard::Location::Standard;
                let keys = [
                    keyboard::Event::ModifiersChanged(modifiers),
                    keyboard::Event::KeyPressed {
                        key: key.clone(),
                        modified_key: key.clone(),
                        physical_key,
                        location,
                        modifiers,
                        text: None,
                        repeat: false,
                    },
                    keyboard::Event::KeyReleased {
                        key: key.clone(),
                        modified_key: key,
                        physical_key,
                        location,
                        modifiers,
                    },
                    keyboard::Event::ModifiersChanged(keyboard::Modifiers::empty()),
                ];
                // The field hears its own keys; the event under way is still
                // everyone's.
                let mut said = Vec::new();
                let mut own = Shell::new(&mut said);
                for key in keys {
                    self.content.as_widget_mut().update(
                        &mut tree.children[0],
                        &Event::Keyboard(key),
                        layout,
                        cursor,
                        renderer,
                        clipboard,
                        &mut own,
                        viewport,
                    );
                }
                for message in said {
                    shell.publish(message);
                }
                shell.publish(done.clone());
                shell.request_redraw();
            }
        }
        let focused = tree.children[0]
            .state
            .downcast_ref::<text_input::State<Paragraph>>()
            .is_focused();
        let mut mine = None;
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event {
            if focused {
                mine = self.sends(key, *modifiers).cloned();
            }
        }
        // Escape still lets the field go; the others are not its own.
        let escape = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            })
        );
        if mine.is_none() || escape {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if let Some(message) = mine {
            shell.publish(message);
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a> From<Field<'a>> for Element<'a, Message> {
    fn from(field: Field<'a>) -> Self {
        Element::new(field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::core::renderer::Headless;
    use iced_test::runtime::user_interface::{Cache, UserInterface};

    fn pressed(key: Named, modifiers: keyboard::Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modified_key: Key::Named(key),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    /// The real widget: it takes the keyboard when it appears, and its keys
    /// send what a search asks.
    #[test]
    fn a_search_field_takes_the_keyboard_and_goes_through_the_results() {
        let mut renderer = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(<iced::Renderer as Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(14.0),
                Some("tiny-skia"),
            ))
            .expect("a renderer without a screen");
        let sent = |message: &str| Message::OpenUrl(message.to_string().leak());
        let field = Field::new(
            text_input("find", "abc")
                .on_input(|_| Message::ReadOnlyTyped)
                .on_submit(sent("older")),
            Some(sent("grabbed")),
            Keys {
                next: Some(sent("older")),
                previous: Some(sent("newer")),
                cancel: Some(sent("close")),
            },
        );
        let mut ui = UserInterface::build(
            Element::from(field),
            iced::Size::new(300.0, 40.0),
            Cache::default(),
            &mut renderer,
        );
        let mut run = |event: Event| -> Vec<String> {
            let mut messages = Vec::new();
            let _ = ui.update(
                &[event],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut iced::advanced::clipboard::Null,
                &mut messages,
            );
            messages
                .into_iter()
                .filter_map(|m| match m {
                    Message::OpenUrl(url) => Some(url.to_string()),
                    _ => None,
                })
                .collect()
        };
        let none = keyboard::Modifiers::empty();
        let shift = keyboard::Modifiers::SHIFT;
        // No click: Enter reaches the field at once.
        assert_eq!(
            run(pressed(Named::Enter, none)),
            ["grabbed", "older"],
            "it has the keyboard"
        );
        assert_eq!(run(pressed(Named::Enter, shift)), ["newer"]);
        assert_eq!(run(pressed(Named::F3, none)), ["older"]);
        assert_eq!(run(pressed(Named::F3, shift)), ["newer"]);
        assert_eq!(run(pressed(Named::Escape, none)), ["close"]);
        // Escape let it go: its keys are not its own any more.
        assert!(run(pressed(Named::Enter, shift)).is_empty());
    }
}
