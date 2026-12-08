//! Drop down menu widget
//!
//! *This API requires the following crate features to be activated: `drop_down`*

use iced_core::{
    Element, Event, Layout, Length, Point, Rectangle, Shell, Size, Vector, Widget,
    keyboard::{self, key::Named},
    layout::Limits,
    mouse::{self, Cursor},
    overlay, renderer, touch,
    widget::{self, Operation, Tree},
};

pub use crate::core::{alignment::Alignment, offset::Offset};

/// Customizable drop down menu widget
pub struct DropDown<'a, Message, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
{
    underlay: Element<'a, Message, Theme, Renderer>,
    overlay: Element<'a, Message, Theme, Renderer>,
    on_dismiss: Option<Message>,
    width: Option<Length>,
    height: Length,
    alignment: Alignment,
    offset: Offset,
    expanded: bool,
}

impl<'a, Message, Theme, Renderer> DropDown<'a, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
{
    /// Create a new [`DropDown`]
    pub fn new(
        underlay: impl Widget<Message, Theme, Renderer> + 'a,
        overlay: impl Widget<Message, Theme, Renderer> + 'a,
        expanded: bool,
    ) -> Self {
        DropDown {
            underlay: underlay._boxed(),
            overlay: overlay._boxed(),
            expanded,
            on_dismiss: None,
            width: None,
            height: Length::Fit,
            alignment: Alignment::Bottom,
            offset: Offset::from(5.0),
        }
    }

    /// The width of the overlay
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The height of the overlay
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// The alignment of the overlay relative to the underlay
    #[must_use]
    pub fn alignment(mut self, alignment: impl Into<Alignment>) -> Self {
        self.alignment = alignment.into();
        self
    }

    /// The offset of the overlay
    #[must_use]
    pub fn offset(mut self, offset: impl Into<Offset>) -> Self {
        self.offset = offset.into();
        self
    }

    /// Send a message when a click occur outside of the overlay when expanded
    #[must_use]
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.on_dismiss = Some(message);
        self
    }
}

impl<Message, Theme, Renderer> widget::Meta for DropDown<'_, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
{
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for DropDown<'a, Message, Theme, Renderer>
where
    Message: 'a + Clone,
    Renderer: 'a + renderer::Renderer,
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

    fn diff(&mut self, tree: &mut Tree) {
        if tree.children.len() != 2 {
            tree.children = vec![Tree::new(&self.underlay), Tree::new(&self.overlay)];
        }

        tree.children[0].diff(&mut self.underlay);
        tree.children[1].diff(&mut self.overlay);
    }

