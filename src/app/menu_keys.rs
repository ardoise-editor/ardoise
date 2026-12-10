//! The menu bar at the keyboard: Alt alone or F10 opens it, the arrows go
//! through it, Enter takes the row. And Tab, which goes from a field to the
//! next one in a window over the editor.

use std::sync::atomic::{AtomicBool, Ordering};

use iced::advanced::widget::operation::{focusable, scope};

use super::*;
use crate::menus::{self, Entry};

/// Whether this event ends a tap of Alt: pressed and released with nothing
/// in between (a shortcut, or a click with Alt held, is not one).
pub(super) fn alt_tapped(event: &iced::Event) -> bool {
    static ALONE: AtomicBool = AtomicBool::new(false);
    tap(&ALONE, event)
}

fn tap(alone: &AtomicBool, event: &iced::Event) -> bool {
    use iced::keyboard::{key::Named, Event, Key};
    match event {
        iced::Event::Keyboard(Event::KeyPressed { key, modifiers, .. }) => {
            let only_alt = *key == Key::Named(Named::Alt)
                && !(modifiers.control() || modifiers.shift() || modifiers.logo());
            alone.store(only_alt, Ordering::Relaxed);
            false
        }
        iced::Event::Keyboard(Event::KeyReleased {
            key: Key::Named(Named::Alt),
            ..
        }) => alone.swap(false, Ordering::Relaxed),
        iced::Event::Mouse(
            iced::mouse::Event::ButtonPressed(_) | iced::mouse::Event::WheelScrolled { .. },
        )
        | iced::Event::Window(iced::window::Event::Unfocused) => {
            alone.store(false, Ordering::Relaxed);
            false
        }
        _ => false,
    }
}

const MENUS: [TopMenu; 4] = [TopMenu::File, TopMenu::Edit, TopMenu::View, TopMenu::Help];

/// The rows the arrows stop on.
fn choosable(entries: &[Entry]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            matches!(
                e,
                Entry::Item { enabled: true, .. } | Entry::Sub { enabled: true, .. }
            )
        })
        .map(|(i, _)| i)
        .collect()
}

/// The row `delta` rows from `current`, going round.
fn stepped(entries: &[Entry], current: Option<usize>, delta: isize) -> Option<usize> {
    let rows = choosable(entries);
    let len = rows.len() as isize;
    if len == 0 {
        return None;
    }
    let next = match current.and_then(|c| rows.iter().position(|r| *r == c)) {
        Some(at) => (at as isize + delta).rem_euclid(len),
        None if delta > 0 => 0,
        None => len - 1,
    };
    Some(rows[next as usize])
}

impl ArdoiseApp {
    /// A tap of Alt, or F10: the menu bar opens at its first menu, or closes.
    pub(super) fn toggle_menu_bar(&mut self) -> Task<Message> {
        // macOS has its menus in the system bar, with its own keys.
        if cfg!(target_os = "macos") {
            return Task::none();
        }
        if self.open_menu.take().is_some() {
            self.open_submenu = None;
            return Task::none();
        }
        // With the keyboard in a terminal, Alt and F10 are its programs'.
        if self.plugins.screen_focus.is_some()
            || self.overlay != ActiveOverlay::None
            || self.show_preferences
            || self.capturing.is_some()
            || !self.plugins.dialogs.is_empty()
        {
            return Task::none();
        }
        self.open_menu_at_keyboard(TopMenu::File)
    }

    fn open_menu_at_keyboard(&mut self, menu: TopMenu) -> Task<Message> {
        self.open_menu = Some(menu);
        self.open_submenu = None;
        let entries = menus::entries(menu, &self.menu_state(), false);
        self.menu_pick = stepped(&entries, None, 1);
        self.menu_sub_pick = None;
        self.query_menu_bounds()
    }

