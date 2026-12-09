//! Widgets that watch the items and menus of a [`MenuBar`](super::MenuBar).
//!
//! The items of a menu are widgets of the application, which may capture the
//! events the menu needs (a button captures the presses on it). These
//! wrappers see every event first and tell the [`MenuBar`](super::MenuBar)
//! about it.

use super::DrawPath;
use super::menu_bar::Interaction;
use iced_core::{
    Background, Border, Event, Layout, Length, Point, Rectangle, Shell, Size, Vector, Widget,
    layout, mouse, overlay, renderer, touch,
    widget::{self, Operation, Tree, tree},
    window,
};
use std::rc::Rc;

/// Draws the backdrop behind an [`Item`](super::Item) on the path to the open
/// menus.
pub(super) type PathStyle<'a, Theme> = Rc<dyn Fn(&Theme) -> (Background, Border) + 'a>;

/// An [`Item`](super::Item) of a menu, or of the bar.
pub(super) struct ItemArea<'a, W, Theme> {
    /// The widget of the item.
    content: W,
    /// Where the item is in the menu tree.
    path: Rc<[usize]>,
    /// Whether the item is on the path to the open menus.
    is_open: bool,
    /// How the path to the open menus is highlighted.
    draw_path: DrawPath,
    /// The style of the backdrop of the path.
    path_style: PathStyle<'a, Theme>,
}

impl<'a, W, Theme> ItemArea<'a, W, Theme> {
    /// Wraps the widget of an item.
    pub(super) fn new(
        content: W,
        path: Rc<[usize]>,
        is_open: bool,
        draw_path: DrawPath,
        path_style: PathStyle<'a, Theme>,
    ) -> Self {
        Self {
            content,
            path,
            is_open,
            draw_path,
            path_style,
        }
    }

    /// The cursor the item sees: over its center while it is open and its
    /// path is drawn by faking the mouse over it.
    fn cursor(&self, layout: Layout, cursor: mouse::Cursor) -> mouse::Cursor {
        if self.is_open
            && self.draw_path == DrawPath::FakeHovering
            && !cursor.is_over(layout.bounds())
        {
            mouse::Cursor::Available(layout.bounds().center())
        } else {
            cursor
        }
    }
}

/// The state of an [`ItemArea`].
#[derive(Debug, Default)]
struct ItemState {
    /// Whether the cursor is over the item.
    is_over: bool,
}

impl<W, Theme> widget::Meta for ItemArea<'_, W, Theme> {}

impl<W, Message, Theme, Renderer> Widget<Interaction<Message>, Theme, Renderer>
    for ItemArea<'_, W, Theme>
