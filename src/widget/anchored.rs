//! Shows a popup over a base widget, anchored to it.
//!
//! This is like iced's [`popover`](iced_widget::popover), but the popup is
//! either centered on the base (as the pickers of `iced_aw` are) or placed at an
//! offset from its top left corner (as a context menu is), and it is moved
//! back inside the viewport when it would leave it.
#![allow(dead_code)]

use iced_core::{
    Event, Layout, Length, Point, Rectangle, Shell, Size, Vector, Widget, layout, mouse, overlay,
    renderer, touch,
    widget::{self, Operation, Tree, tree},
};

/// Where the popup of an [`Anchored`] is placed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    /// Centered on the base.
    Center,
    /// With its top left corner at this offset from the top left corner of
    /// the base.
    Offset(Vector),
    /// Below the base, this far from it, aligned with its left edge; or
    /// above it, if there is no room below and more room above.
    Below(f32),
    /// To the right of the base, this far from it, aligned with its top edge;
    /// or to its left, if there is no room on the right.
    Beside(f32),
}

/// Shows a popup over a base widget.
pub struct Anchored<W, V, Message> {
    /// The base widget.
    base: W,
    /// The popup, when it is shown.
    popup: Option<V>,
    /// Where the popup is placed.
    placement: Placement,
    /// The message produced when a mouse button is pressed outside of both
    /// the popup and the base.
    on_press_outside: Option<Message>,
}

impl<W, V, Message> Anchored<W, V, Message> {
    /// Shows the given popup, if any, over the base.
    pub(crate) fn new(base: W, popup: Option<V>, placement: Placement) -> Self {
        Self {
            base,
            popup,
            placement,
            on_press_outside: None,
        }
    }

    /// Sets the message produced when a mouse button is pressed outside of
    /// both the popup and the base.
    pub(crate) fn on_press_outside(mut self, message: Option<Message>) -> Self {
        self.on_press_outside = message;
        self
    }
}

/// The state of an [`Anchored`].
struct State {
    /// Whether the popup has to be laid out again.
    needs_layout: bool,
}

impl<W, V, Message> widget::Meta for Anchored<W, V, Message> {}

impl<W, V, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Anchored<W, V, Message>
where
    W: Widget<Message, Theme, Renderer>,
    V: Widget<Message, Theme, Renderer>,
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State { needs_layout: true })
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.state.downcast_mut::<State>().needs_layout = true;

        if tree.children.len() != 2 {
            tree.children = vec![Tree::new(&self.base), Tree::new(&self.popup)];
        }

        tree.children[0].diff(&mut self.base);
        tree.children[1].diff(&mut self.popup);
    }

    fn size(&self) -> Size<Length> {
        self.base.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.base.layout(&mut tree.children[0], renderer, limits);
        tree.children[0].translation = Vector::ZERO;
        tree.size = tree.children[0].size;
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.base.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.base.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.base
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.base
            .operate(&mut tree.children[0], layout, viewport, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let mut children = tree.children.iter_mut();
        let (Some(base_tree), Some(popup_tree)) = (children.next(), children.next()) else {
            return Vec::new();
        };

        let mut overlays =
            self.base
                .overlay(base_tree, layout, renderer, viewport, translation, window);

        let Some(popup) = self.popup.as_mut() else {
            return overlays;
        };

        let bounds = Rectangle::with_size(window);
        let state = tree.state.downcast_mut::<State>();

        if state.needs_layout {
            popup.layout(
                popup_tree,
                renderer,
                &layout::Limits::new(Size::ZERO, bounds.size()),
            );
            state.needs_layout = false;
        }

        let size = popup_tree.size;
        let base = layout.bounds() + translation;
        let position = place(self.placement, base, size, bounds);

        overlays.push(overlay::Element::new(Box::new(Popup {
            content: popup,
            tree: popup_tree,
            layout: Layout::new(size).move_to(position),
            base,
            on_press_outside: self.on_press_outside.clone(),
            viewport: bounds,
            window,
        })));

        overlays
    }
}

/// Where a popup of the given size goes, inside the given bounds.
pub fn place(placement: Placement, base: Rectangle, size: Size, bounds: Rectangle) -> Point {
    let position = match placement {
        Placement::Center => Point::new(
            base.center_x() - size.width / 2.0,
            base.center_y() - size.height / 2.0,
        ),
        Placement::Offset(offset) => base.position() + offset,
        Placement::Below(gap) => {
            let below = base.y + base.height + gap;
            let room_below = bounds.y + bounds.height - below;
            let room_above = base.y - gap - bounds.y;

            if size.height <= room_below || room_below >= room_above {
                Point::new(base.x, below)
            } else {
                Point::new(base.x, base.y - gap - size.height)
            }
        }
        Placement::Beside(gap) => {
            let right = base.x + base.width + gap;
            let left = base.x - gap - size.width;

            if right + size.width <= bounds.x + bounds.width || left < bounds.x {
                Point::new(right, base.y)
            } else {
                Point::new(left, base.y)
            }
        }
    };

    let max_x = (bounds.x + bounds.width - size.width).max(bounds.x);
    let max_y = (bounds.y + bounds.height - size.height).max(bounds.y);

    Point::new(
        position.x.clamp(bounds.x, max_x),
        position.y.clamp(bounds.y, max_y),
    )
}

