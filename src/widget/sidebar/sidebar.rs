//! There are two options available: [`Sidebar`] and [`SidebarWithContent`].
//!
//! [`Sidebar`] is used to displays a sidebar for selecting content to be displayed, and the
//! sidebar is normally to a side of displayed content. You have to manage the logic to show
//! the content by yourself. Mainly used to customize the sidebar, the content, or both.
//!
//! [`SidebarWithContent`] is a single widget containing both the sidebar and content area,
//! and it manages the displaying of the content.
//!
//! The [`Sidebar`] is an iced [`Component`]: a column of stock tab
//! [`button`](fn@iced_widget::button)s, whose presses it turns into the messages of the application.

use crate::{
    ICED_AW_FONT, iced_aw_font,
    style::sidebar::{Catalog, Status, Style, StyleFn},
    widget::{
        CustomLayout,
        component::{Instance, forward_widget},
    },
};
use iced_core::{
    Alignment, Border, Color, Element, Font, Length, Padding, Pixels, Size, Vector, Widget,
    alignment, layout::Limits, renderer, text::Shaping,
};
use iced_widget::{
    Component, Row, Text, button, container, row, space,
    text::{self, LineHeight},
};
use std::{cell::Cell, rc::Rc};

/// The default icon size.
const DEFAULT_ICON_SIZE: f32 = 16.0;
/// The default text size.
const DEFAULT_TEXT_SIZE: f32 = 16.0;
/// The default size of the close icon.
const DEFAULT_CLOSE_SIZE: f32 = 16.0;
/// The default padding between the tabs.
const DEFAULT_PADDING: Padding = Padding::new(1.0);
/// The default spacing around the tabs.
const DEFAULT_SPACING: Pixels = Pixels::ZERO;

/// A [`TabLabel`] showing an icon and/or a text on a tab
/// on a [`Sidebar`].
#[allow(missing_debug_implementations)]
#[derive(Clone, Hash)]
pub enum TabLabel {
    /// A [`TabLabel`] showing only an icon on the tab.
    Icon(char),

    /// A [`TabLabel`] showing only a text on the tab.
    Text(String),

    /// A [`TabLabel`] showing an icon and a text on the tab.
    IconText(char, String),
}

#[derive(Clone, Copy, Default)]
/// The [`Position`] of the icon relative to text, this enum is only relative if
/// [`TabLabel::IconText`] is used.
pub enum Position {
    /// Icon is placed at the start position.
    #[default]
    Start,
    /// Icon is placed at the end position.
    End,
}

//
//
// ------ Just the sidebar.
//
//

/// A sidebar to show tabs.
///
/// # Example
/// ```ignore
/// # use iced_aw::sidebar::{TabLabel, Sidebar};
/// #
/// #[derive(Debug, Clone)]
/// enum Message {
///     TabSelected(TabId),
/// }
///
/// #[derive(PartialEq, Hash)]
/// enum TabId {
///    One,
///    Two,
///    Three,
/// }
///
/// let sidebar = Sidebar::new(
///     Message::TabSelected,
/// )
/// .push(TabId::One, TabLabel::Text(String::from("One")))
/// .push(TabId::Two, TabLabel::Text(String::from("Two")))
/// .push(TabId::Three, TabLabel::Text(String::from("Three")))
/// .set_active_tab(&TabId::One);
/// ```
#[allow(missing_debug_implementations)]
pub struct Sidebar<'a, Message, TabId, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer>
where
    Theme: Catalog,
{
    /// The [`Component`] that makes up the [`Sidebar`].
    instance: Instance<'a, Tabs<'a, Message, TabId, Theme>, Message, Theme, Renderer>,
}

/// The [`Component`] behind a [`Sidebar`].
struct Tabs<'a, Message, TabId, Theme>
where
    Theme: Catalog,
{
    /// The index of the active tab.
    active_tab: usize,
    /// The labels of the tabs.
    tab_labels: Vec<TabLabel>,
    /// The ids of the tabs.
    tab_indices: Vec<TabId>,
    /// How the labels are aligned in their tabs.
    label_alignment: Alignment,
    /// Produces the message for a selected tab.
    on_select: Box<dyn Fn(TabId) -> Message>,
    /// Produces the message for a closed tab.
    on_close: Option<Box<dyn Fn(TabId) -> Message>>,
    /// The width of the [`Sidebar`].
    width: Length,
    /// The height of the [`Sidebar`].
    height: Length,
    /// The height of each tab.
    tab_height: Length,
    /// The size of the icons.
    icon_size: f32,
    /// The size of the text.
    text_size: f32,
    /// The size of the close icon.
    close_size: f32,
    /// The padding of each tab.
    padding: Padding,
    /// The space between the tabs.
    spacing: Pixels,
    /// The font of the icons.
    font: Option<Font>,
    /// The font of the text.
    text_font: Option<Font>,
    /// The style class, shared with the style functions.
    class: Rc<<Theme as Catalog>::Class<'a>>,
    /// Where the icon is placed next to the text.
    position: Position,
    /// Where the close icon is placed.
    close_position: Position,
}