    fn operate(
        &mut self,
        state: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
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
        state: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let [underlay_tree, overlay_tree] = state.children.as_mut_slice() else {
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

        if !self.expanded {
            return overlays;
        }

        let underlay_bounds = layout.bounds() + translation;
        let size = layout_drop_down(
            &mut self.overlay,
            overlay_tree,
            renderer,
            window,
            self.width,
            self.height,
            self.alignment,
            self.offset,
            underlay_bounds,
        );
        let position = place(size, self.alignment, self.offset, underlay_bounds, window);

        overlays.push(overlay::Element::new(Box::new(DropDownOverlay {
            state: overlay_tree,
            element: &mut self.overlay,
            on_dismiss: self.on_dismiss.as_ref(),
            underlay_bounds,
            layout: Layout::new(size).move_to(position),
            viewport: Rectangle::with_size(window),
        })));

        overlays
    }
}

/// Lays out the content of a [`DropDown`], with as much room as the
/// alignment leaves it, and returns its size.
#[allow(clippy::too_many_arguments)]
fn layout_drop_down<Message, Theme, Renderer>(
    element: &mut Element<'_, Message, Theme, Renderer>,
    tree: &mut Tree,
    renderer: &Renderer,
    window: Size,
    width: Option<Length>,
    height: Length,
    alignment: Alignment,
    offset: Offset,
    underlay: Rectangle,
) -> Size {
    let limits =
        Limits::new(Size::ZERO, window).width(width.unwrap_or(Length::Fixed(underlay.width)));

    let max = limits.max;

    let height_above = (underlay.y - offset.y).max(0.0);
    let height_below = (max.height - underlay.y - underlay.height - offset.y).max(0.0);

    let ref_center_y = underlay.y + underlay.height / 2.0;
    let max_height_symmetric = (ref_center_y.min(max.height - ref_center_y) * 2.0).max(0.0);

    let limits = match alignment {
        Alignment::Top => limits.height(height.max(height_above)),
        Alignment::TopStart | Alignment::TopEnd => {
            limits.height(height.max((height_above + underlay.height).max(0.0)))
        }
        Alignment::Bottom => limits.height(height.max(height_below)),
        Alignment::BottomEnd | Alignment::BottomStart => {
            limits.height(height.max((height_below + underlay.height).max(0.0)))
        }
        Alignment::Start | Alignment::End => limits.height(height.max(max_height_symmetric)),
    };

    element.layout(tree, renderer, &limits);
    tree.size
}

/// Where the content of a [`DropDown`] of the given size goes.
fn place(
    size: Size,
    alignment: Alignment,
    offset: Offset,
    underlay: Rectangle,
    window: Size,
) -> Point {
    let mut position = match alignment {
        Alignment::TopStart => Point::new(
            underlay.x - size.width - offset.x,
            underlay.y - size.height + underlay.height - offset.y,
        ),
        Alignment::Top => Point::new(
            underlay.x + underlay.width / 2.0 - size.width / 2.0,
            underlay.y - size.height - offset.y,
        ),
        Alignment::TopEnd => Point::new(
            underlay.x + underlay.width + offset.x,
            underlay.y - size.height + underlay.height - offset.y,
        ),
        Alignment::End => Point::new(
            underlay.x + underlay.width + offset.x,
            underlay.y + underlay.height / 2.0 - size.height / 2.0,
        ),
        Alignment::BottomEnd => Point::new(
            underlay.x + underlay.width + offset.x,
            underlay.y + offset.y,
        ),
        Alignment::Bottom => Point::new(
            underlay.x + underlay.width / 2.0 - size.width / 2.0,
            underlay.y + underlay.height + offset.y,
        ),
        Alignment::BottomStart => {
            Point::new(underlay.x - size.width - offset.x, underlay.y + offset.y)
        }
        Alignment::Start => Point::new(
            underlay.x - size.width - offset.x,
            underlay.y + underlay.height / 2.0 - size.height / 2.0,
        ),
    };

    if position.x + size.width > window.width {
        position.x -= size.width;
    }

    if position.x < 0.0 {
        position.x = 0.0;
    }

    if position.y + size.height > window.height {
        position.y -= size.height;
    }

    if position.y < 0.0 {
        position.y = 0.0;
    }

    position
}

/// The content of a [`DropDown`], shown as an overlay.
struct DropDownOverlay<'a, 'b, Message, Theme, Renderer> {
    /// The tree of the content.
    state: &'b mut Tree,
    /// The content.
    element: &'b mut Element<'a, Message, Theme, Renderer>,
    /// The message produced when the content is dismissed.
    on_dismiss: Option<&'b Message>,
    /// Where the underlay is.
    underlay_bounds: Rectangle,
    /// Where the content is.
    layout: Layout,
    /// The visible area.
    viewport: Rectangle,
}

impl<Message, Theme, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for DropDownOverlay<'_, '_, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
{
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: Cursor,
    ) {
        let bounds = self.layout.bounds();
        renderer.with_layer(self.viewport, |renderer| {
            self.element.draw(
                self.state,
                renderer,
                theme,
                style,
                self.layout,
                cursor,
                &bounds,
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
        if let Some(on_dismiss) = self.on_dismiss {
            match &event {
                Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                    if key == &keyboard::Key::Named(Named::Escape) =>
                {
                    shell.publish(on_dismiss.clone());
                }

                Event::Mouse(mouse::Event::ButtonPressed(
                    mouse::Button::Left | mouse::Button::Right,
                ))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if !cursor.is_over(self.layout.bounds())
                        && !cursor.is_over(self.underlay_bounds) =>
                {
                    shell.publish(on_dismiss.clone());
                }

                _ => {}
            }
        }

        self.element.update(
            self.state,
            event,
            self.layout,
            cursor,
            renderer,
            shell,
            &self.layout.bounds(),
        );
    }

    fn mouse_interaction(&self, cursor: Cursor, renderer: &Renderer) -> mouse::Interaction {
        let interaction = self.element.mouse_interaction(
            self.state,
            self.layout,
            cursor,
            &self.viewport,
            renderer,
        );

        if interaction == mouse::Interaction::None && cursor.is_over(self.layout.bounds()) {
            mouse::Interaction::Idle
        } else {
            interaction
        }
    }

    fn operate(&mut self, renderer: &Renderer, operation: &mut dyn Operation) {
        // Operate on the overlay element to expose its children for testing
        self.element
            .operate(self.state, self.layout, &self.viewport, renderer, operation);
    }

    fn overlay<'c>(
        &'c mut self,
        renderer: &Renderer,
    ) -> Vec<overlay::Element<'c, Message, Theme, Renderer>> {
        self.element.overlay(
            self.state,
            self.layout,
            renderer,
            &self.viewport,
            Vector::ZERO,
            self.viewport.size(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_widget::text::Text;

    #[derive(Clone, Debug)]
    #[allow(dead_code)]
    enum TestMessage {
        Dismiss,
        Select(usize),
    }

    type TestDropDown<'a> = DropDown<'a, TestMessage, iced_widget::Theme, iced_widget::Renderer>;

    // ============================================================================
    // Construction Tests
    // ============================================================================

    #[test]
    fn drop_down_new_creates_instance() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false);

        assert!(!dropdown.expanded, "Should not be expanded by default");
        assert!(
            dropdown.on_dismiss.is_none(),
            "Should have no dismiss message"
        );
        assert!(dropdown.width.is_none(), "Should have no custom width");
        assert_eq!(dropdown.height, Length::Fit, "Default height should be Fit");
        assert_eq!(
            dropdown.alignment,
            Alignment::Bottom,
            "Default alignment should be Bottom"
        );
    }

    #[test]
    fn drop_down_new_with_expanded_true() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, true);

        assert!(dropdown.expanded, "Should be expanded");
    }

