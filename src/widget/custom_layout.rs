//! A container widget that allows you to specify the layout of its children.

use iced_core::{Length, Rectangle, Size, Widget};

#[allow(unused_imports)]
pub use iced_core::{Renderer, layout::Limits, widget::Tree};

/// The function that lays out the children of a [`CustomLayout`].
///
/// It is given the children, their trees, the renderer and the limits of the
/// [`CustomLayout`]. It lays out each child with
/// [`Widget::layout`](iced_core::Widget::layout), which stores the size of
/// the child in its tree, moves the child by setting the `translation` of its
/// tree, and returns the size of the [`CustomLayout`].
type LayoutFn<'a, Message, Theme, Renderer> = Box<
    dyn Fn(
            &mut [iced_core::Element<'a, Message, Theme, Renderer>],
            &mut [Tree],
            &Renderer,
            &Limits,
        ) -> Size
        + 'a,
>;

/// A container widget that allows you to specify the layout of its children.
pub struct CustomLayout<'a, Message, Theme, Renderer> {
    elements: Vec<iced_core::Element<'a, Message, Theme, Renderer>>,
    width: Length,
    height: Length,
    layout: LayoutFn<'a, Message, Theme, Renderer>,
}

impl<'b, Message, Theme, Renderer: iced_core::Renderer> CustomLayout<'b, Message, Theme, Renderer> {
    /// Creates a new [`CustomLayout`].
    ///
    /// The `layout` function lays out each child with
    /// [`Widget::layout`], which stores the size
    /// of the child in its tree, places the child by setting the
    /// `translation` of its tree, and returns the size of the
    /// [`CustomLayout`].
    pub fn new(
        elements: Vec<iced_core::Element<'b, Message, Theme, Renderer>>,
        layout: impl Fn(
            &mut [iced_core::Element<'b, Message, Theme, Renderer>],
            &mut [Tree],
            &Renderer,
            &Limits,
        ) -> Size
        + 'b,
    ) -> Self {
        Self {
            elements,
            width: Length::Shrink,
            height: Length::Shrink,
            layout: Box::new(layout),
        }
    }

    /// Sets the width of the [`CustomLayout`]
    #[must_use]
    pub fn width(mut self, length: impl Into<Length>) -> Self {
        self.width = length.into();
        self
    }

    /// Sets the height of the [`CustomLayout`]
    #[must_use]
    pub fn height(mut self, length: impl Into<Length>) -> Self {
        self.height = length.into();
        self
    }
}

impl<Message, Theme, Renderer> iced_core::widget::Meta
    for CustomLayout<'_, Message, Theme, Renderer>
{
}

impl<Message, Theme, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for CustomLayout<'_, Message, Theme, Renderer>
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) {
        tree.size = (self.layout)(&mut self.elements, &mut tree.children, renderer, limits);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced_core::renderer::Style,
        layout: iced_core::Layout,
        cursor: iced_core::mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((layout, state), element) in layout.iter(&tree.children).zip(&self.elements) {
            element.draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut self.elements);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: iced_core::Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            for ((layout, state), element) in layout
                .iter_mut(&mut tree.children)
                .zip(self.elements.iter_mut())
            {
                element.operate(state, layout, viewport, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced_core::Event,
        layout: iced_core::Layout,
        cursor: iced_core::mouse::Cursor,
        renderer: &Renderer,
        shell: &mut iced_core::Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        for ((layout, state), element) in layout
            .iter_mut(&mut tree.children)
            .zip(self.elements.iter_mut())
        {
            element.update(state, event, layout, cursor, renderer, shell, viewport);
        }
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: iced_core::Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: iced_core::Vector,
        window: Size,
    ) -> Vec<iced_core::overlay::Element<'a, Message, Theme, Renderer>> {
        iced_core::overlay::from_children(
            &mut self.elements,
            tree,
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: iced_core::Layout,
        cursor: iced_core::mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> iced_core::mouse::Interaction {
        layout
            .iter(&tree.children)
            .zip(&self.elements)
            .map(|((layout, state), child)| {
                child.mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct TestMessage;

    type TestCustomLayout<'a> =
        CustomLayout<'a, TestMessage, iced_widget::Theme, iced_widget::Renderer>;

    fn simple_layout_fn(
        _elements: &mut [iced_core::Element<
            '_,
            TestMessage,
            iced_widget::Theme,
            iced_widget::Renderer,
        >],
        _trees: &mut [Tree],
        _renderer: &iced_widget::Renderer,
        limits: &Limits,
    ) -> Size {
        limits.resolve(Length::Shrink, Length::Shrink, Size::ZERO)
    }

    #[test]
    fn custom_layout_new_has_default_values() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn);

        assert_eq!(layout.width, Length::Shrink);
        assert_eq!(layout.height, Length::Shrink);
        assert_eq!(layout.elements.len(), 0);
    }

    #[test]
    fn custom_layout_width_sets_value() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn).width(200);
        assert_eq!(layout.width, Length::Fixed(200.0));
    }

    #[test]
    fn custom_layout_width_fill_sets_value() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn).width(Length::Fill);
        assert_eq!(layout.width, Length::Fill);
    }

    #[test]
    fn custom_layout_height_sets_value() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn).height(100);
        assert_eq!(layout.height, Length::Fixed(100.0));
    }

    #[test]
    fn custom_layout_height_shrink_sets_value() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn).height(Length::Shrink);
        assert_eq!(layout.height, Length::Shrink);
    }

    #[test]
    fn custom_layout_size_method_returns_correct_size() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn)
            .width(150)
            .height(75);

        let size = Widget::<TestMessage, iced_widget::Theme, iced_widget::Renderer>::size(&layout);
        assert_eq!(size.width, Length::Fixed(150.0));
        assert_eq!(size.height, Length::Fixed(75.0));
    }

    #[test]
    fn custom_layout_chaining_methods() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn)
            .width(200)
            .height(100);

        assert_eq!(layout.width, Length::Fixed(200.0));
        assert_eq!(layout.height, Length::Fixed(100.0));
    }

    #[test]
    fn custom_layout_with_elements() {
        let elements = vec![
            iced_core::Widget::_boxed(iced_widget::text::Text::new("Element 1")),
            iced_core::Widget::_boxed(iced_widget::text::Text::new("Element 2")),
        ];
        let layout = TestCustomLayout::new(elements, simple_layout_fn);

        assert_eq!(layout.elements.len(), 2);
    }

    #[test]
    fn custom_layout_children_count_matches_elements() {
        let elements = vec![
            iced_core::Widget::_boxed(iced_widget::text::Text::new("Element 1")),
            iced_core::Widget::_boxed(iced_widget::text::Text::new("Element 2")),
            iced_core::Widget::_boxed(iced_widget::text::Text::new("Element 3")),
        ];
        let mut layout = TestCustomLayout::new(elements, simple_layout_fn);

        let children = {
            let mut tree = Tree::new(&layout);

            layout.diff(&mut tree);

            tree.children
        };

        assert_eq!(children.len(), 3);
    }

    #[test]
    fn custom_layout_empty_elements() {
        let mut layout = TestCustomLayout::new(vec![], simple_layout_fn);

        let children = {
            let mut tree = Tree::new(&layout);

            layout.diff(&mut tree);

            tree.children
        };

        assert_eq!(children.len(), 0);
    }

    #[test]
    fn custom_layout_length_fillportion() {
        let layout = TestCustomLayout::new(vec![], simple_layout_fn)
            .width(Length::FillPortion(2))
            .height(Length::FillPortion(3));

        assert_eq!(layout.width, Length::FillPortion(2));
        assert_eq!(layout.height, Length::FillPortion(3));
    }
}
