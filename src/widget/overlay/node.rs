//! A tree of laid out rectangles for the overlays that draw themselves.
//!
//! iced keeps the layout of widgets in their widget tree. The overlays of the
//! [`TimePicker`](crate::widget::TimePicker) and the
//! [`ColorPicker`](crate::widget::ColorPicker) lay out areas that are not
//! widgets (the clock, the color areas), so they keep their layout in a
//! [`Node`] tree of their own and look at it through a [`NodeLayout`].
#![allow(dead_code)]

use iced_core::{
    Alignment, Layout, Point, Rectangle, Size, Vector, Widget, layout::Limits, widget::Tree,
};

/// Lays out a widget, whose tree was diffed with it, and returns its layout as
/// a [`Node`] at the origin.
pub fn layout_widget<Message, Theme, Renderer>(
    widget: &mut (impl Widget<Message, Theme, Renderer> + ?Sized),
    tree: &mut Tree,
    renderer: &Renderer,
    limits: &Limits,
) -> Node {
    widget.layout(tree, renderer, limits);
    Node::from_tree(tree).move_to(Point::ORIGIN)
}

/// Lays out a widget that is only measured, in a tree of its own, and returns
/// its layout as a [`Node`] at the origin.
pub fn measure<Message, Theme, Renderer>(
    mut widget: impl Widget<Message, Theme, Renderer>,
    renderer: &Renderer,
    limits: &Limits,
) -> Node {
    let mut tree = Tree::new(&widget);
    tree.diff(&mut widget);
    layout_widget(&mut widget, &mut tree, renderer, limits)
}

/// A laid out rectangle, with laid out children placed relative to it.
#[derive(Debug, Clone, Default)]
pub struct Node {
    /// Where the node is, relative to its parent, and how large it is.
    bounds: Rectangle,
    /// The children of the node.
    children: Vec<Self>,
}

impl Node {
    /// A node of the given size, without children.
    pub(crate) fn new(size: Size) -> Self {
        Self::with_children(size, Vec::new())
    }

    /// A node of the given size, with the given children.
    pub(crate) fn with_children(size: Size, children: Vec<Self>) -> Self {
        Self {
            bounds: Rectangle::with_size(size),
            children,
        }
    }

    /// The layout iced stored in the tree of a widget, as a node.
    pub(crate) fn from_tree(tree: &Tree) -> Self {
        Self {
            bounds: Rectangle::new(Point::ORIGIN + tree.translation, tree.size),
            children: tree.children.iter().map(Self::from_tree).collect(),
        }
    }

    /// The size of the node.
    pub(crate) fn size(&self) -> Size {
        self.bounds.size()
    }

    /// Where the node is, relative to its parent, and how large it is.
    pub(crate) fn bounds(&self) -> Rectangle {
        self.bounds
    }

    /// The children of the node.
    pub(crate) fn children(&self) -> &[Self] {
        &self.children
    }

    /// Moves the node to the given position.
    #[must_use]
    pub(crate) fn move_to(mut self, position: impl Into<Point>) -> Self {
        self.move_to_mut(position);
        self
    }

    /// Moves the node to the given position.
    pub(crate) fn move_to_mut(&mut self, position: impl Into<Point>) {
        let position = position.into();
        self.bounds.x = position.x;
        self.bounds.y = position.y;
    }

    /// Moves the node by the given amount.
    #[must_use]
    pub(crate) fn translate(mut self, translation: impl Into<Vector>) -> Self {
        let translation = translation.into();
        self.bounds.x += translation.x;
        self.bounds.y += translation.y;
        self
    }

    /// Aligns the node in a space of the given size.
    #[must_use]
    pub(crate) fn align(mut self, horizontal: Alignment, vertical: Alignment, space: Size) -> Self {
        match horizontal {
            Alignment::Start => {}
            Alignment::Center => self.bounds.x += (space.width - self.bounds.width) / 2.0,
            Alignment::End => self.bounds.x += space.width - self.bounds.width,
        }

        match vertical {
            Alignment::Start => {}
            Alignment::Center => self.bounds.y += (space.height - self.bounds.height) / 2.0,
            Alignment::End => self.bounds.y += space.height - self.bounds.height,
        }

        self
    }