where
    W: Widget<Interaction<Message>, Theme, Renderer>,
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ItemState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ItemState::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        if tree.children.len() != 1 {
            tree.children = vec![Tree::new(&self.content)];
        }

        tree.children[0].diff(&mut self.content);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);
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
        shell: &mut Shell<'_, Interaction<Message>>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let is_over = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<ItemState>();

        if is_over != state.is_over {
            state.is_over = is_over;
            let path = Rc::clone(&self.path);

            shell.publish(if is_over {
                Interaction::Enter(path, cursor.position())
            } else {
                Interaction::Exit(path, cursor.observe().position())
            });
        }

        let is_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let is_release = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
        );

        if is_press && is_over {
            shell.publish(Interaction::Press(Rc::clone(&self.path)));
        }

        // A fake cursor only changes how the item looks, so it is only given
        // to the item when it is about to be drawn.
        let content_cursor = if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            self.cursor(layout, cursor)
        } else {
            cursor
        };

        if let Some((content_layout, content_tree)) = layout.iter_mut(&mut tree.children).next() {
            self.content.update(
                content_tree,
                event,
                content_layout,
                content_cursor,
                renderer,
                shell,
                viewport,
            );
        }

        if is_release && is_over {
            shell.publish(Interaction::Release(Rc::clone(&self.path)));
        }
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
        if self.is_open && self.draw_path == DrawPath::Backdrop {
            let (background, border) = (self.path_style)(theme);

            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border,
                    ..renderer::Quad::default()
                },
                background,
            );
        }

        if let Some((content_layout, content_tree)) = layout.iter(&tree.children).next() {
            self.content.draw(
                content_tree,
                renderer,
                theme,
                style,
                content_layout,
                self.cursor(layout, cursor),
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .iter(&tree.children)
            .next()
            .map(|(content_layout, content_tree)| {
                self.content.mouse_interaction(
                    content_tree,
                    content_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .unwrap_or_default()
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some((content_layout, content_tree)) = layout.iter_mut(&mut tree.children).next() {
            self.content
                .operate(content_tree, content_layout, viewport, renderer, operation);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Interaction<Message>, Theme, Renderer>> {
        match layout.iter_mut(&mut tree.children).next() {
            Some((content_layout, content_tree)) => self.content.overlay(
                content_tree,
                content_layout,
                renderer,
                viewport,
                translation,
                window,
            ),
            None => Vec::new(),
        }
    }
}

/// An open [`Menu`](super::Menu).
pub(super) struct PanelArea<W> {
    /// The menu.
    content: W,
    /// How deep the menu is in the menu tree; the menus of the bar are at 0.
    depth: usize,
}

impl<W> PanelArea<W> {
    /// Wraps an open menu.
    pub(super) fn new(content: W, depth: usize) -> Self {
        Self { content, depth }
    }
}

/// The state of a [`PanelArea`].
#[derive(Debug, Default)]
struct PanelState {
    /// Where the menu was last reported to be.
    bounds: Option<Rectangle>,
    /// Whether a mouse button was pressed inside the menu, and not released yet.
    is_pressed: bool,
}

impl<W> widget::Meta for PanelArea<W> {}

impl<W, Message, Theme, Renderer> Widget<Interaction<Message>, Theme, Renderer> for PanelArea<W>
where
    W: Widget<Interaction<Message>, Theme, Renderer>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PanelState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(PanelState::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        if tree.children.len() != 1 {
            tree.children = vec![Tree::new(&self.content)];
        }

        tree.children[0].diff(&mut self.content);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);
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
        shell: &mut Shell<'_, Interaction<Message>>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<PanelState>();

        if state.bounds != Some(bounds) {
            state.bounds = Some(bounds);
            shell.publish(Interaction::Panel(self.depth, bounds));
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if cursor.is_over(bounds) =>
            {
                state.is_pressed = true;
                shell.publish(Interaction::Pressed(true));
            }
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
                if state.is_pressed =>
            {
                state.is_pressed = false;
                shell.publish(Interaction::Pressed(false));
            }
            _ => {}
        }

        if let Some((content_layout, content_tree)) = layout.iter_mut(&mut tree.children).next() {
            self.content.update(
                content_tree,
                event,
                content_layout,
                cursor,
                renderer,
                shell,
                viewport,
            );
        }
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
        if let Some((content_layout, content_tree)) = layout.iter(&tree.children).next() {
            self.content.draw(
                content_tree,
                renderer,
                theme,
                style,
                content_layout,
                cursor,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let interaction = layout
            .iter(&tree.children)
            .next()
            .map(|(content_layout, content_tree)| {
                self.content.mouse_interaction(
                    content_tree,
                    content_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .unwrap_or_default();

        // A menu is solid: the cursor over it is over the menu, not what lies
        // below, even where no item reacts to it.
        if interaction == mouse::Interaction::None && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Idle
        } else {
            interaction
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some((content_layout, content_tree)) = layout.iter_mut(&mut tree.children).next() {
            self.content
                .operate(content_tree, content_layout, viewport, renderer, operation);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Interaction<Message>, Theme, Renderer>> {
        match layout.iter_mut(&mut tree.children).next() {
            Some((content_layout, content_tree)) => self.content.overlay(
                content_tree,
                content_layout,
                renderer,
                viewport,
                translation,
                window,
            ),
            None => Vec::new(),
        }
    }
}

/// Whether the point lies in the triangle with the given corners.
pub(super) fn triangle_contains(point: Point, [a, b, c]: [Point; 3]) -> bool {
    let side = |p: Point, q: Point, r: Point| (p.x - r.x) * (q.y - r.y) - (q.x - r.x) * (p.y - r.y);

    let d1 = side(point, a, b);
    let d2 = side(point, b, c);
    let d3 = side(point, c, a);

    let has_negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;

    !(has_negative && has_positive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_contains_the_points_inside_it() {
        let triangle = [
            Point::new(0.0, 0.0),
            Point::new(10.0, -10.0),
            Point::new(10.0, 10.0),
        ];

        assert!(triangle_contains(Point::new(5.0, 0.0), triangle));
        assert!(triangle_contains(Point::new(9.0, 8.0), triangle));
        assert!(!triangle_contains(Point::new(5.0, 8.0), triangle));
        assert!(!triangle_contains(Point::new(-1.0, 0.0), triangle));
    }
}