/// A press on a tab of a [`Sidebar`].
#[derive(Debug, Clone, Copy)]
enum Press {
    /// The tab with this index was selected.
    Select(usize),
    /// The close icon of the tab with this index was pressed.
    Close(usize),
}

impl<'a, Message, TabId, Theme, Renderer> Sidebar<'a, Message, TabId, Theme, Renderer>
where
    Message: 'a,
    Renderer: 'a + renderer::Renderer + iced_core::text::Renderer,
    Theme: 'a + Catalog + text::Catalog + button::Catalog + container::Catalog,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    TabId: 'a + Eq + Clone,
{
    /// Creates a new [`Sidebar`] with the index of the selected tab and a specified
    /// message which will be send when a tab is selected by the user.
    ///
    /// It expects:
    ///     * the index of the currently active tab.
    ///     * the function that will be called if a tab is selected by the user.
    ///         It takes the index of the selected tab.
    pub fn new<F>(on_select: F) -> Self
    where
        F: 'static + Fn(TabId) -> Message,
    {
        Self::with_tab_labels(Vec::new(), on_select)
    }

    /// Similar to `new` but with a given Vector of the [`TabLabel`]s.
    ///
    /// It expects:
    ///     * the index of the currently active tab.
    ///     * a vector containing the [`TabLabel`]s of the [`Sidebar`].
    ///     * the function that will be called if a tab is selected by the user.
    ///         It takes the index of the selected tab.
    pub fn with_tab_labels<F>(tab_labels: Vec<(TabId, TabLabel)>, on_select: F) -> Self
    where
        F: 'static + Fn(TabId) -> Message,
    {
        Self {
            instance: Instance::new(Tabs {
                active_tab: 0,
                tab_indices: tab_labels.iter().map(|(id, _)| id.clone()).collect(),
                tab_labels: tab_labels.into_iter().map(|(_, label)| label).collect(),
                label_alignment: Alignment::Start,
                on_select: Box::new(on_select),
                on_close: None,
                width: Length::Fit,
                height: Length::Fill,
                tab_height: Length::Fit,
                icon_size: DEFAULT_ICON_SIZE,
                text_size: DEFAULT_TEXT_SIZE,
                close_size: DEFAULT_CLOSE_SIZE,
                padding: DEFAULT_PADDING,
                spacing: DEFAULT_SPACING,
                font: None,
                text_font: None,
                class: Rc::new(<Theme as Catalog>::default()),
                position: Position::Start,
                close_position: Position::End,
            }),
        }
    }
}