    /// A key while a menu is open: it is the menu's, whatever it is.
    pub(super) fn menu_key(&mut self, key: &str) -> Task<Message> {
        let Some(menu) = self.open_menu else {
            return Task::none();
        };
        let entries = menus::entries(menu, &self.menu_state(), false);
        // The rows of the submenu that is open beside the menu.
        let inside = entries.iter().find_map(|e| match e {
            Entry::Sub {
                id,
                enabled: true,
                entries,
                ..
            } if self.open_submenu == Some(*id) => Some(entries),
            _ => None,
        });
        let in_sub = inside.filter(|_| self.menu_sub_pick.is_some());
        match key {
            "ArrowDown" | "ArrowUp" => {
                let delta = if key == "ArrowDown" { 1 } else { -1 };
                match in_sub {
                    Some(rows) => self.menu_sub_pick = stepped(rows, self.menu_sub_pick, delta),
                    None => {
                        self.menu_pick = stepped(&entries, self.menu_pick, delta);
                        self.open_submenu = None;
                        self.menu_sub_pick = None;
                    }
                }
                Task::none()
            }
            "ArrowLeft" if in_sub.is_some() => {
                self.open_submenu = None;
                self.menu_sub_pick = None;
                Task::none()
            }
            "ArrowLeft" | "ArrowRight" => {
                if key == "ArrowRight" && in_sub.is_none() && self.enter_submenu(&entries) {
                    return Task::none();
                }
                let at = MENUS.iter().position(|m| *m == menu).unwrap_or(0);
                let step = if key == "ArrowRight" {
                    1
                } else {
                    MENUS.len() - 1
                };
                self.open_menu_at_keyboard(MENUS[(at + step) % MENUS.len()])
            }
            "Return" | "Space" => {
                let row = match in_sub {
                    Some(rows) => self.menu_sub_pick.and_then(|i| rows.get(i)),
                    None => self.menu_pick.and_then(|i| entries.get(i)),
                };
                match row {
                    Some(Entry::Item {
                        enabled: true,
                        message,
                        ..
                    }) => {
                        let message = message.clone();
                        self.handle(message)
                    }
                    Some(Entry::Sub { .. }) => {
                        self.enter_submenu(&entries);
                        Task::none()
                    }
                    _ => Task::none(),
                }
            }
            _ => Task::none(),
        }
    }

    /// Opens the submenu of the row picked, at its first row.
    fn enter_submenu(&mut self, entries: &[Entry]) -> bool {
        let Some(Entry::Sub {
            id,
            enabled: true,
            entries: inside,
            ..
        }) = self.menu_pick.and_then(|i| entries.get(i))
        else {
            return false;
        };
        self.open_submenu = Some(*id);
        self.menu_sub_pick = stepped(inside, None, 1);
        true
    }

    /// Whether a window over the editor has the keyboard: Tab goes through
    /// its fields.
    pub(super) fn a_window_has_the_fields(&self) -> bool {
        !matches!(
            self.overlay,
            ActiveOverlay::None | ActiveOverlay::Everywhere
        ) || self.show_preferences
            || !self.plugins.dialogs.is_empty()
    }
}