    #[test]
    fn drop_down_new_with_expanded_false() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false);

        assert!(!dropdown.expanded, "Should not be expanded");
    }

    // ============================================================================
    // Builder Method Tests
    // ============================================================================

    #[test]
    fn drop_down_width_sets_value() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).width(Length::Fixed(200.0));

        assert_eq!(dropdown.width, Some(Length::Fixed(200.0)));
    }

    #[test]
    fn drop_down_width_fill() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).width(Length::Fill);

        assert_eq!(dropdown.width, Some(Length::Fill));
    }

    #[test]
    fn drop_down_height_sets_value() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).height(Length::Fixed(150.0));

        assert_eq!(dropdown.height, Length::Fixed(150.0));
    }

    #[test]
    fn drop_down_height_fill() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).height(Length::Fill);

        assert_eq!(dropdown.height, Length::Fill);
    }

    #[test]
    fn drop_down_alignment_sets_value() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).alignment(Alignment::Top);

        assert_eq!(dropdown.alignment, Alignment::Top);
    }

    #[test]
    fn drop_down_alignment_bottom_start() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown =
            TestDropDown::new(underlay, overlay, false).alignment(Alignment::BottomStart);

        assert_eq!(dropdown.alignment, Alignment::BottomStart);
    }

    #[test]
    fn drop_down_alignment_top_end() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).alignment(Alignment::TopEnd);

        assert_eq!(dropdown.alignment, Alignment::TopEnd);
    }

    #[test]
    fn drop_down_offset_sets_value() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).offset(Offset::from(10.0));

        assert_eq!(dropdown.offset.x, 10.0);
        assert_eq!(dropdown.offset.y, 10.0);
    }

    #[test]
    fn drop_down_offset_different_x_y() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");
        let custom_offset = Offset { x: 5.0, y: 15.0 };

        let dropdown = TestDropDown::new(underlay, overlay, false).offset(custom_offset);

        assert_eq!(dropdown.offset.x, 5.0);
        assert_eq!(dropdown.offset.y, 15.0);
    }

    #[test]
    fn drop_down_on_dismiss_sets_message() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).on_dismiss(TestMessage::Dismiss);

        assert!(dropdown.on_dismiss.is_some());
    }

    #[test]
    fn drop_down_without_on_dismiss_is_none() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false);

        assert!(dropdown.on_dismiss.is_none());
    }

    // ============================================================================
    // Method Chaining Tests
    // ============================================================================

    #[test]
    fn drop_down_chaining_methods() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, true)
            .width(Length::Fixed(300.0))
            .height(Length::Fixed(200.0))
            .alignment(Alignment::Top)
            .offset(Offset::from(15.0))
            .on_dismiss(TestMessage::Dismiss);

        assert!(dropdown.expanded);
        assert_eq!(dropdown.width, Some(Length::Fixed(300.0)));
        assert_eq!(dropdown.height, Length::Fixed(200.0));
        assert_eq!(dropdown.alignment, Alignment::Top);
        assert_eq!(dropdown.offset.x, 15.0);
        assert_eq!(dropdown.offset.y, 15.0);
        assert!(dropdown.on_dismiss.is_some());
    }

    #[test]
    fn drop_down_partial_chaining() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false)
            .width(Length::Fill)
            .alignment(Alignment::BottomEnd);

        assert_eq!(dropdown.width, Some(Length::Fill));
        assert_eq!(dropdown.alignment, Alignment::BottomEnd);
        assert_eq!(dropdown.height, Length::Fit); // Default
        assert!(dropdown.on_dismiss.is_none()); // Not set
    }

    // ============================================================================
    // Widget Trait Tests
    // ============================================================================

    #[test]
    fn drop_down_has_two_children() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let mut dropdown = TestDropDown::new(underlay, overlay, false);

        let children = {
            let mut tree = Tree::new(&dropdown);

            dropdown.diff(&mut tree);

            tree.children
        };

        assert_eq!(
            children.len(),
            2,
            "DropDown should have 2 children (underlay and overlay)"
        );
    }

    #[test]
    fn drop_down_size_matches_underlay() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false);

        let size =
            Widget::<TestMessage, iced_widget::Theme, iced_widget::Renderer>::size(&dropdown);
        // Text widget fits its content in both dimensions by default
        assert_eq!(size.width, Length::Fit);
        assert_eq!(size.height, Length::Fit);
    }

    // ============================================================================
    // Configuration Tests
    // ============================================================================

    #[test]
    fn drop_down_alignment_bottom() {
        let dropdown =
            TestDropDown::new(Text::new("Click me"), Text::new("Dropdown content"), false)
                .alignment(Alignment::Bottom);

        assert_eq!(dropdown.alignment, Alignment::Bottom);
    }

    #[test]
    fn drop_down_alignment_start() {
        let dropdown =
            TestDropDown::new(Text::new("Click me"), Text::new("Dropdown content"), false)
                .alignment(Alignment::Start);

        assert_eq!(dropdown.alignment, Alignment::Start);
    }

    #[test]
    fn drop_down_alignment_end() {
        let dropdown =
            TestDropDown::new(Text::new("Click me"), Text::new("Dropdown content"), false)
                .alignment(Alignment::End);

        assert_eq!(dropdown.alignment, Alignment::End);
    }

    #[test]
    fn drop_down_different_widths() {
        let widths = [
            Length::Fill,
            Length::Shrink,
            Length::Fixed(100.0),
            Length::Fixed(500.0),
            Length::FillPortion(2),
        ];

        for width in widths {
            let underlay = Text::new("Click me");
            let overlay = Text::new("Dropdown content");

            let dropdown = TestDropDown::new(underlay, overlay, false).width(width);

            assert_eq!(dropdown.width, Some(width));
        }
    }

    #[test]
    fn drop_down_different_heights() {
        let heights = [
            Length::Fill,
            Length::Shrink,
            Length::Fixed(100.0),
            Length::Fixed(500.0),
            Length::FillPortion(2),
        ];

        for height in heights {
            let underlay = Text::new("Click me");
            let overlay = Text::new("Dropdown content");

            let dropdown = TestDropDown::new(underlay, overlay, false).height(height);

            assert_eq!(dropdown.height, height);
        }
    }

    #[test]
    fn drop_down_zero_offset() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown =
            TestDropDown::new(underlay, overlay, false).offset(Offset { x: 0.0, y: 0.0 });

        assert_eq!(dropdown.offset.x, 0.0);
        assert_eq!(dropdown.offset.y, 0.0);
    }

    #[test]
    fn drop_down_negative_offset() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown =
            TestDropDown::new(underlay, overlay, false).offset(Offset { x: -5.0, y: -10.0 });

        assert_eq!(dropdown.offset.x, -5.0);
        assert_eq!(dropdown.offset.y, -10.0);
    }

    #[test]
    fn drop_down_large_offset() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false).offset(Offset {
            x: 1000.0,
            y: 500.0,
        });

        assert_eq!(dropdown.offset.x, 1000.0);
        assert_eq!(dropdown.offset.y, 500.0);
    }

    // ============================================================================
    // Edge Case Tests
    // ============================================================================

    #[test]
    fn drop_down_with_empty_text() {
        let underlay = Text::new("");
        let overlay = Text::new("");

        let dropdown = TestDropDown::new(underlay, overlay, false);

        assert!(!dropdown.expanded);
    }

    #[test]
    fn drop_down_multiple_instances() {
        let dropdown1 = TestDropDown::new(Text::new("First"), Text::new("Overlay 1"), false);

        let dropdown2 = TestDropDown::new(Text::new("Second"), Text::new("Overlay 2"), true);

        assert!(!dropdown1.expanded);
        assert!(dropdown2.expanded);
    }

    #[test]
    fn drop_down_with_different_message_types() {
        let dropdown1 =
            TestDropDown::new(Text::new("Click me"), Text::new("Dropdown content"), false)
                .on_dismiss(TestMessage::Dismiss);

        let dropdown2 =
            TestDropDown::new(Text::new("Click me"), Text::new("Dropdown content"), false)
                .on_dismiss(TestMessage::Select(42));

        assert!(dropdown1.on_dismiss.is_some());
        assert!(dropdown2.on_dismiss.is_some());
    }

    #[test]
    fn drop_down_converts_to_element() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false);
        let _element: Element<'_, TestMessage, iced_widget::Theme, iced_widget::Renderer> =
            dropdown._boxed();
        // Just verify it compiles and converts
    }

    #[test]
    fn drop_down_default_offset_is_5() {
        let underlay = Text::new("Click me");
        let overlay = Text::new("Dropdown content");

        let dropdown = TestDropDown::new(underlay, overlay, false);

        // Default offset should be 5.0 (from Offset::from(5.0) in new())
        assert_eq!(dropdown.offset.x, 5.0);
        assert_eq!(dropdown.offset.y, 5.0);
    }
}