impl<'a, Message, TabId, Theme, Renderer> Sidebar<'a, Message, TabId, Theme, Renderer>
where
    Theme: Catalog,
    TabId: Eq + Clone,
{
    /// The [`Component`] behind the [`Sidebar`].
    fn tabs(&mut self) -> &mut Tabs<'a, Message, TabId, Theme> {
        self.instance.component_mut()
    }

    /// Reads the [`Component`] behind the [`Sidebar`].
    fn read<T>(&self, read: impl FnOnce(&Tabs<'a, Message, TabId, Theme>) -> T) -> T {
        read(
            &self
                .instance
                .component()
                .expect("a sidebar can't be read after it is shown"),
        )
    }

    /// Sets the alignment of the tabs for the [`Sidebar`].
    #[must_use]
    pub fn align_tabs(mut self, align: Alignment) -> Self {
        self.tabs().label_alignment = align;
        self
    }

    /// Sets the size of the close icon of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn close_size(mut self, close_size: f32) -> Self {
        self.tabs().close_size = close_size;
        self
    }

    /// Gets the id of the currently active tab on the [`Sidebar`].
    #[must_use]
    pub fn get_active_tab_id(&self) -> Option<TabId> {
        self.read(|tabs| tabs.tab_indices.get(tabs.active_tab).cloned())
    }

    /// Gets the index of the currently active tab on the [`Sidebar`].
    #[must_use]
    pub fn get_active_tab_idx(&self) -> usize {
        self.read(|tabs| tabs.active_tab)
    }

    /// Gets the width of the [`Sidebar`].
    #[must_use]
    pub fn get_height(&self) -> Length {
        self.read(|tabs| tabs.height)
    }

    /// Gets the width of the [`Sidebar`].
    #[must_use]
    pub fn get_width(&self) -> Length {
        self.read(|tabs| tabs.width)
    }

    /// Sets the height of the [`Sidebar`].
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.tabs().height = height.into();
        self
    }

    /// Sets the font of the icons of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn icon_font(mut self, font: Font) -> Self {
        self.tabs().font = Some(font);
        self
    }

    /// Sets the icon size of the [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.tabs().icon_size = icon_size;
        self
    }

    /// Sets the message that will be produced when the close icon of a tab
    /// on the [`Sidebar`] is pressed.
    ///
    /// Setting this enables the drawing of a close icon on the tabs.
    #[must_use]
    pub fn on_close<F>(mut self, on_close: F) -> Self
    where
        F: 'static + Fn(TabId) -> Message,
    {
        self.tabs().on_close = Some(Box::new(on_close));
        self
    }

    /// Sets the padding of the tabs of the [`Sidebar`].
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.tabs().padding = padding.into();
        self
    }

    /// Pushes a [`TabLabel`] to the [`Sidebar`].
    #[must_use]
    pub fn push(mut self, id: TabId, tab_label: TabLabel) -> Self {
        let tabs = self.tabs();
        tabs.tab_labels.push(tab_label);
        tabs.tab_indices.push(id);
        self
    }

    /// Gets the amount of tabs on the [`Sidebar`].
    #[must_use]
    pub fn size(&self) -> usize {
        self.read(|tabs| tabs.tab_indices.len())
    }

    /// Sets the spacing between the tabs of the [`Sidebar`].
    #[must_use]
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.tabs().spacing = spacing.into();
        self
    }

    /// Sets the font of the text of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn text_font(mut self, text_font: Font) -> Self {
        self.tabs().text_font = Some(text_font);
        self
    }

    /// Sets the text size of the [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn text_size(mut self, text_size: f32) -> Self {
        self.tabs().text_size = text_size;
        self
    }

    /// Sets the height of a tab on the [`Sidebar`].
    #[must_use]
    pub fn tab_height(mut self, height: Length) -> Self {
        self.tabs().tab_height = height;
        self
    }

    /// Sets up the active tab on the [`Sidebar`].
    #[must_use]
    pub fn set_active_tab(mut self, active_tab: &TabId) -> Self {
        let tabs = self.tabs();
        tabs.active_tab = tabs
            .tab_indices
            .iter()
            .position(|id| id == active_tab)
            .unwrap_or(0);
        self
    }

    /// Sets the [`Position`] of the close icon on the tab.
    /// Only used when [`Sidebar::on_close()`] is used.
    #[must_use]
    pub fn set_close_position(mut self, position: Position) -> Self {
        self.tabs().close_position = position;
        self
    }

    /// Sets the [`Position`] of the Icon next to Text. Only used in [`TabLabel::IconText`].
    #[must_use]
    pub fn set_position(mut self, position: Position) -> Self {
        self.tabs().position = position;
        self
    }

    /// Sets the style of the [`Sidebar`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        <Theme as Catalog>::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.tabs().class = Rc::new((Box::new(style) as StyleFn<'a, Theme>).into());
        self
    }

    /// Sets the class of the input of the [`Sidebar`].
    #[must_use]
    pub fn class(mut self, class: impl Into<<Theme as Catalog>::Class<'a>>) -> Self {
        self.tabs().class = Rc::new(class.into());
        self
    }

    /// Sets the width of the [`Sidebar`].
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.tabs().width = width.into();
        self
    }
}

forward_widget!(
    impl['a, Message, TabId, Theme, Renderer] Sidebar<'a, Message, TabId, Theme, Renderer>
        => <Message, Theme, Renderer>
    where [Theme: Catalog]
);

/// Picks the color of a tab's icon when it is drawn.
type IconColor<'a, Theme> = Box<dyn Fn(&Theme) -> Color + 'a>;

/// Builds the label part of a tab: its icon, its text, or both.
///
/// `icon_color` picks the icon's color at draw time; without it the icon uses the
/// surrounding text color.
fn tab_label_element<'a, Message, Theme, Renderer>(
    tab_label: TabLabel,
    position: Position,
    (icon_font, icon_size): (Font, f32),
    (text_font, text_size): (Font, f32),
    icon_color: Option<IconColor<'a, Theme>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: 'a + iced_core::text::Renderer,
    Theme: 'a + text::Catalog + container::Catalog,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
{
    let icon = |icon: char, icon_color: Option<IconColor<'a, Theme>>| {
        let icon = Text::new(icon.to_string())
            .size(icon_size)
            .font(icon_font)
            .line_height(LineHeight::Relative(1.3))
            .shaping(Shaping::Advanced)
            .align_y(alignment::Vertical::Center);

        match icon_color {
            Some(color) => icon.style(move |theme: &Theme| text::Style {
                color: Some(color(theme)),
                ..text::Style::default()
            }),
            None => icon,
        }
    };

    let label_text = |label: String| {
        Text::new(label)
            .size(text_size)
            .font(text_font)
            .line_height(LineHeight::Relative(1.3))
            .shaping(Shaping::Advanced)
            .align_y(alignment::Vertical::Center)
    };

    match tab_label {
        TabLabel::Icon(c) => icon(c, icon_color)._boxed(),
        TabLabel::Text(label) => container(label_text(label)).padding(5.0)._boxed(),
        TabLabel::IconText(c, label) => match position {
            Position::Start => row![icon(c, icon_color), label_text(label)],
            Position::End => row![label_text(label), icon(c, icon_color)],
        }
        .align_y(Alignment::Center)
        ._boxed(),
    }
}

impl<'a, Message, TabId, Theme, Renderer> Component<'a, Message, Theme, Renderer>
    for Tabs<'a, Message, TabId, Theme>