/// The next field (or the previous one) within the layer `id` names.
pub(super) fn focus_within(id: iced::widget::Id, backwards: bool) -> Task<Message> {
    if backwards {
        iced::advanced::widget::operate(scope(id, focusable::focus_previous::<Message>()))
    } else {
        iced::advanced::widget::operate(scope(id, focusable::focus_next::<Message>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut ArdoiseApp, key: &str) {
        let _ = app.update(Message::KeyPressed {
            key: key.into(),
            ctrl: false,
            shift: false,
            alt: false,
            captured: false,
        });
    }

    #[test]
    fn alt_alone_is_a_tap_and_a_shortcut_with_alt_is_not() {
        use iced::keyboard::{self, key, Key};
        let alone = AtomicBool::new(false);
        let pressed = |key: Key, modifiers| {
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            })
        };
        let alt = || pressed(Key::Named(key::Named::Alt), keyboard::Modifiers::ALT);
        let released = iced::Event::Keyboard(keyboard::Event::KeyReleased {
            key: Key::Named(key::Named::Alt),
            modified_key: Key::Named(key::Named::Alt),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
        });
        assert!(!tap(&alone, &alt()));
        assert!(tap(&alone, &released));
        for between in [
            pressed(Key::Character("j".into()), keyboard::Modifiers::ALT),
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::Event::Window(iced::window::Event::Unfocused),
        ] {
            tap(&alone, &alt());
            tap(&alone, &between);
            assert!(!tap(&alone, &released), "{between:?}");
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_menu_bar_is_used_at_the_keyboard() {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        press(&mut app, "F10");
        assert_eq!(app.open_menu, Some(TopMenu::File));
        let first = app.menu_pick.expect("a row is picked");
        press(&mut app, "ArrowDown");
        assert_ne!(app.menu_pick, Some(first));
        press(&mut app, "ArrowUp");
        assert_eq!(app.menu_pick, Some(first));
        // The first row of File is the submenu New: in, and back out.
        press(&mut app, "ArrowRight");
        assert_eq!(app.open_submenu, Some(crate::menus::SubMenu::FileNew));
        assert!(app.menu_sub_pick.is_some());
        let _ = app.view();
        // Escape closes the submenu first, then the menu.
        let _ = app.update(Message::EscapePressed);
        assert_eq!(
            (app.open_menu, app.open_submenu),
            (Some(TopMenu::File), None)
        );
        press(&mut app, "ArrowLeft");
        assert_eq!(app.open_menu, Some(TopMenu::Help), "round the bar");
        press(&mut app, "ArrowRight");
        assert_eq!(app.open_menu, Some(TopMenu::File));
        // What is typed meanwhile is not written in the text.
        let before = app.editor.content.text();
        let _ = app.update(Message::EditorAction(text_editor::Action::Edit(
            text_editor::Edit::Enter,
        )));
        assert_eq!(app.editor.content.text(), before);
        assert!(app.open_menu.is_some());
        // Enter takes the row: into New, then the first kind of file.
        let tabs = app.sidebar.files().len();
        press(&mut app, "Return");
        press(&mut app, "Return");
        assert_eq!(app.open_menu, None);
        assert_eq!(app.sidebar.files().len(), tabs + 1);
        let _ = app.update(Message::AltTapped);
        assert!(app.open_menu.is_some());
        let _ = app.update(Message::AltTapped);
        assert!(app.open_menu.is_none());
    }

    #[test]
    fn tab_goes_through_the_fields_of_a_window_over_the_editor() {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        assert!(!app.a_window_has_the_fields());
        app.show_preferences = true;
        assert!(app.a_window_has_the_fields());
        // And Tab writes nothing in the text under it.
        let before = app.editor.content.text();
        press(&mut app, "Tab");
        assert_eq!(app.editor.content.text(), before);
    }

    /// The real widgets: from nothing, Tab reaches the fields of the window,
    /// and never those under it.
    #[test]
    fn the_focus_stays_in_the_layer_over_the_editor() {
        use iced::widget::{column, container, text_input};
        let layer = || iced::widget::Id::new("modal-layer");
        let view: Element<'_, Message> = column![
            text_input("under", "")
                .id(iced::widget::Id::new("under"))
                .on_input(|_| Message::ReadOnlyTyped),
            container(column![
                text_input("one", "")
                    .id(iced::widget::Id::new("one"))
                    .on_input(|_| Message::ReadOnlyTyped),
                text_input("two", "")
                    .id(iced::widget::Id::new("two"))
                    .on_input(|_| Message::ReadOnlyTyped),
            ])
            .id(layer()),
        ]
        .into();
        use iced_test::core::renderer::Headless;
        use iced_test::runtime::user_interface::{Cache, UserInterface};
        let mut renderer = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(<iced::Renderer as Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(14.0),
                Some("tiny-skia"),
            ))
            .expect("a renderer without a screen");
        let mut ui = UserInterface::build(
            view,
            iced::Size::new(400.0, 300.0),
            Cache::default(),
            &mut renderer,
        );
        let mut focused = |backwards: bool| {
            use iced::advanced::widget::operation::{Operation, Outcome};
            let mut step: Box<dyn Operation<()>> = if backwards {
                Box::new(scope(layer(), focusable::focus_previous::<()>()))
            } else {
                Box::new(scope(layer(), focusable::focus_next::<()>()))
            };
            loop {
                ui.operate(&renderer, step.as_mut());
                match step.finish() {
                    Outcome::Chain(next) => step = next,
                    _ => break,
                }
            }
            let mut find: Box<dyn Operation<iced::widget::Id>> =
                Box::new(focusable::find_focused());
            ui.operate(
                &renderer,
                &mut iced::advanced::widget::operation::black_box(find.as_mut()),
            );
            match find.finish() {
                Outcome::Some(id) => Some(id),
                _ => None,
            }
        };
        let id = |name: &'static str| Some(iced::widget::Id::new(name));
        assert_eq!(focused(false), id("one"));
        assert_eq!(focused(false), id("two"));
        assert_eq!(focused(true), id("one"));
    }
}
