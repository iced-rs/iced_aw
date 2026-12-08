//! A context menu for showing actions on right click.
//!
use iced_core::{
    Border, Color, Element, Event, Layout, Length, Point, Rectangle, Shell, Size, Vector, Widget,
    keyboard,
    layout::Limits,
    mouse::{self, Button, Cursor},
    overlay, renderer, touch,
    widget::{Operation, Tree, tree},
    window,
};

pub use crate::style::context_menu::{Catalog, Style, StyleFn};

/// A context menu
///
///
/// # Example
/// ```ignore
/// # use iced_widget::{Text, Button};
/// # use iced_aw::ContextMenu;
/// #
/// #[derive(Debug, Clone)]
/// enum Message {
///     Action1,
/// }
///
/// let underlay = Text::new("right click me");
///
/// let cm = ContextMenu::new(
///     underlay,
///     || Button::new("action1").on_press(Message::Action1).boxed()
/// );
/// ```
#[allow(missing_debug_implementations)]
pub struct ContextMenu<
    'a,
    Overlay,
    Message,
    Theme = iced_widget::Theme,
    Renderer = iced_widget::Renderer,
> where
    Overlay: Fn() -> Element<'a, Message, Theme, Renderer>,
    Message: Clone,
    Renderer: renderer::Renderer,
    Theme: Catalog,
{
    /// The underlying element.
    underlay: Element<'a, Message, Theme, Renderer>,
    /// The content of the menu.
    overlay: Overlay,
    /// The content of the menu, while it is shown.
    overlay_instance: Option<Element<'a, Message, Theme, Renderer>>,
    /// The style of the [`ContextMenu`].
    class: Theme::Class<'a>,
    /// Force the menu to be shown (for testing purposes). If None, uses internal state.
    force_open: Option<bool>,
}

impl<'a, Overlay, Message, Theme, Renderer> ContextMenu<'a, Overlay, Message, Theme, Renderer>
where
    Overlay: Fn() -> Element<'a, Message, Theme, Renderer>,
    Message: Clone,
    Renderer: renderer::Renderer,
    Theme: Catalog,
{
    /// Creates a new [`ContextMenu`]
    ///
    /// `underlay`: The underlying element.
    ///
    /// `overlay`: The content of the menu which will be displayed when `underlay` is clicked.
    pub fn new(underlay: impl Widget<Message, Theme, Renderer> + 'a, overlay: Overlay) -> Self {
        ContextMenu {
            underlay: underlay._boxed(),
            overlay,
            overlay_instance: None,
            class: Theme::default(),
            force_open: None,
        }
    }

    /// Sets the style of the [`ContextMenu`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the class of the input of the [`ContextMenu`].
    #[must_use]
    pub fn class(mut self, class: impl Into<Theme::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }

    /// Forces the menu to be open or closed, overriding the internal state.
    /// This is primarily useful for testing purposes.
    /// If `None`, the menu uses its internal state (toggled by right-click).
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.force_open = Some(open);
        self
    }
}

impl<'a, Content, Message, Theme, Renderer> iced_core::widget::Meta
    for ContextMenu<'a, Content, Message, Theme, Renderer>
where
    Content: Fn() -> Element<'a, Message, Theme, Renderer>,
    Message: Clone,
    Renderer: renderer::Renderer,
    Theme: Catalog,
{
}

