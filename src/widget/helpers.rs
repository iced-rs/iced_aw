//! widget Helpers.
//!
//!
#[allow(unused_imports)]
use iced_core::{self, Color, Element, Padding, renderer};

#[cfg(feature = "number_input")]
use num_traits::bounds::Bounded;
#[allow(unused_imports)]
use std::{borrow::Cow, fmt::Display, hash::Hash, ops::RangeBounds};

/// Creates a vec of menu [`Item`]s
///
/// [`Item`]: crate::menu::Item
///
/// Syntax:
/// ```ignore
/// menu_items!(
///     (widget),
///     (widget, menu),
///     expression,
///     ...
/// )
/// ```
#[cfg(feature = "menu")]
#[macro_export]
macro_rules! menu_items {
    // base case
    (@process [$($output:expr,)*]) => {
        vec![$($output),*]
    };

    // rule for (widget, menu)
    (@process [$($output:expr,)*] ($i:expr, $m:expr) , $($rest:tt)*) => {
        $crate::menu_items!(@process [$($output,)* $crate::menu::Item::with_menu($i, $m),] $($rest)*)
    };
    (@process [$($output:expr,)*] ($i:expr, $m:expr)) => {
        $crate::menu_items!(@process [$($output,)* $crate::menu::Item::with_menu($i, $m),])
    };

    // rule for (widget)
    (@process [$($output:expr,)*] ($i:expr) , $($rest:tt)*) => {
        $crate::menu_items!(@process [$($output,)* $crate::menu::Item::new($i),] $($rest)*)
    };
    (@process [$($output:expr,)*] ($i:expr)) => {
        $crate::menu_items!(@process [$($output,)* $crate::menu::Item::new($i),])
    };

    // rule for expr
    (@process [$($output:expr,)*] $item:expr , $($rest:tt)*) => {
        $crate::menu_items!(@process [$($output,)* $item,] $($rest)*)
    };
    (@process [$($output:expr,)*] $item:expr) => {
        $crate::menu_items!(@process [$($output,)* $item,])
    };

    // entry point
    ($($input:tt)*) => {
        $crate::menu_items!(@process [] $($input)*)
    };
}

/// Creates a [`Menu`] with the given items.
///
/// [`Menu`]: crate::menu::Menu
///
/// Syntax:
/// ```ignore
/// menu!(
///     (widget),
///     (widget, menu),
///     expression,
///     ...
/// )
/// ```
#[cfg(feature = "menu")]
#[macro_export]
macro_rules! menu {
    ($($x:tt)+) => {
        $crate::menu::Menu::new( $crate::menu_items!( $($x)+ ) )
    }
}

/// Creates a [`MenuBar`] with the given children.
///
/// [`MenuBar`]: crate::menu::MenuBar
///
/// Syntax:
/// ```ignore
/// menu_bar!(
///     (widget),
///     (widget, menu),
///     expression,
///     ...
/// )
/// ```
#[cfg(feature = "menu")]
#[macro_export]
macro_rules! menu_bar {
    ($($input:tt)+) => (
        $crate::menu::MenuBar::new($crate::menu_items!( $($input)+ ))
    );
}

#[cfg(feature = "color_picker")]
/// Shortcut helper to create a [`ColorPicker`] Widget.
///
/// [`ColorPicker`]: crate::ColorPicker
pub fn color_picker<'a, Message, Theme, F>(
    show_picker: bool,
    color: Color,
    underlay: impl iced_core::Widget<Message, Theme, iced_widget::Renderer> + 'a,
    on_cancel: Message,
    on_submit: F,
) -> crate::ColorPicker<'a, Message, Theme>
where
    Message: 'a + Clone,
    Theme: 'a
        + crate::style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
    F: 'static + Fn(Color) -> Message,
{
    crate::ColorPicker::new(show_picker, color, underlay, on_cancel, on_submit)
}

