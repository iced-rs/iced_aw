//! Glue between iced's [`Component`] and `iced_aw`'s widgets.
//!
//! The widgets of `iced_aw` that keep their own state (the [`NumberInput`],
//! [`DatePicker`], [`MenuBar`] and [`Sidebar`]) are written as iced
//! [`Component`]s: they turn their own events into messages in
//! [`Component::update`] and describe themselves with stock iced widgets in
//! [`Component::view`].
//!
//! Two pieces make that convenient:
//!
//! - [`Instance`] wraps a [`Component`] and turns it into a [`Widget`] the
//!   first time iced asks for it, so the widgets can still be placed directly
//!   in a layout, without the caller having to call
//!   [`component`](iced_widget::component).
//! - [`Slot`] holds a widget that belongs to the caller, like the underlay of
//!   the [`DatePicker`] or the items of a [`MenuBar`]. A [`Component`] builds a
//!   new view after every one of its events, but such a widget can't be built
//!   again. A [`Slot`] lends the widget to the current view with
//!   [`Slot::lend`], and gets it back when that view is dropped.
//!
//! [`NumberInput`]: crate::widget::NumberInput
//! [`DatePicker`]: crate::widget::DatePicker
//! [`MenuBar`]: crate::widget::menu::MenuBar
//! [`Sidebar`]: crate::widget::sidebar::Sidebar
#![allow(dead_code)]

use iced_core::{
    Element, Event, Layout, Length, Rectangle, Shell, Size, Vector, Widget, layout, mouse, overlay,
    renderer,
    widget::{self, Operation, Void, tree::Tree},
};
use iced_widget::Component;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::rc::Rc;

/// The stages of an [`Instance`].
enum Stage<'a, C, Message, Theme, Renderer> {
    /// The [`Component`] has not been asked for yet; it can still be changed.
    Pending(C),
    /// The [`Component`] is being turned into a widget.
    Building,
    /// The widget of the [`Component`].
    Ready(Element<'a, Message, Theme, Renderer>),
}

/// A [`Component`] that turns itself into a [`Widget`] when iced first asks
/// for it.
pub struct Instance<'a, C, Message, Theme, Renderer> {
    /// The [`Component`], or the widget it was turned into.
    stage: RefCell<Stage<'a, C, Message, Theme, Renderer>>,
    /// Turns the [`Component`] into its widget.
    build: fn(C) -> Element<'a, Message, Theme, Renderer>,
}

impl<'a, C, Message, Theme, Renderer> Instance<'a, C, Message, Theme, Renderer>
where
    C: Component<'a, Message, Theme, Renderer> + 'a,
    Message: 'a,
    Theme: 'a,
    Renderer: 'a,
{
    /// Wraps the given [`Component`].
    pub(crate) fn new(component: C) -> Self {
        Self::with(component, |component| {
            iced_widget::component(component)._boxed()
        })
    }
}

impl<'a, C, Message, Theme, Renderer> Instance<'a, C, Message, Theme, Renderer> {
    /// Wraps the given configuration, which `build` turns into a widget
    /// when iced first asks for it.
    pub(crate) fn with(config: C, build: fn(C) -> Element<'a, Message, Theme, Renderer>) -> Self {
        Self {
            stage: RefCell::new(Stage::Pending(config)),
            build,
        }
    }

    /// The [`Component`], to be changed before it is used.
    ///
    /// # Panics
    /// If iced has already used it.
    pub(crate) fn component_mut(&mut self) -> &mut C {
        match self.stage.get_mut() {
            Stage::Pending(component) => component,
            Stage::Building | Stage::Ready(_) => {
                unreachable!("a component can't be changed after it is shown")
            }
        }
    }

    /// The [`Component`], if iced has not used it yet.
    pub(crate) fn component(&self) -> Option<Ref<'_, C>> {
        Ref::filter_map(self.stage.borrow(), |stage| match stage {
            Stage::Pending(component) => Some(component),
            Stage::Building | Stage::Ready(_) => None,
        })
        .ok()
    }

    /// Turns the [`Component`] into its widget, if it is not one yet.
    fn build(&self) {
        let mut stage = self.stage.borrow_mut();

        if let Stage::Pending(_) = &*stage
            && let Stage::Pending(component) = std::mem::replace(&mut *stage, Stage::Building)
        {
            *stage = Stage::Ready((self.build)(component));
        }
    }

    /// The widget of the [`Component`].
    fn widget(&self) -> Ref<'_, Element<'a, Message, Theme, Renderer>> {
        self.build();

        Ref::map(self.stage.borrow(), |stage| match stage {
            Stage::Ready(element) => element,
            Stage::Pending(_) | Stage::Building => unreachable!("the component was just built"),
        })
    }

    /// The widget of the [`Component`].
    fn widget_mut(&mut self) -> &mut Element<'a, Message, Theme, Renderer> {
        self.build();

        match self.stage.get_mut() {
            Stage::Ready(element) => element,
            Stage::Pending(_) | Stage::Building => unreachable!("the component was just built"),
        }
    }
}