impl<'a, Content, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for ContextMenu<'a, Content, Message, Theme, Renderer>
where
    Content: 'a + Fn() -> Element<'a, Message, Theme, Renderer>,
    Message: 'a + Clone,
    Renderer: 'a + renderer::Renderer,
    Theme: Catalog,
{
    fn size(&self) -> Size<Length> {
        self.underlay.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) {
        self.underlay
            .layout(&mut tree.children[0], renderer, limits);
        tree.children[0].translation = Vector::ZERO;
        tree.size = tree.children[0].size;
    }

    fn draw(
        &self,
        state: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: Cursor,
        viewport: &Rectangle,
    ) {
        if let Some((layout, tree)) = layout.iter(&state.children).next() {
            self.underlay
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn diff(&mut self, tree: &mut Tree) {
        if tree.children.len() != 2 {
            tree.children = vec![Tree::empty(), Tree::empty()];
        }

        tree.children[0].diff(&mut self.underlay);

        match self.overlay_instance.as_mut() {
            Some(overlay) => tree.children[1].diff(overlay),
            None => tree.children[1] = Tree::empty(),
        }

        tree.state.downcast_mut::<State>().needs_layout = true;
    }

    fn operate(
        &mut self,
        state: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // `iced_runtime::UserInterface::operate` already traverses the active overlay
        // separately.
        if let Some((layout, tree)) = layout.iter_mut(&mut state.children).next() {
            self.underlay
                .operate(tree, layout, viewport, renderer, operation);
        }
    }

    fn update(
        &mut self,
        state: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if *event == Event::Mouse(mouse::Event::ButtonPressed(Button::Right)) {
            let bounds = layout.bounds();

            if cursor.is_over(bounds) {
                let s: &mut State = state.state.downcast_mut();
                s.cursor_position = cursor.position().unwrap_or_default();
                s.show = !s.show;
                s.needs_layout = true;

                if !s.show {
                    self.overlay_instance = None;
                }

                shell.capture_event();
                shell.request_redraw();
            }
        }

        if let Some((layout, tree)) = layout.iter_mut(&mut state.children).next() {
            self.underlay
                .update(tree, event, layout, cursor, renderer, shell, viewport);
        }
    }

    fn mouse_interaction(
        &self,
        state: &Tree,
        layout: Layout,
        cursor: Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .iter(&state.children)
            .next()
            .map(|(layout, tree)| {
                self.underlay
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .unwrap_or_default()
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
        let Tree {
            state, children, ..
        } = tree;
        let s: &mut State = state.downcast_mut();
        let show = self.force_open.unwrap_or(s.show);

        let [underlay_tree, content_tree] = children.as_mut_slice() else {
            return Vec::new();
        };

        let underlay_layout = layout.iter(std::slice::from_ref(underlay_tree)).next();
        let mut overlays = match underlay_layout {
            Some((underlay_layout, _)) => self.underlay.overlay(
                underlay_tree,
                underlay_layout,
                renderer,
                viewport,
                translation,
                window,
            ),
            None => Vec::new(),
        };

        if !show {
            self.overlay_instance = None;
            return overlays;
        }

        let content = self.overlay_instance.get_or_insert_with(&self.overlay);

        if content_tree.tag != content.tag() {
            *content_tree = Tree::new(&*content);
            s.needs_layout = true;
        }

        if s.needs_layout {
            content_tree.diff(&mut *content);
            content.layout(content_tree, renderer, &Limits::new(Size::ZERO, window));
            s.needs_layout = false;
        }

        let size = content_tree.size;

        // Try to stay inside borders
        let mut position = s.cursor_position + translation;
        if position.x + size.width > window.width {
            position.x = f32::max(0.0, position.x - size.width);
        }
        if position.y + size.height > window.height {
            position.y = f32::max(0.0, position.y - size.height);
        }

        overlays.push(overlay::Element::new(Box::new(ContextMenuOverlay {
            layout: Layout::new(size).move_to(position),
            tree: content_tree,
            content,
            class: &self.class,
            state: s,
            window,
        })));

        overlays
    }
}

/// The state of the ``context_menu``.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The visibility of the [`ContextMenu`] overlay.
    pub show: bool,
    /// Use for showing the overlay where the click was made.
    pub cursor_position: Point,
    /// Whether the menu has to be laid out again.
    needs_layout: bool,
}

impl State {
    /// Creates a new [`State`] containing the given state data.
    pub const fn new() -> Self {
        Self {
            show: false,
            cursor_position: Point::ORIGIN,
            needs_layout: true,
        }
    }
}

/// The menu of a [`ContextMenu`], shown as an overlay.
struct ContextMenuOverlay<'a, 'b, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// Where the menu is.
    layout: Layout,
    /// The tree of the menu.
    tree: &'a mut Tree,
    /// The menu.
    content: &'a mut Element<'b, Message, Theme, Renderer>,
    /// The style of the [`ContextMenu`].
    class: &'a Theme::Class<'b>,
    /// The state of the [`ContextMenu`].
    state: &'a mut State,
    /// The size of the window.
    window: Size,
}

impl<Message, Theme, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for ContextMenuOverlay<'_, '_, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
    Theme: Catalog,
{
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: Cursor,
    ) {
        let style_sheet = theme.style(self.class);
        let bounds = self.layout.bounds();

        renderer.with_layer(Rectangle::with_size(self.window), |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: (0.0).into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                },
                style_sheet.background,
            );

            self.content.draw(
                self.tree,
                renderer,
                theme,
                style,
                self.layout,
                cursor,
                &Rectangle::with_size(self.window),
            );
        });
    }

    fn update(
        &mut self,
        event: &Event,
        cursor: Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut forward_event_to_children = true;
        let mut capture_event = false;

        match &event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if *key == keyboard::Key::Named(keyboard::key::Named::Escape) =>
            {
                self.state.show = false;
                forward_event_to_children = false;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left | mouse::Button::Right,
            ))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if cursor.is_over(self.layout.bounds()) {
                    capture_event = true;
                } else {
                    self.state.show = false;
                    forward_event_to_children = false;
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                // close when released because because button send message on release
                self.state.show = false;

                capture_event = true;
                shell.request_redraw();
            }
            Event::Window(window::Event::Resized { .. }) => {
                self.state.show = false;
                forward_event_to_children = false;
                capture_event = true;
                shell.request_redraw();
            }
            _ => {}
        }

        if forward_event_to_children {
            self.content.update(
                self.tree,
                event,
                self.layout,
                cursor,
                renderer,
                shell,
                &Rectangle::with_size(self.window),
            );
        }

        if capture_event {
            shell.capture_event();
        }
    }

    fn operate(&mut self, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.operate(
            self.tree,
            self.layout,
            &Rectangle::with_size(self.window),
            renderer,
            operation,
        );
    }

    fn mouse_interaction(&self, cursor: Cursor, renderer: &Renderer) -> mouse::Interaction {
        self.content.mouse_interaction(
            self.tree,
            self.layout,
            cursor,
            &Rectangle::with_size(self.window),
            renderer,
        )
    }

    fn overlay<'c>(
        &'c mut self,
        renderer: &Renderer,
    ) -> Vec<overlay::Element<'c, Message, Theme, Renderer>> {
        self.content.overlay(
            self.tree,
            self.layout,
            renderer,
            &Rectangle::with_size(self.window),
            Vector::ZERO,
            self.window,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    enum TestMessage {}

    type TestContextMenu<'a> = ContextMenu<
        'a,
        fn() -> Element<'a, TestMessage, iced_widget::Theme, iced_widget::Renderer>,
        TestMessage,
        iced_widget::Theme,
        iced_widget::Renderer,
    >;

    fn create_overlay() -> Element<'static, TestMessage, iced_widget::Theme, iced_widget::Renderer>
    {
        iced_widget::text::Text::new("Overlay")._boxed()
    }

    #[test]
    fn state_new_has_default_values() {
        let state = State::new();
        assert!(!state.show);
        assert_eq!(state.cursor_position, Point::ORIGIN);
    }

    #[test]
    fn state_default_trait() {
        let state = State::default();
        assert!(!state.show);
        assert_eq!(state.cursor_position, Point::ORIGIN);
    }

    #[test]
    fn context_menu_tag_returns_state_tag() {
        let underlay = iced_widget::text::Text::new("Underlay");
        let context_menu = TestContextMenu::new(underlay, create_overlay);

        let tag =
            Widget::<TestMessage, iced_widget::Theme, iced_widget::Renderer>::tag(&context_menu);
        assert_eq!(tag, tree::Tag::of::<State>());
    }

    #[test]
    fn context_menu_has_two_children() {
        let underlay = iced_widget::text::Text::new("Underlay");
        let mut context_menu = TestContextMenu::new(underlay, create_overlay);

        let mut tree = Tree::new(&context_menu);
        Widget::<TestMessage, iced_widget::Theme, iced_widget::Renderer>::diff(
            &mut context_menu,
            &mut tree,
        );

        assert_eq!(tree.children.len(), 2);
    }

    #[test]
    fn context_menu_size_matches_underlay() {
        let underlay = iced_widget::text::Text::new("Underlay");
        let context_menu = TestContextMenu::new(underlay, create_overlay);

        let size =
            Widget::<TestMessage, iced_widget::Theme, iced_widget::Renderer>::size(&context_menu);
        let underlay_size = Widget::<TestMessage, iced_widget::Theme, iced_widget::Renderer>::size(
            &iced_widget::text::Text::<iced_widget::Theme>::new("Underlay"),
        );
        assert_eq!(size, underlay_size);
    }

    #[test]
    fn state_show_can_be_toggled() {
        let mut state = State::new();
        assert!(!state.show);
        state.show = true;
        assert!(state.show);
        state.show = false;
        assert!(!state.show);
    }
}
