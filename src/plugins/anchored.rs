//! The menu of a button stays under it in a window of a plugin.
//!
//! iced_aw's `DropDown` tells whether its menu goes past the edge by
//! comparing the menu's place in the window with the size of the area it is
//! drawn in, as if that area began at the corner of the window. In a window
//! of a plugin (a form, in the middle of the screen) every menu was then
//! "past the edge": it opened above its button and on its left. This wrapper
//! gives it the whole window (the menu is drawn over all of it), or when its
//! size is not known an area from the corner to where the real one ends.

use iced::{
    advanced::{
        layout, overlay, renderer,
        widget::{Operation, Tree},
        Clipboard, Layout, Shell, Widget,
    },
    mouse, Element, Event, Length, Rectangle, Size, Theme, Vector,
};

/// Where a menu may go: the window, or from its corner to the far edges of
/// `viewport`.
pub fn menu_area(viewport: &Rectangle, window: Option<Size>) -> Rectangle {
    match window {
        Some(size) => Rectangle::with_size(size),
        None => Rectangle {
            x: 0.0,
            y: 0.0,
            width: viewport.x + viewport.width,
            height: viewport.y + viewport.height,
        },
    }
}

struct Anchored<'a, Message> {
    content: Element<'a, Message>,
    window: Option<Size>,
}

pub fn anchored<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    window: Option<Size>,
) -> Element<'a, Message> {
    Element::new(Anchored {
        content: content.into(),
        window,
    })
}

impl<'a, Message> Widget<Message, Theme, iced::Renderer> for Anchored<'a, Message> {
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
            &menu_area(viewport, self.window),
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_may_go_over_the_whole_window() {
        // A form 600 wide from x = 400: a menu may go up to x = 1000.
        let form = Rectangle {
            x: 400.0,
            y: 180.0,
            width: 600.0,
            height: 580.0,
        };
        assert_eq!(
            menu_area(&form, Some(Size::new(1400.0, 900.0))),
            Rectangle {
                x: 0.0,
                y: 0.0,
                width: 1400.0,
                height: 900.0
            }
        );
        // The size of the window not known: as far as the form goes.
        assert_eq!(
            menu_area(&form, None),
            Rectangle {
                x: 0.0,
                y: 0.0,
                width: 1000.0,
                height: 760.0
            }
        );
        // The whole window is left as it is.
        let window = Rectangle {
            x: 0.0,
            y: 0.0,
            width: 1400.0,
            height: 900.0,
        };
        assert_eq!(menu_area(&window, None), window);
    }
}