where
    Renderer: 'a + renderer::Renderer + iced_core::text::Renderer,
    Theme: 'a + Catalog + text::Catalog + button::Catalog + container::Catalog,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    TabId: Clone,
{
    type State = ();
    type Event = Press;

    fn update(&self, _state: &mut (), press: Press, _renderer: &Renderer) -> Option<Message> {
        match press {
            Press::Select(index) => self.tab_indices.get(index).cloned().map(&self.on_select),
            Press::Close(index) => {
                let on_close = self.on_close.as_ref()?;
                self.tab_indices.get(index).cloned().map(on_close)
            }
        }
    }

    /// Composes the [`Sidebar`] from iced's own widgets: a styled [`container`]
    /// holding a column of tab [`button`]s.
    fn view(&self, _state: &()) -> impl iced_widget::Widget<Press, Theme, Renderer> + 'a {
        let class = Rc::clone(&self.class);
        let icon = (self.font.unwrap_or(ICED_AW_FONT), self.icon_size);
        let text = (self.text_font.unwrap_or_default(), self.text_size);
        let close_side = self.close_size * 1.3 + 1.0;
        let (align_tabs, close_position, tab_height, padding, spacing, width) = (
            self.label_alignment,
            self.close_position,
            self.tab_height,
            self.padding,
            self.spacing,
            self.width,
        );

        let tabs = self
            .tab_labels
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, tab_label)| {
                let is_active = index == self.active_tab;

                // The tab button records the status it is drawn with, so the icon and
                // close icon drawn inside it right afterwards can pick matching colors.
                let tab_status = Rc::new(Cell::new(Status::Active));

                let icon_color: IconColor<'a, Theme> = {
                    let class = Rc::clone(&class);
                    let tab_status = Rc::clone(&tab_status);
                    Box::new(move |theme| {
                        Catalog::style(theme, &class, tab_status.get()).icon_color
                    })
                };
                let label =
                    tab_label_element(tab_label, self.position, icon, text, Some(icon_color));

                let close = self.on_close.as_ref().map(|_| {
                    let (content, close_font, shaping) = iced_aw_font::advanced_text::cancel();
                    let class = Rc::clone(&class);
                    let tab_status = Rc::clone(&tab_status);

                    button(
                        Text::new(content)
                            .size(self.close_size)
                            .font(close_font)
                            .shaping(shaping)
                            .line_height(LineHeight::Relative(1.3))
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .align_x(alignment::Horizontal::Center)
                            .align_y(alignment::Vertical::Center),
                    )
                    .width(close_side)
                    .height(close_side)
                    .padding(0)
                    .on_press(Press::Close(index))
                    .style(move |theme: &Theme, status| {
                        let style = Catalog::style(theme, &class, tab_status.get());
                        let is_hovered =
                            matches!(status, button::Status::Hovered | button::Status::Pressed);

                        button::Style {
                            background: style.icon_background.filter(|_| is_hovered),
                            text_color: style.text_color,
                            border: if is_hovered {
                                Border {
                                    radius: style.icon_border_radius,
                                    width: style.border_width,
                                    color: style.border_color.unwrap_or(Color::TRANSPARENT),
                                }
                            } else {
                                Border::default()
                            },
                            ..button::Style::default()
                        }
                    })
                    ._boxed()
                });

                let fill = || space().width(Length::Fill)._boxed();
                let content = match close {
                    None => match align_tabs {
                        Alignment::Start => Row::from_vec(vec![label, fill()]),
                        Alignment::Center => Row::from_vec(vec![fill(), label, fill()]),
                        Alignment::End => Row::from_vec(vec![fill(), label]),
                    },
                    Some(close) => {
                        let (first, second) = match close_position {
                            Position::Start => (close, label),
                            Position::End => (label, close),
                        };

                        // The label and close icon sit at opposite edges of the tab,
                        // unless the tabs are centered.
                        if align_tabs == Alignment::Center {
                            Row::from_vec(vec![fill(), first, second, fill()])
                        } else {
                            Row::from_vec(vec![first, fill(), second])
                        }
                    }
                };

                let class = Rc::clone(&class);

                button(content.width(Length::Fill).align_y(Alignment::Center))
                    .width(Length::Fill)
                    .height(tab_height)
                    .padding(padding)
                    .on_press(Press::Select(index))
                    .style(move |theme: &Theme, status| {
                        let status = match status {
                            button::Status::Hovered | button::Status::Pressed => Status::Hovered,
                            _ if is_active => Status::Selected,
                            _ => Status::Active,
                        };
                        tab_status.set(status);

                        let style = Catalog::style(theme, &class, status);

                        button::Style {
                            background: Some(style.tab_label_background),
                            text_color: style.text_color,
                            border: Border {
                                radius: 0.0.into(),
                                width: style.tab_label_border_width,
                                color: style.tab_label_border_color,
                            },
                            ..button::Style::default()
                        }
                    })
                    ._boxed()
            });

        // Every tab is as wide as the widest one (or as wide as the sidebar, when it
        // has a definite width). The tabs are measured at their natural width first,
        // then laid out again at the shared width.
        let tabs = CustomLayout::new(tabs.collect(), move |tabs, trees, renderer, limits| {
            let fit = limits.width(Length::Shrink);
            let natural_width = tabs
                .iter_mut()
                .zip(trees.iter_mut())
                .map(|(tab, tree)| {
                    tab.layout(tree, renderer, &fit);
                    tree.size.width
                })
                .fold(0.0, f32::max);

            let width = if width.fill_factor() == 0 && !matches!(width, Length::Fixed(_)) {
                natural_width.min(limits.max.width)
            } else {
                limits.max.width
            };
            // Tabs stack downwards and may need more room than the sidebar was given
            // (for example next to short content), unless their height fills the space.
            let max_tab_height = if tab_height.fill_factor() == 0 {
                f32::INFINITY
            } else {
                limits.max.height
            };
            let tab_limits = Limits::new(Size::new(width, 0.0), Size::new(width, max_tab_height));

            let mut y = 0.0;
            for (tab, tree) in tabs.iter_mut().zip(trees.iter_mut()) {
                tab.layout(tree, renderer, &tab_limits);
                tree.translation = Vector::new(0.0, y);
                y += tree.size.height + spacing.0;
            }
            let height = (y - spacing.0).max(0.0);

            Size::new(width, height)
        })
        .width(width);

        container(tabs)
            .width(width)
            .height(self.height)
            .style(move |theme: &Theme| {
                let style = Catalog::style(theme, &class, Status::Active);

                container::Style {
                    background: style.background,
                    border: Border {
                        radius: 0.0.into(),
                        width: style.border_width,
                        color: style.border_color.unwrap_or(Color::TRANSPARENT),
                    },
                    ..container::Style::default()
                }
            })
    }
}