impl<C, Message, Theme, Renderer> widget::Meta for Instance<'_, C, Message, Theme, Renderer> {}

impl<C, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Instance<'_, C, Message, Theme, Renderer>
{
    fn size(&self) -> Size<Length> {
        self.widget().size()
    }

    fn tag(&self) -> widget::tree::Tag {
        self.widget().tag()
    }

    fn state(&self) -> widget::tree::State {
        self.widget().state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        self.widget_mut().diff(tree);
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.widget_mut().layout(tree, renderer, limits);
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
        self.widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.widget_mut()
            .operate(tree, layout, viewport, renderer, operation);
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
        self.widget_mut()
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.widget_mut()
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

/// Implements [`Widget`] for a newtype around an [`Instance`] by forwarding
/// every method to it.
#[allow(unused_macros)]
macro_rules! forward_widget {
    (
        impl[$($generics:tt)*] $ty:ty => <$message:ty, $theme:ty, $renderer:ty>
        where [$($bounds:tt)*]
    ) => {
        impl<$($generics)*> ::iced_core::widget::Meta for $ty where $($bounds)* {}

        impl<$($generics)*> ::iced_core::Widget<$message, $theme, $renderer> for $ty
        where
            $($bounds)*
        {
            fn size(&self) -> ::iced_core::Size<::iced_core::Length> {
                self.instance.size()
            }

            fn tag(&self) -> ::iced_core::widget::tree::Tag {
                self.instance.tag()
            }

            fn state(&self) -> ::iced_core::widget::tree::State {
                self.instance.state()
            }

            fn diff(&mut self, tree: &mut ::iced_core::widget::Tree) {
                self.instance.diff(tree);
            }

            fn layout(
                &mut self,
                tree: &mut ::iced_core::widget::Tree,
                renderer: &$renderer,
                limits: &::iced_core::layout::Limits,
            ) {
                self.instance.layout(tree, renderer, limits);
            }

            fn draw(
                &self,
                tree: &::iced_core::widget::Tree,
                renderer: &mut $renderer,
                theme: &$theme,
                style: &::iced_core::renderer::Style,
                layout: ::iced_core::Layout,
                cursor: ::iced_core::mouse::Cursor,
                viewport: &::iced_core::Rectangle,
            ) {
                self.instance
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            }

            fn operate(
                &mut self,
                tree: &mut ::iced_core::widget::Tree,
                layout: ::iced_core::Layout,
                viewport: &::iced_core::Rectangle,
                renderer: &$renderer,
                operation: &mut dyn ::iced_core::widget::Operation,
            ) {
                self.instance
                    .operate(tree, layout, viewport, renderer, operation);
            }

            fn update(
                &mut self,
                tree: &mut ::iced_core::widget::Tree,
                event: &::iced_core::Event,
                layout: ::iced_core::Layout,
                cursor: ::iced_core::mouse::Cursor,
                renderer: &$renderer,
                shell: &mut ::iced_core::Shell<'_, $message>,
                viewport: &::iced_core::Rectangle,
            ) {
                self.instance
                    .update(tree, event, layout, cursor, renderer, shell, viewport);
            }

            fn mouse_interaction(
                &self,
                tree: &::iced_core::widget::Tree,
                layout: ::iced_core::Layout,
                cursor: ::iced_core::mouse::Cursor,
                viewport: &::iced_core::Rectangle,
                renderer: &$renderer,
            ) -> ::iced_core::mouse::Interaction {
                self.instance
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            }

            fn overlay<'overlay>(
                &'overlay mut self,
                tree: &'overlay mut ::iced_core::widget::Tree,
                layout: ::iced_core::Layout,
                renderer: &$renderer,
                viewport: &::iced_core::Rectangle,
                translation: ::iced_core::Vector,
                window: ::iced_core::Size,
            ) -> Vec<::iced_core::overlay::Element<'overlay, $message, $theme, $renderer>> {
                self.instance
                    .overlay(tree, layout, renderer, viewport, translation, window)
            }
        }
    };
}

#[allow(unused_imports)]
pub(crate) use forward_widget;

/// What a [`Slot`] and the widgets it lends share.
struct Shared<'a, Message, Theme, Renderer> {
    /// The widget, while nobody borrows it.
    widget: RefCell<Option<Element<'a, Message, Theme, Renderer>>>,
    /// The size of the widget, which can be asked for while it is lent.
    size: Size<Length>,
}

/// Holds a widget that belongs to the caller of a [`Component`] and lends it
/// to each view of the [`Component`].
pub struct Slot<'a, Message, Theme, Renderer> {
    /// The widget and its size.
    shared: Rc<Shared<'a, Message, Theme, Renderer>>,
}

impl<'a, Message, Theme, Renderer> Slot<'a, Message, Theme, Renderer> {
    /// Keeps the given widget.
    pub(crate) fn new(widget: impl Widget<Message, Theme, Renderer> + 'a) -> Self {
        let size = widget.size();

        Self {
            shared: Rc::new(Shared {
                widget: RefCell::new(Some(widget._boxed())),
                size,
            }),
        }
    }

