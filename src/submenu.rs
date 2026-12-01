//! A context menu with a submenu beside one of its entries. `iced_aw`'s menu
//! places all it shows as one block, which near an edge of the window would
//! move the menu from under the pointer as a submenu opens: here the menu is
//! placed by itself, and the submenu goes on the side that has the room.

use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::widget::{tree, Operation, Tree};
use iced::advanced::{mouse, overlay, renderer, Clipboard, Shell, Widget};
use iced::{keyboard, window, Element, Event, Length, Point, Rectangle, Size, Vector};

use crate::app::Message;

/// Between the menu and its submenu.
const GAP: f32 = 4.0;

/// What a menu shows.
pub struct Menu<'a> {
    /// A card holding a column of entries.
    pub card: Element<'a, Message>,
    /// The entries of that column that open a submenu: a click on one keeps
    /// the menu open.
    pub subs: Vec<usize>,
    /// The submenu open and the entry it belongs to.
    pub submenu: Option<(usize, Element<'a, Message>)>,
}

/// `base` with a right-click menu; `opened` is sent each time it opens.
pub fn context_menu<'a>(
    base: impl Into<Element<'a, Message>>,
    opened: Message,
    menu: impl Fn() -> Menu<'a> + 'a,
) -> Element<'a, Message> {
    Element::new(ContextMenu {
        base: base.into(),
        opened,
        build: Box::new(menu),
        menu: None,
        opens_on: Opens::RightPress,
    })
}

/// `base`, which a click opens `menu` from, as a button with a list does.
pub fn click_menu<'a>(
    base: impl Into<Element<'a, Message>>,
    opened: Message,
    menu: impl Fn() -> Menu<'a> + 'a,
) -> Element<'a, Message> {
    Element::new(ContextMenu {
        base: base.into(),
        opened,
        build: Box::new(menu),
        menu: None,
        opens_on: Opens::Click,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opens {
    RightPress,
    /// On the release: the menu would take that of the press that opened it
    /// for a click of its own.
    Click,
}

struct ContextMenu<'a> {
    base: Element<'a, Message>,
    opened: Message,
    build: Box<dyn Fn() -> Menu<'a> + 'a>,
    menu: Option<Menu<'a>>,
    opens_on: Opens,
}

#[derive(Default)]
struct State {
    /// Where the menu is open.
    at: Option<Point>,
}

/// Where the menu and its submenu go in a window of size `window`: the menu
/// at `at`, turned back from an edge it would cross, whatever the submenu is;
/// the submenu level with its entry (`level` from the top of the menu), on
/// the right, else on the left.
fn places(at: Point, window: Size, menu: Size, submenu: Size, level: f32) -> (Point, Point) {
    let turned = |at: f32, size: f32, room: f32| {
        if at + size > room {
            (at - size).max(0.0)
        } else {
            at
        }
    };
    let menu_at = Point::new(
        turned(at.x, menu.width, window.width),
        turned(at.y, menu.height, window.height),
    );
    let right = menu_at.x + menu.width + GAP;
    let x = if right + submenu.width > window.width {
        (menu_at.x - submenu.width - GAP).max(0.0)
    } else {
        right
    };
    let y = (menu_at.y + level)
        .min(window.height - submenu.height)
        .max(0.0);
    (menu_at, Point::new(x, y))
}

impl Widget<Message, iced::Theme, iced::Renderer> for ContextMenu<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.base), Tree::empty(), Tree::empty()]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.base);
    }

    fn size(&self) -> Size<Length> {
        self.base.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.base.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &Limits) -> Node {
        self.base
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
        self.base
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
        let asked = match self.opens_on {
            Opens::RightPress => matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
            ),
            Opens::Click => matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            ),
        };
        if asked && cursor.is_over(layout.bounds()) {
            let state: &mut State = tree.state.downcast_mut();
            state.at = match state.at {
                Some(_) => None,
                None => cursor.position(),
            };
            self.menu = None;
            shell.publish(self.opened.clone());
            shell.capture_event();
            shell.request_redraw();
        }
        self.base.as_widget_mut().update(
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

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.base.as_widget().mouse_interaction(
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
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.base.as_widget().draw(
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
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        let state: &mut State = tree.state.downcast_mut();
        let Some(at) = state.at else {
            self.menu = None;
            return self.base.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            );
        };
        let menu = self.menu.get_or_insert_with(&self.build);
        let (_, trees) = tree.children.split_at_mut(1);
        let (card_tree, submenu_tree) = trees.split_at_mut(1);
        card_tree[0].diff(&menu.card);
        if let Some((_, submenu)) = &menu.submenu {
            submenu_tree[0].diff(submenu);
        }
        Some(overlay::Element::new(Box::new(Open {
            at: at + translation,
            menu,
            card_tree: &mut card_tree[0],
            submenu_tree: &mut submenu_tree[0],
            state,
        })))
    }
}

/// The menu while it is open.
struct Open<'a, 'b> {
    at: Point,
    menu: &'b mut Menu<'a>,
    card_tree: &'b mut Tree,
    submenu_tree: &'b mut Tree,
    state: &'b mut State,
}