//
//
// ------ Sidebar with content.
//
//

/// A [`SidebarPosition`] for defining the position of a [`Sidebar`] to the content.
#[derive(Clone, Hash)]
#[allow(missing_debug_implementations)]
pub enum SidebarPosition {
    /// A [`SidebarPosition`] for placing the [`Sidebar`] to the start of its content.
    Start,

    /// A [`SidebarPosition`] for placing the [`Sidebar`] to the end of its content.
    End,
}

/// A widget for showing a [`Sidebar`]
/// of tabs and the content of the selected tab.
///
/// # Example
/// ```ignore
/// # use iced_aw::sidebar::{TabLabel, SidebarWithContent};
/// # use iced_widget::{Column, Text};
/// #
/// #[derive(Debug, Clone)]
/// enum Message {
///     TabSelected(TabId),
/// }
///
/// #[derive(PartialEq, Hash)]
/// enum TabId {
///    One,
///    Two,
///    Three,
/// }
///
/// let tabs = SidebarWithContent::new(
///     Message::TabSelected,
/// )
/// .push(TabId::One, TabLabel::Text(String::from("One")), Text::new(String::from("One")))
/// .push(TabId::Two, TabLabel::Text(String::from("Two")), Text::new(String::from("Two")))
/// .set_active_tab(&TabId::Two);
/// ```
#[allow(missing_debug_implementations)]
pub struct SidebarWithContent<
    'a,
    Message,
    TabId,
    Theme = iced_widget::Theme,
    Renderer = iced_widget::Renderer,
> where
    Theme: Catalog,
{
    /// The sidebar and the content, put together when iced first asks for them.
    instance:
        Instance<'a, WithContent<'a, Message, TabId, Theme, Renderer>, Message, Theme, Renderer>,
}

/// What a [`SidebarWithContent`] is made of.
struct WithContent<'a, Message, TabId, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The [`Sidebar`].
    sidebar: Sidebar<'a, Message, TabId, Theme, Renderer>,
    /// The content of each tab.
    tabs: Vec<Element<'a, Message, Theme, Renderer>>,
    /// The ids of the tabs.
    indices: Vec<TabId>,
    /// Where the [`Sidebar`] is placed next to the content.
    sidebar_position: SidebarPosition,
    /// The width of the [`SidebarWithContent`].
    width: Length,
    /// The height of the [`SidebarWithContent`].
    height: Length,
}

