//! [`Item`] and [`Menu`]
use crate::style::menu_bar::Catalog;
use iced_core::{Element, Length, Padding, Pixels, Widget};

/// A list of [`Item`]s, shown when its parent [`Item`] is opened.
#[must_use]
#[allow(missing_debug_implementations)]
pub struct Menu<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The items of the [`Menu`].
    pub(super) items: Vec<Item<'a, Message, Theme, Renderer>>,
    /// The space between the items.
    pub(super) spacing: Pixels,
    /// The width of the [`Menu`].
    pub(super) width: Length,
    /// The space between the [`Menu`] and its parent [`Item`].
    pub(super) offset: f32,
    /// The padding around the items.
    pub(super) padding: Padding,
    /// Whether clicking one of the items closes the menus.
    pub(super) close_on_item_click: Option<bool>,
    /// Whether clicking outside of the menus closes them.
    pub(super) close_on_background_click: Option<bool>,
}

impl<'a, Message, Theme, Renderer> Menu<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// Creates a [`Menu`] with the given items.
    pub fn new(items: Vec<Item<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            items,
            spacing: Pixels::ZERO,
            width: Length::Fit,
            offset: 0.0,
            padding: Padding::new(5.0),
            close_on_item_click: None,
            close_on_background_click: None,
        }
    }

    /// Sets the width of the [`Menu`].
    ///
    /// The items are as wide as the widest of them, unless the width is
    /// [`Length::Fixed`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the spacing of the [`Menu`].
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into();
        self
    }

    /// The offset from the menu's parent item.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// Sets the padding of the [`Menu`].
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the close on item click option of the [`Menu`].
    pub fn close_on_item_click(mut self, value: bool) -> Self {
        self.close_on_item_click = Some(value);
        self
    }

    /// Sets the close on background click option of the [`Menu`].
    pub fn close_on_background_click(mut self, value: bool) -> Self {
        self.close_on_background_click = Some(value);
        self
    }
}

/// Item inside a [`Menu`]
#[must_use]
#[allow(missing_debug_implementations)]
pub struct Item<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The widget of the [`Item`].
    pub(super) widget: Element<'a, Message, Theme, Renderer>,
    /// The [`Menu`] opened by the [`Item`].
    pub(super) menu: Option<Box<Menu<'a, Message, Theme, Renderer>>>,
    /// Whether clicking the [`Item`] closes the menus.
    pub(super) close_on_click: Option<bool>,
}

impl<'a, Message, Theme, Renderer> Item<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// Creates an [`Item`] with the given widget.
    pub fn new(item: impl Widget<Message, Theme, Renderer> + 'a) -> Self {
        Self {
            widget: item._boxed(),
            menu: None,
            close_on_click: None,
        }
    }

    /// Creates an [`Item`] with the given widget and menu.
    pub fn with_menu(
        item: impl Widget<Message, Theme, Renderer> + 'a,
        menu: Menu<'a, Message, Theme, Renderer>,
    ) -> Self {
        Self {
            widget: item._boxed(),
            menu: Some(Box::new(menu)),
            close_on_click: None,
        }
    }

    /// Sets the close on click option of the [`Item`].
    pub fn close_on_click(mut self, close_on_click: bool) -> Self {
        self.close_on_click = Some(close_on_click);
        self
    }
}