impl Open<'_, '_> {
    /// Whether the pointer is on an entry that opens a submenu, in the card
    /// laid out as `card`.
    fn on_a_sub(&self, card: Layout<'_>, cursor: mouse::Cursor) -> bool {
        let Some(column) = card.children().next() else {
            return false;
        };
        self.menu
            .subs
            .iter()
            .filter_map(|&row| column.children().nth(row))
            .any(|row| cursor.is_over(row.bounds()))
    }
}

impl overlay::Overlay<Message, iced::Theme, iced::Renderer> for Open<'_, '_> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> Node {
        let limits = Limits::new(Size::ZERO, bounds);
        let mut card = self
            .menu
            .card
            .as_widget_mut()
            .layout(self.card_tree, renderer, &limits);
        let entry = self.menu.submenu.as_ref().map(|(row, _)| *row);
        let mut submenu = self.menu.submenu.as_mut().map(|(_, submenu)| {
            submenu
                .as_widget_mut()
                .layout(self.submenu_tree, renderer, &limits)
        });
        // The submenu's first entry level with the one it comes from: its
        // card has the same margin above as the menu's.
        let level = card.children().first().map_or(0.0, |column| {
            let row = entry.and_then(|row| column.children().get(row));
            row.map_or(0.0, |row| row.bounds().y)
        });
        let size = submenu.as_ref().map_or(Size::ZERO, |s| s.size());
        let (card_at, submenu_at) = places(self.at, bounds, card.size(), size, level);
        card.move_to_mut(card_at);
        let mut children = vec![card];
        if let Some(mut submenu) = submenu.take() {
            submenu.move_to_mut(submenu_at);
            children.push(submenu);
        }
        Node::with_children(bounds, children)
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let inside = layout.children().any(|c| cursor.is_over(c.bounds()));
        let mut close = false;
        let mut forward = true;
        let mut capture = false;
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            }) => (close, forward, capture) = (true, false, true),
            Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left | mouse::Button::Right,
            )) => {
                if inside {
                    capture = true;
                } else {
                    (close, forward) = (true, false);
                }
            }
            // On release: that is when a button sends its message.
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let on_entry = layout
                    .children()
                    .next()
                    .is_some_and(|card| self.on_a_sub(card, cursor));
                (close, capture) = (!on_entry, true);
            }
            Event::Window(window::Event::Resized { .. }) => {
                (close, forward, capture) = (true, false, true)
            }
            _ => {}
        }
        if forward {
            let viewport = layout.bounds();
            let mut children = layout.children();
            if let Some(card) = children.next() {
                self.menu.card.as_widget_mut().update(
                    self.card_tree,
                    event,
                    card,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    &viewport,
                );
            }
            if let (Some((_, submenu)), Some(place)) = (self.menu.submenu.as_mut(), children.next())
            {
                submenu.as_widget_mut().update(
                    self.submenu_tree,
                    event,
                    place,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    &viewport,
                );
            }
        }
        if close {
            self.state.at = None;
            shell.request_redraw();
        }
        if capture {
            shell.capture_event();
        }
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let viewport = layout.bounds();
        let mut children = layout.children();
        if let Some(card) = children.next() {
            self.menu.card.as_widget().draw(
                self.card_tree,
                renderer,
                theme,
                style,
                card,
                cursor,
                &viewport,
            );
        }
        if let (Some((_, submenu)), Some(place)) = (self.menu.submenu.as_ref(), children.next()) {
            submenu.as_widget().draw(
                self.submenu_tree,
                renderer,
                theme,
                style,
                place,
                cursor,
                &viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let viewport = layout.bounds();
        let submenu = self
            .menu
            .submenu
            .as_ref()
            .map(|(_, s)| (s, &*self.submenu_tree));
        let widgets = std::iter::once((&self.menu.card, &*self.card_tree)).chain(submenu);
        for ((widget, tree), place) in widgets.zip(layout.children()) {
            if cursor.is_over(place.bounds()) {
                let inner = widget
                    .as_widget()
                    .mouse_interaction(tree, place, cursor, &viewport, renderer);
                // Over the menu, what is under it doesn't see the pointer.
                return match inner {
                    mouse::Interaction::None => mouse::Interaction::Idle,
                    other => other,
                };
            }
        }
        mouse::Interaction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_stays_where_it_is_when_its_submenu_opens() {
        let window = Size::new(1000.0, 600.0);
        let menu = Size::new(200.0, 250.0);
        let submenu = Size::new(440.0, 200.0);
        for at in [
            Point::new(20.0, 20.0),
            Point::new(700.0, 20.0),
            Point::new(950.0, 580.0),
        ] {
            let (closed, _) = places(at, window, menu, Size::ZERO, 100.0);
            let (open, beside) = places(at, window, menu, submenu, 100.0);
            assert_eq!(closed, open, "{at:?}");
            // In the window, and not over the menu.
            assert!(beside.x >= 0.0 && beside.x + submenu.width <= window.width);
            assert!(beside.y >= 0.0 && beside.y + submenu.height <= window.height);
            assert!(beside.x >= open.x + menu.width || beside.x + submenu.width <= open.x);
        }
    }
}