impl<'a, Message, TabId, Theme, Renderer> SidebarWithContent<'a, Message, TabId, Theme, Renderer>
where
    Message: 'a,
    Renderer: 'a + renderer::Renderer + iced_core::text::Renderer,
    Theme: 'a + Catalog + text::Catalog + button::Catalog + container::Catalog,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    TabId: 'a + Eq + Clone,
{
    /// Creates a new [`SidebarWithContent`] with the given [`Sidebar`].
    ///
    /// It expects:
    ///     * the function that will be called if a tab is selected by the user.
    ///         It takes the index of the selected tab.
    pub fn new<F>(on_select: F) -> Self
    where
        F: 'static + Fn(TabId) -> Message,
    {
        Self::new_with_tabs(Vec::new(), on_select)
    }

    /// Similar to [`new`](Self::new) but with a given Vector of the
    /// [`TabLabel`]s and their content.
    ///
    /// It expects:
    ///     * a vector containing the [`TabLabel`]s and the content of each tab.
    ///     * the function that will be called if a tab is selected by the user.
    ///         It takes the index of the selected tab.
    pub fn new_with_tabs<F>(
        tabs: Vec<(TabId, TabLabel, Element<'a, Message, Theme, Renderer>)>,
        on_select: F,
    ) -> Self
    where
        F: 'static + Fn(TabId) -> Message,
    {
        let mut tab_labels = Vec::with_capacity(tabs.len());
        let mut elements = Vec::with_capacity(tabs.len());
        let mut indices = Vec::with_capacity(tabs.len());
        for (id, tab_label, element) in tabs {
            tab_labels.push((id.clone(), tab_label));
            indices.push(id);
            elements.push(element);
        }

        Self {
            instance: Instance::with(
                WithContent {
                    sidebar: Sidebar::with_tab_labels(tab_labels, on_select),
                    tabs: elements,
                    indices,
                    sidebar_position: SidebarPosition::Start,
                    width: Length::Fill,
                    height: Length::Fit,
                },
                build_with_content,
            ),
        }
    }

    /// What the [`SidebarWithContent`] is made of.
    fn parts(&mut self) -> &mut WithContent<'a, Message, TabId, Theme, Renderer> {
        self.instance.component_mut()
    }

    /// The [`Tabs`] of the [`Sidebar`].
    fn tabs(&mut self) -> &mut Tabs<'a, Message, TabId, Theme> {
        self.parts().sidebar.tabs()
    }

    /// Sets the size of the close icon of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn close_size(mut self, close_size: f32) -> Self {
        self.tabs().close_size = close_size;
        self
    }

    /// Sets the alignment of the tabs for the [`Sidebar`].
    #[must_use]
    pub fn align_tabs(mut self, align: Alignment) -> Self {
        self.tabs().label_alignment = align;
        self
    }

    /// Sets the [`Position`] of the icon next to the text of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn tab_icon_position(mut self, position: Position) -> Self {
        self.tabs().position = position;
        self
    }

    /// Sets the [`Position`] of the close icon of the tabs of the [`Sidebar`].
    #[must_use]
    pub fn close_icon_position(mut self, position: Position) -> Self {
        self.tabs().close_position = position;
        self
    }

    /// Sets the height of the [`SidebarWithContent`].
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.parts().height = height.into();
        self
    }

    /// Sets the font of the icons of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn icon_font(mut self, font: Font) -> Self {
        self.tabs().font = Some(font);
        self
    }

    /// Sets the icon size of the [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.tabs().icon_size = icon_size;
        self
    }

    /// Sets the message that will be produced when the close icon of a tab
    /// on the [`Sidebar`] is pressed.
    ///
    /// Setting this enables the drawing of a close icon on the tabs.
    #[must_use]
    pub fn on_close<F>(mut self, on_close: F) -> Self
    where
        F: 'static + Fn(TabId) -> Message,
    {
        self.tabs().on_close = Some(Box::new(on_close));
        self
    }

    /// Pushes a [`TabLabel`] along with the tabs content to the [`SidebarWithContent`].
    #[must_use]
    pub fn push(
        mut self,
        id: TabId,
        tab_label: TabLabel,
        element: impl Widget<Message, Theme, Renderer> + 'a,
    ) -> Self {
        let parts = self.parts();
        let tabs = parts.sidebar.tabs();
        tabs.tab_labels.push(tab_label);
        tabs.tab_indices.push(id.clone());
        parts.tabs.push(element._boxed());
        parts.indices.push(id);
        self
    }

    /// Sets the active tab of the [`SidebarWithContent`].
    #[must_use]
    pub fn set_active_tab(mut self, id: &TabId) -> Self {
        let tabs = self.tabs();
        tabs.active_tab = tabs
            .tab_indices
            .iter()
            .position(|tab| tab == id)
            .unwrap_or(0);
        self
    }

    /// Sets the height of the [`Sidebar`].
    #[must_use]
    pub fn sidebar_height(mut self, height: Length) -> Self {
        self.tabs().height = height;
        self
    }

    /// Sets the width of the [`Sidebar`].
    #[must_use]
    pub fn sidebar_width(mut self, width: Length) -> Self {
        self.tabs().width = width;
        self
    }

    /// Sets the [`SidebarPosition`] of the [`Sidebar`].
    #[must_use]
    pub fn sidebar_position(mut self, position: SidebarPosition) -> Self {
        self.parts().sidebar_position = position;
        self
    }

    /// Sets the style of the [`Sidebar`].
    #[must_use]
    pub fn sidebar_style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        <Theme as Catalog>::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.tabs().class = Rc::new((Box::new(style) as StyleFn<'a, Theme>).into());
        self
    }

    /// Sets the padding of the tabs of the [`Sidebar`].
    #[must_use]
    pub fn tab_label_padding(mut self, padding: impl Into<Padding>) -> Self {
        self.tabs().padding = padding.into();
        self
    }

    /// Sets the spacing between the tabs of the [`Sidebar`].
    #[must_use]
    pub fn tab_label_spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.tabs().spacing = spacing.into();
        self
    }

    /// Sets the font of the text of the
    /// [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn text_font(mut self, text_font: Font) -> Self {
        self.tabs().text_font = Some(text_font);
        self
    }

    /// Sets the text size of the [`TabLabel`]s of the [`Sidebar`].
    #[must_use]
    pub fn text_size(mut self, text_size: f32) -> Self {
        self.tabs().text_size = text_size;
        self
    }

    /// Sets the width of the [`SidebarWithContent`].
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.parts().width = width.into();
        self
    }
}