    /// Centers the node around the given position. If the node is over the
    /// given bounds, it is moved back to be fully visible.
    pub(crate) fn center_and_bounce(&mut self, position: Point, bounds: Size) {
        let size = self.size();

        self.move_to_mut(Point::new(
            (position.x - (size.width / 2.0)).max(0.0),
            (position.y - (size.height / 2.0)).max(0.0),
        ));

        let new_self_bounds = self.bounds();

        self.move_to_mut(Point::new(
            if new_self_bounds.x + new_self_bounds.width > bounds.width {
                (new_self_bounds.x - (new_self_bounds.width - (bounds.width - new_self_bounds.x)))
                    .max(0.0)
            } else {
                new_self_bounds.x
            },
            if new_self_bounds.y + new_self_bounds.height > bounds.height {
                (new_self_bounds.y - (new_self_bounds.height - (bounds.height - new_self_bounds.y)))
                    .max(0.0)
            } else {
                new_self_bounds.y
            },
        ));
    }
}

/// A [`Node`] placed in the window.
#[derive(Debug, Clone, Copy)]
pub struct NodeLayout<'a> {
    /// The node.
    node: &'a Node,
    /// Where the parent of the node is in the window.
    offset: Vector,
}

impl<'a> NodeLayout<'a> {
    /// The given node, placed in the window as it is.
    pub(crate) fn new(node: &'a Node) -> Self {
        Self {
            node,
            offset: Vector::ZERO,
        }
    }

    /// Where the node is in the window, and how large it is.
    pub(crate) fn bounds(&self) -> Rectangle {
        self.node.bounds + self.offset
    }

    /// Where the node is in the window.
    pub(crate) fn position(&self) -> Point {
        self.bounds().position()
    }

    /// The children of the node, placed in the window.
    pub(crate) fn children(
        self,
    ) -> impl DoubleEndedIterator<Item = NodeLayout<'a>> + ExactSizeIterator {
        let offset = self.offset + Vector::new(self.node.bounds.x, self.node.bounds.y);

        self.node
            .children
            .iter()
            .map(move |node| NodeLayout { node, offset })
    }

    /// The node as the [`Layout`] of a widget, whose own children are laid
    /// out in its widget tree.
    pub(crate) fn to_layout(self) -> Layout {
        let bounds = self.bounds();
        Layout::new(bounds.size()).move_to(bounds.position())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_within_bounds() {
        let mut node = Node::new(Size::new(100.0, 50.0));

        node.center_and_bounce(Point::new(200.0, 150.0), Size::new(400.0, 300.0));

        assert_eq!(node.bounds().position(), Point::new(150.0, 125.0));
    }

    #[test]
    fn bounce_right_and_bottom_edges() {
        let mut node = Node::new(Size::new(100.0, 50.0));

        node.center_and_bounce(Point::new(380.0, 285.0), Size::new(400.0, 300.0));

        assert_eq!(node.bounds().position(), Point::new(300.0, 250.0));
    }

    #[test]
    fn children_are_placed_relative_to_their_parent() {
        let child = Node::new(Size::new(10.0, 10.0)).move_to(Point::new(5.0, 6.0));
        let parent = Node::with_children(Size::new(50.0, 50.0), vec![child])
            .move_to(Point::new(100.0, 200.0));

        let layout = NodeLayout::new(&parent);
        let child = layout.children().next().map(|child| child.bounds());

        assert_eq!(
            child,
            Some(Rectangle::new(
                Point::new(105.0, 206.0),
                Size::new(10.0, 10.0)
            ))
        );
    }

    #[test]
    fn aligns_in_a_space() {
        let node = Node::new(Size::new(10.0, 10.0)).align(
            Alignment::Center,
            Alignment::End,
            Size::new(30.0, 40.0),
        );

        assert_eq!(node.bounds().position(), Point::new(10.0, 30.0));
    }
}