    /// Keeps the given widget, already boxed.
    pub(crate) fn from_element(element: Element<'a, Message, Theme, Renderer>) -> Self {
        let size = element.size();

        Self {
            shared: Rc::new(Shared {
                widget: RefCell::new(Some(element)),
                size,
            }),
        }
    }

    /// The size of the widget.
    pub(crate) fn size(&self) -> Size<Length> {
        self.shared.size
    }

    /// Lends the widget to a view.
    ///
    /// The widget is taken out of the [`Slot`] the first time iced uses the
    /// returned [`Lent`], so a new view can borrow it while the previous view
    /// still exists; it goes back to the [`Slot`] when the [`Lent`] is dropped.
    pub(crate) fn lend(&self) -> Lent<'a, Message, Theme, Renderer> {
        Lent {
            shared: Rc::clone(&self.shared),
            widget: RefCell::new(None),
            is_borrowed: Cell::new(false),
        }
    }
}

/// A widget borrowed from a [`Slot`].
pub struct Lent<'a, Message, Theme, Renderer> {
    /// The [`Slot`] the widget belongs to.
    shared: Rc<Shared<'a, Message, Theme, Renderer>>,
    /// The widget, once it is taken from the [`Slot`].
    widget: RefCell<Option<Element<'a, Message, Theme, Renderer>>>,
    /// Whether [`Lent::widget`] holds the widget of the [`Slot`], rather than
    /// a stand-in.
    is_borrowed: Cell<bool>,
}

impl<'a, Message, Theme, Renderer> Lent<'a, Message, Theme, Renderer> {
    /// Takes the widget from the [`Slot`], if this has not happened yet.
    ///
    /// If another view still has the widget, a [`Void`] stands in for it.
    fn take(&self) -> RefMut<'_, Option<Element<'a, Message, Theme, Renderer>>> {
        let mut widget = self.widget.borrow_mut();

        if widget.is_none() {
            let borrowed = self.shared.widget.borrow_mut().take();
            self.is_borrowed.set(borrowed.is_some());
            *widget = Some(borrowed.unwrap_or_else(|| Void._boxed()));
        }

        widget
    }

    /// The borrowed widget.
    fn widget(&self) -> Ref<'_, Element<'a, Message, Theme, Renderer>> {
        drop(self.take());

        Ref::map(self.widget.borrow(), |widget| {
            widget
                .as_ref()
                .unwrap_or_else(|| unreachable!("the widget was just taken"))
        })
    }

    /// The borrowed widget.
    fn widget_mut(&mut self) -> &mut Element<'a, Message, Theme, Renderer> {
        drop(self.take());

        self.widget
            .get_mut()
            .as_mut()
            .unwrap_or_else(|| unreachable!("the widget was just taken"))
    }
}

impl<Message, Theme, Renderer> Drop for Lent<'_, Message, Theme, Renderer> {
    fn drop(&mut self) {
        if self.is_borrowed.get()
            && let Some(widget) = self.widget.get_mut().take()
        {
            *self.shared.widget.borrow_mut() = Some(widget);
        }
    }
}

impl<Message, Theme, Renderer> widget::Meta for Lent<'_, Message, Theme, Renderer> {}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Lent<'_, Message, Theme, Renderer>
{
    fn size(&self) -> Size<Length> {
        self.shared.size
    }

    fn tag(&self) -> widget::tree::Tag {
        self.widget().tag()
    }

    fn state(&self) -> widget::tree::State {
        self.widget().state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        self.widget_mut().diff(tree);
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.widget_mut().layout(tree, renderer, limits);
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
        self.widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.widget_mut()
            .operate(tree, layout, viewport, renderer, operation);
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
        self.widget_mut()
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.widget_mut()
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_widget::space;

    type Slot = super::Slot<'static, (), iced_widget::Theme, iced_widget::Renderer>;

    #[test]
    fn slot_keeps_the_size_of_its_widget() {
        let slot = Slot::new(space().width(Length::Fill).height(20));

        assert_eq!(slot.size(), Size::new(Length::Fill, Length::Fixed(20.0)));
        assert_eq!(slot.lend().size(), slot.size());
    }

    #[test]
    fn a_widget_goes_back_to_its_slot() {
        let slot = Slot::new(space());

        let first = slot.lend();
        let _ = first.tag();
        assert!(slot.shared.widget.borrow().is_none());

        drop(first);
        assert!(slot.shared.widget.borrow().is_some());
    }

    #[test]
    fn a_second_view_waits_for_the_first() {
        let slot = Slot::new(space());

        let first = slot.lend();
        let second = slot.lend();

        // A new view is built before the previous one is dropped; it only
        // takes the widget once iced uses it.
        let _ = first.tag();
        drop(first);
        let _ = second.tag();

        assert!(second.is_borrowed.get());
    }
}