forward_widget!(
    impl['a, Message, TabId, Theme, Renderer] SidebarWithContent<'a, Message, TabId, Theme, Renderer>
        => <Message, Theme, Renderer>
    where [Theme: Catalog]
);

/// Puts the [`Sidebar`] of a [`SidebarWithContent`] next to the content of
/// its active tab.
fn build_with_content<'a, Message, TabId, Theme, Renderer>(
    parts: WithContent<'a, Message, TabId, Theme, Renderer>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: 'a + renderer::Renderer,
    Theme: 'a + Catalog,
    TabId: 'a + Eq + Clone,
{
    let WithContent {
        sidebar,
        mut tabs,
        sidebar_position,
        width,
        height,
        ..
    } = parts;

    let active_tab = sidebar.get_active_tab_idx();
    let content = if active_tab < tabs.len() {
        tabs.swap_remove(active_tab)
    } else {
        space().width(Length::Fill)._boxed()
    };
    let sidebar = sidebar._boxed();

    let row = match sidebar_position {
        SidebarPosition::Start => Row::from_vec(vec![sidebar, content]),
        SidebarPosition::End => Row::from_vec(vec![content, sidebar]),
    };

    row.width(width).height(height)._boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    enum TestTabId {
        One,
        Two,
        Three,
    }

    #[derive(Clone, Debug)]
    #[allow(dead_code)]
    enum TestMessage {
        TabSelected(TestTabId),
        TabClosed(TestTabId),
    }

    type TestSidebar<'a> = Sidebar<'a, TestMessage, TestTabId, iced_widget::Theme>;
    type TestSidebarWithContent<'a> =
        SidebarWithContent<'a, TestMessage, TestTabId, iced_widget::Theme>;

    /// What a [`SidebarWithContent`] is made of.
    fn parts<'b>(
        sidebar: &'b TestSidebarWithContent<'static>,
    ) -> std::cell::Ref<
        'b,
        WithContent<'static, TestMessage, TestTabId, iced_widget::Theme, iced_widget::Renderer>,
    > {
        sidebar
            .instance
            .component()
            .expect("the sidebar has not been shown")
    }

    #[test]
    fn sidebar_new_creates_instance() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected);

        assert_eq!(sidebar.get_active_tab_idx(), 0);
        assert_eq!(sidebar.size(), 0);
        assert_eq!(sidebar.get_width(), Length::Fit);
        assert_eq!(sidebar.get_height(), Length::Fill);
    }

    #[test]
    fn sidebar_push_adds_tabs() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .push(TestTabId::Two, TabLabel::Text("Tab Two".into()))
            .push(TestTabId::Three, TabLabel::Text("Tab Three".into()));

        assert_eq!(sidebar.size(), 3);
    }

    #[test]
    fn sidebar_set_active_tab_sets_correct_index() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .push(TestTabId::Two, TabLabel::Text("Tab Two".into()))
            .push(TestTabId::Three, TabLabel::Text("Tab Three".into()))
            .set_active_tab(&TestTabId::Two);

        assert_eq!(sidebar.get_active_tab_idx(), 1);
        assert_eq!(sidebar.get_active_tab_id(), Some(TestTabId::Two));
    }

    #[test]
    fn sidebar_set_active_tab_defaults_to_zero_if_not_found() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .push(TestTabId::Two, TabLabel::Text("Tab Two".into()));

        // Set to a tab that doesn't exist
        let sidebar = sidebar.set_active_tab(&TestTabId::Three);

        assert_eq!(sidebar.get_active_tab_idx(), 0);
    }

    #[test]
    fn sidebar_with_icon_label() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Icon('A'))
            .push(TestTabId::Two, TabLabel::Icon('B'));

        assert_eq!(sidebar.size(), 2);
    }

    #[test]
    fn sidebar_with_icon_text_label() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::IconText('A', "Tab One".into()))
            .push(TestTabId::Two, TabLabel::IconText('B', "Tab Two".into()));

        assert_eq!(sidebar.size(), 2);
    }

    #[test]
    fn sidebar_with_close_callback() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .on_close(TestMessage::TabClosed);

        assert_eq!(sidebar.size(), 1);
    }

    #[test]
    fn sidebar_builder_methods() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .width(200)
            .height(Length::Fill)
            .tab_height(Length::Fixed(50.0))
            .icon_size(20.0)
            .text_size(14.0)
            .close_size(16.0)
            .padding(5.0)
            .spacing(2.0)
            .align_tabs(Alignment::Center)
            .set_position(Position::End)
            .set_close_position(Position::Start);

        assert_eq!(sidebar.size(), 1);
        assert_eq!(sidebar.get_width(), Length::Fixed(200.0));
        assert_eq!(sidebar.get_height(), Length::Fill);
    }

    #[test]
    fn sidebar_with_content_new_creates_instance() {
        let sidebar = TestSidebarWithContent::new(TestMessage::TabSelected);

        assert_eq!(parts(&sidebar).sidebar.get_active_tab_idx(), 0);
        assert_eq!(parts(&sidebar).sidebar.size(), 0);
    }

    #[test]
    fn sidebar_with_content_push_adds_tabs_and_content() {
        use iced_widget::text::Text;

        let sidebar = TestSidebarWithContent::new(TestMessage::TabSelected)
            .push(
                TestTabId::One,
                TabLabel::Text("Tab One".into()),
                Text::new("Content One"),
            )
            .push(
                TestTabId::Two,
                TabLabel::Text("Tab Two".into()),
                Text::new("Content Two"),
            );

        assert_eq!(parts(&sidebar).sidebar.size(), 2);
        assert_eq!(parts(&sidebar).tabs.len(), 2);
        assert_eq!(parts(&sidebar).indices.len(), 2);
    }

    #[test]
    fn sidebar_with_content_set_active_tab() {
        use iced_widget::text::Text;

        let sidebar = TestSidebarWithContent::new(TestMessage::TabSelected)
            .push(
                TestTabId::One,
                TabLabel::Text("Tab One".into()),
                Text::new("Content One"),
            )
            .push(
                TestTabId::Two,
                TabLabel::Text("Tab Two".into()),
                Text::new("Content Two"),
            )
            .set_active_tab(&TestTabId::Two);

        assert_eq!(parts(&sidebar).sidebar.get_active_tab_idx(), 1);
    }

    #[test]
    fn sidebar_with_content_builder_methods() {
        use iced_widget::text::Text;

        let sidebar = TestSidebarWithContent::new(TestMessage::TabSelected)
            .push(
                TestTabId::One,
                TabLabel::Text("Tab One".into()),
                Text::new("Content One"),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .sidebar_width(Length::Fixed(150.0))
            .sidebar_height(Length::Fill)
            .sidebar_position(SidebarPosition::End)
            .align_tabs(Alignment::End)
            .tab_label_padding(10.0)
            .tab_label_spacing(5.0)
            .icon_size(18.0)
            .text_size(12.0)
            .close_size(14.0)
            .tab_icon_position(Position::End)
            .close_icon_position(Position::Start);

        assert_eq!(parts(&sidebar).sidebar.size(), 1);
    }

    #[test]
    fn position_enum_variants_default() {
        assert!(matches!(Position::default(), Position::Start));
    }

    #[test]
    fn sidebar_get_active_tab_id_returns_none_when_empty() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected);

        assert_eq!(sidebar.get_active_tab_id(), None);
    }

    #[test]
    fn sidebar_get_active_tab_id_returns_correct_id() {
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .push(TestTabId::Two, TabLabel::Text("Tab Two".into()))
            .set_active_tab(&TestTabId::Two);

        assert_eq!(sidebar.get_active_tab_id(), Some(TestTabId::Two));
    }

    #[test]
    fn sidebar_widget_trait_implementation() {
        // This test verifies that the Sidebar implements the Widget trait
        // which includes the operate() method
        let sidebar = TestSidebar::new(TestMessage::TabSelected)
            .push(TestTabId::One, TabLabel::Text("Tab One".into()))
            .push(TestTabId::Two, TabLabel::Text("Tab Two".into()));

        // Verify we can get the size
        assert_eq!(sidebar.size(), 2);

        // Verify widget trait methods are available by checking the type
        let _element: Element<TestMessage, iced_widget::Theme, iced_widget::Renderer> =
            Widget::_boxed(sidebar);
    }

    #[test]
    fn sidebar_with_content_widget_trait_implementation() {
        // This test verifies that the SidebarWithContent implements the Widget trait
        // which includes the operate() method
        use iced_widget::text::Text;

        let sidebar = TestSidebarWithContent::new(TestMessage::TabSelected)
            .push(
                TestTabId::One,
                TabLabel::Text("Tab One".into()),
                Text::new("Content One"),
            )
            .push(
                TestTabId::Two,
                TabLabel::Text("Tab Two".into()),
                Text::new("Content Two"),
            );

        assert_eq!(parts(&sidebar).sidebar.size(), 2);

        // Verify widget trait methods are available by checking the type
        let _element: Element<TestMessage, iced_widget::Theme, iced_widget::Renderer> =
            Widget::_boxed(sidebar);
    }
}