#[cfg(feature = "color_picker")]
/// Shortcut helper to create a [`ColorPicker`] Widget with real-time color change callback.
///
/// [`ColorPicker`]: crate::ColorPicker
pub fn color_picker_with_change<'a, Message, Theme, F, G>(
    show_picker: bool,
    color: Color,
    underlay: impl iced_core::Widget<Message, Theme, iced_widget::Renderer> + 'a,
    on_cancel: Message,
    on_submit: F,
    on_color_change: G,
) -> crate::ColorPicker<'a, Message, Theme>
where
    Message: 'a + Clone,
    Theme: 'a
        + crate::style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
    F: 'static + Fn(Color) -> Message,
    G: 'static + Fn(Color) -> Message,
{
    crate::ColorPicker::new(show_picker, color, underlay, on_cancel, on_submit)
        .on_color_change(on_color_change)
}

#[cfg(feature = "date_picker")]
/// Shortcut helper to create a [`DatePicker`] Widget.
///
/// [`DatePicker`]: crate::DatePicker
pub fn date_picker<'a, Message, Theme, Renderer, F>(
    show_picker: bool,
    date: impl Into<crate::core::date::Date>,
    underlay: impl iced_core::Widget<Message, Theme, Renderer> + 'a,
    on_cancel: Message,
    on_submit: F,
) -> crate::DatePicker<'a, Message, Theme, Renderer>
where
    Message: 'static + Clone,
    Theme: 'static
        + crate::style::date_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog
        + iced_widget::container::Catalog,
    <Theme as iced_widget::button::Catalog>::Class<'a>:
        From<iced_widget::button::StyleFn<'a, Theme>>,
    <Theme as iced_widget::text::Catalog>::Class<'a>: From<iced_widget::text::StyleFn<'a, Theme>>,
    <Theme as iced_widget::container::Catalog>::Class<'a>:
        From<iced_widget::container::StyleFn<'a, Theme>>,
    Renderer: 'static + iced_core::text::Renderer,
    F: 'a + Fn(crate::core::date::Date) -> Message,
{
    crate::DatePicker::new(show_picker, date, underlay, on_cancel, on_submit)
}

#[cfg(feature = "time_picker")]
/// Shortcut helper to create a [`DatePicker`] Widget.
///
/// [`DatePicker`]: crate::DatePicker
pub fn time_picker<'a, Message, Theme, F>(
    show_picker: bool,
    time: impl Into<crate::core::time::Time>,
    underlay: impl iced_core::Widget<Message, Theme, iced_widget::Renderer> + 'a,
    on_cancel: Message,
    on_submit: F,
) -> crate::TimePicker<'a, Message, Theme>
where
    Message: 'a + Clone,
    Theme: 'a
        + crate::style::time_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
    F: 'static + Fn(crate::core::time::Time) -> Message,
{
    crate::TimePicker::new(show_picker, time, underlay, on_cancel, on_submit)
}

#[cfg(feature = "number_input")]
/// Shortcut helper to create a [`NumberInput`] Widget.
///
/// [`NumberInput`]: crate::NumberInput
#[must_use]
pub fn number_input<'a, T, Message, Theme, Renderer, F>(
    value: &T,
    bounds: impl RangeBounds<T>,
    on_change: F,
) -> crate::NumberInput<'a, T, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: 'a + iced_core::text::Renderer + 'static,
    Theme: 'a + crate::style::number_input::ExtendedCatalog + iced_widget::button::Catalog,
    <Theme as iced_widget::button::Catalog>::Class<'a>:
        From<iced_widget::button::StyleFn<'a, Theme>>,
    <Theme as iced_widget::text_input::Catalog>::Class<'a>:
        From<iced_widget::text_input::StyleFn<'a, Theme>>,
    F: 'a + Fn(T) -> Message + Copy,
    T: 'a
        + num_traits::Num
        + num_traits::NumAssignOps
        + PartialOrd
        + std::fmt::Display
        + std::str::FromStr
        + Copy
        + Bounded,
{
    crate::NumberInput::new(value, bounds, on_change)
}