/// The popup of an [`Anchored`], shown as an overlay.
struct Popup<'b, V, Message> {
    /// The popup.
    content: &'b mut V,
    /// The tree of the popup.
    tree: &'b mut Tree,
    /// Where the popup is.
    layout: Layout,
    /// Where the base is.
    base: Rectangle,
    /// The message produced when a mouse button is pressed outside of both
    /// the popup and the base.
    on_press_outside: Option<Message>,
    /// The visible area.
    viewport: Rectangle,
    /// The size of the window.
    window: Size,
}

impl<V, Message, Theme, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for Popup<'_, V, Message>
where
    V: Widget<Message, Theme, Renderer>,
    Renderer: iced_core::Renderer,
{
    fn update(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Event::Mouse(mouse::Event::ButtonPressed(_))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && !cursor.is_over(self.layout.bounds())
            && !cursor.is_over(self.base)
            && let Some(message) = self.on_press_outside.take()
        {
            shell.publish(message);
        }

        self.content.update(
            self.tree,
            event,
            self.layout,
            cursor,
            renderer,
            shell,
            &self.viewport,
        );
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: mouse::Cursor,
    ) {
        renderer.with_layer(self.viewport, |renderer| {
            self.content.draw(
                self.tree,
                renderer,
                theme,
                style,
                self.layout,
                cursor,
                &self.viewport,
            );
        });
    }

    fn mouse_interaction(&self, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        if !cursor.is_over(self.layout.bounds()) {
            return mouse::Interaction::None;
        }

        self.content
            .mouse_interaction(self.tree, self.layout, cursor, &self.viewport, renderer)
    }

    fn operate(&mut self, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content
            .operate(self.tree, self.layout, &self.viewport, renderer, operation);
    }

    fn overlay<'c>(
        &'c mut self,
        renderer: &Renderer,
    ) -> Vec<overlay::Element<'c, Message, Theme, Renderer>> {
        self.content.overlay(
            self.tree,
            self.layout,
            renderer,
            &self.viewport,
            Vector::ZERO,
            self.window,
        )
    }

    fn index(&self) -> f32 {
        2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rectangle = Rectangle {
        x: 0.0,
        y: 0.0,
        width: 400.0,
        height: 300.0,
    };

    #[test]
    fn centers_the_popup_on_the_base() {
        let base = Rectangle::new(Point::new(150.0, 100.0), Size::new(100.0, 50.0));

        let position = place(Placement::Center, base, Size::new(60.0, 30.0), WINDOW);

        assert_eq!(position, Point::new(170.0, 110.0));
    }

    #[test]
    fn keeps_the_popup_inside_the_window() {
        let base = Rectangle::new(Point::new(380.0, 285.0), Size::new(10.0, 10.0));

        let position = place(Placement::Center, base, Size::new(100.0, 50.0), WINDOW);

        assert_eq!(position, Point::new(300.0, 250.0));
    }

    #[test]
    fn places_the_popup_at_an_offset() {
        let base = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 100.0));

        let position = place(
            Placement::Offset(Vector::new(5.0, 6.0)),
            base,
            Size::new(10.0, 10.0),
            WINDOW,
        );

        assert_eq!(position, Point::new(15.0, 26.0));
    }

    #[test]
    fn places_the_popup_below_or_beside() {
        let base = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 30.0));
        let size = Size::new(50.0, 50.0);

        assert_eq!(
            place(Placement::Below(4.0), base, size, WINDOW),
            Point::new(10.0, 54.0)
        );
        assert_eq!(
            place(Placement::Beside(4.0), base, size, WINDOW),
            Point::new(114.0, 20.0)
        );
    }

    #[test]
    fn a_popup_without_room_on_the_right_goes_left() {
        let base = Rectangle::new(Point::new(300.0, 20.0), Size::new(80.0, 30.0));

        let position = place(Placement::Beside(5.0), base, Size::new(60.0, 50.0), WINDOW);

        assert_eq!(position, Point::new(235.0, 20.0));
    }

    #[test]
    fn a_popup_without_room_below_goes_above() {
        let base = Rectangle::new(Point::new(10.0, 250.0), Size::new(80.0, 30.0));

        let position = place(Placement::Below(5.0), base, Size::new(60.0, 100.0), WINDOW);

        assert_eq!(position, Point::new(10.0, 145.0));
    }

    #[test]
    fn a_popup_too_tall_for_either_side_takes_the_larger_one() {
        let base = Rectangle::new(Point::new(10.0, 40.0), Size::new(80.0, 30.0));

        let position = place(Placement::Below(5.0), base, Size::new(60.0, 250.0), WINDOW);

        assert_eq!(position, Point::new(10.0, 50.0));
    }

    #[test]
    fn a_popup_larger_than_the_window_starts_at_its_corner() {
        let base = Rectangle::new(Point::new(10.0, 20.0), Size::new(10.0, 10.0));

        let position = place(Placement::Center, base, Size::new(500.0, 400.0), WINDOW);

        assert_eq!(position, Point::ORIGIN);
    }
}
