//! Use a date picker as an input element for picking dates.
//!
//! *This API requires the following crate features to be activated: `date_picker`*
//!
//! A [`DatePicker`] is an iced [`Component`]: it shows a calendar built from
//! stock iced widgets over its underlay, and keeps the month being browsed
//! and the keyboard focus in its own state.

use crate::core::date::{self as date, IsInMonth};
use crate::iced_aw_font::advanced_text::{cancel, left_open, ok, right_open};
use crate::style::date_picker::Catalog;
use crate::widget::{
    CustomLayout,
    anchored::{Anchored, Placement},
    component::{Instance, Slot, forward_widget},
};
use chrono::{Datelike, NaiveDate};
use iced_core::{
    Alignment, Border, Color, Element, Event, Font, Length, Padding, Pixels, Rectangle, Size,
    Vector, Widget,
    alignment::{Horizontal, Vertical},
    keyboard,
    layout::Limits,
    mouse,
    text::Shaping,
};
use iced_widget::{
    Action, Component, Text, button, column, container, mouse_area, opaque, row, stack,
    text::{self, LineHeight},
};
use std::rc::Rc;

pub use crate::{
    core::date::Date,
    style::date_picker::{Status, Style, StyleFn},
};

/// The padding around the elements.
const PADDING: Padding = Padding::new(10.0);
/// The spacing between the elements.
const SPACING: Pixels = Pixels(15.0);
/// The padding of the day cells.
const DAY_CELL_PADDING: Padding = Padding::new(7.0);
/// The spacing between the buttons.
const BUTTON_SPACING: Pixels = Pixels(5.0);
/// The font size used when none is set.
const DEFAULT_FONT_SIZE: Pixels = Pixels(16.0);

/// An input element for picking dates.
///
/// # Example
/// ```ignore
/// # use iced_aw::{DatePicker, date_picker};
/// # use iced_widget::{button, text};
/// #
/// #[derive(Clone, Debug)]
/// enum Message {
///     Open,
///     Cancel,
///     Submit(date_picker::Date),
/// }
///
/// let date_picker = DatePicker::new(
///     true,
///     date_picker::Date::today(),
///     button(text("Pick date")).on_press(Message::Open),
///     Message::Cancel,
///     Message::Submit,
/// );
/// ```
#[allow(missing_debug_implementations)]
pub struct DatePicker<'a, Message, Theme, Renderer = iced_widget::Renderer>
where
    Theme: Catalog,
{
    /// The [`Component`] that makes up the [`DatePicker`].
    instance: Instance<'a, Picker<'a, Message, Theme, Renderer>, Message, Theme, Renderer>,
}

/// The [`Component`] behind a [`DatePicker`].
struct Picker<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// Whether the picker is open.
    open: bool,
    /// The date to show.
    date: NaiveDate,
    /// The underlying element.
    underlay: Slot<'a, Message, Theme, Renderer>,
    /// The message that is send if the cancel button is pressed.
    on_cancel: Message,
    /// The function that produces a message when the submit button is pressed.
    on_submit: Box<dyn Fn(Date) -> Message + 'a>,
    /// The style of the calendar, shared with the style functions.
    class: Rc<<Theme as Catalog>::Class<'a>>,
    /// The font and icon size of the calendar, or `None` for the default.
    font_size: Option<Pixels>,
}

/// The state of a [`DatePicker`].
#[derive(Debug, Default)]
struct State {
    /// The date picked in the calendar, while it is open.
    date: Option<NaiveDate>,
    /// The part of the calendar that has the keyboard focus.
    focus: Focus,
}

/// What happens inside a [`DatePicker`].
#[derive(Debug, Clone)]
enum Interaction<Message> {
    /// The underlay produced a message.
    Underlay(Message),
    /// The calendar moves to another date.
    Move(Move),
    /// A day was picked.
    Pick(NaiveDate),
    /// Another part of the calendar gets the keyboard focus.
    Focus(Focus),
    /// The cancel button was pressed.
    Cancel,
    /// The submit button was pressed.
    Submit,
}

/// A move of the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    /// To the previous month.
    PreviousMonth,
    /// To the next month.
    NextMonth,
    /// To the previous year.
    PreviousYear,
    /// To the next year.
    NextYear,
    /// To the previous day.
    PreviousDay,
    /// To the next day.
    NextDay,
    /// To the same day of the previous week.
    PreviousWeek,
    /// To the same day of the next week.
    NextWeek,
}

impl Move {
    /// Where the move goes from the given date.
    fn apply(self, from: NaiveDate) -> NaiveDate {
        match self {
            Self::PreviousMonth => date::pred_month(from),
            Self::NextMonth => date::succ_month(from),
            Self::PreviousYear => date::pred_year(from),
            Self::NextYear => date::succ_year(from),
            Self::PreviousDay => date::pred_day(from),
            Self::NextDay => date::succ_day(from),
            Self::PreviousWeek => date::pred_week(from),
            Self::NextWeek => date::succ_week(from),
        }
    }
}

/// An enumeration of all focusable elements of the calendar.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
enum Focus {
    /// Nothing is in focus.
    #[default]
    None,
    /// The calendar itself is in focus.
    Overlay,
    /// The month area is in focus.
    Month,
    /// The year area is in focus.
    Year,
    /// The day area is in focus.
    Day,
    /// The cancel button is in focus.
    Cancel,
    /// The submit button is in focus.
    Submit,
}

impl Focus {
    /// Gets the next focusable element.
    const fn next(self) -> Self {
        match self {
            Self::Overlay => Self::Month,
            Self::Month => Self::Year,
            Self::Year => Self::Day,
            Self::Day => Self::Cancel,
            Self::Cancel => Self::Submit,
            Self::Submit | Self::None => Self::Overlay,
        }
    }

    /// Gets the previous focusable element.
    const fn previous(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Overlay => Self::Submit,
            Self::Month => Self::Overlay,
            Self::Year => Self::Month,
            Self::Day => Self::Year,
            Self::Cancel => Self::Day,
            Self::Submit => Self::Cancel,
        }
    }
}

impl<'a, Message, Theme, Renderer> DatePicker<'a, Message, Theme, Renderer>
where
    Message: 'static + Clone,
    Theme: 'static + Catalog + button::Catalog + text::Catalog + container::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'static + iced_core::text::Renderer,
{
    /// Creates a new [`DatePicker`] wrapping around the given underlay.
    ///
    /// It expects:
    ///     * if the overlay of the date picker is visible.
    ///     * the initial date to show.
    ///     * the underlay widget on which this [`DatePicker`]
    ///         will be wrapped around.
    ///     * a message that will be send when the cancel button of the [`DatePicker`]
    ///         is pressed.
    ///     * a function that will be called when the submit button of the [`DatePicker`]
    ///         is pressed, which takes the picked [`Date`] value.
    pub fn new<F>(
        show_picker: bool,
        date: impl Into<Date>,
        underlay: impl Widget<Message, Theme, Renderer> + 'a,
        on_cancel: Message,
        on_submit: F,
    ) -> Self
    where
        F: 'a + Fn(Date) -> Message,
    {
        Self {
            instance: Instance::new(Picker {
                open: show_picker,
                date: date.into().into(),
                underlay: Slot::new(underlay),
                on_cancel,
                on_submit: Box::new(on_submit),
                class: Rc::new(<Theme as Catalog>::default()),
                font_size: None,
            }),
        }
    }
}

impl<'a, Message, Theme, Renderer> DatePicker<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The [`Component`] behind the [`DatePicker`].
    fn picker(&mut self) -> &mut Picker<'a, Message, Theme, Renderer> {
        self.instance.component_mut()
    }

    /// Sets the style of the [`DatePicker`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        <Theme as Catalog>::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.picker().class = Rc::new((Box::new(style) as StyleFn<'a, Theme>).into());
        self
    }

    /// Sets the font and icon size of the [`DatePicker`].
    #[must_use]
    pub fn font_size<P: Into<Pixels>>(mut self, size: P) -> Self {
        self.picker().font_size = Some(size.into());
        self
    }

    /// Sets the class of the input of the [`DatePicker`].
    #[must_use]
    pub fn class(mut self, class: impl Into<<Theme as Catalog>::Class<'a>>) -> Self {
        self.picker().class = Rc::new(class.into());
        self
    }
}

forward_widget!(
    impl['a, Message, Theme, Renderer] DatePicker<'a, Message, Theme, Renderer>
        => <Message, Theme, Renderer>
    where [Theme: Catalog]
);

impl<Message, Theme, Renderer> Picker<'_, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The date the calendar shows.
    fn shown(&self, state: &State) -> NaiveDate {
        state.date.unwrap_or(self.date)
    }
}

impl<'a, Message, Theme, Renderer> Component<'a, Message, Theme, Renderer>
    for Picker<'a, Message, Theme, Renderer>
where
    Message: 'static + Clone,
    Theme: 'static + Catalog + button::Catalog + text::Catalog + container::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'static + iced_core::text::Renderer,
{
    type State = State;
    type Event = Interaction<Message>;

    fn update(
        &self,
        state: &mut State,
        event: Interaction<Message>,
        _renderer: &Renderer,
    ) -> Option<Message> {
        match event {
            Interaction::Underlay(message) => Some(message),
            Interaction::Move(movement) => {
                state.date = Some(movement.apply(self.shown(state)));
                None
            }
            Interaction::Pick(date) => {
                state.date = Some(date);
                None
            }
            Interaction::Focus(focus) => {
                state.focus = focus;
                None
            }
            Interaction::Cancel => Some(self.on_cancel.clone()),
            Interaction::Submit => Some((self.on_submit)(self.shown(state).into())),
        }
    }

    fn diff(&mut self, state: &mut State) {
        // The calendar starts over from the given date every time it opens.
        if !self.open {
            *state = State::default();
        }
    }

    fn listen(
        &self,
        state: &State,
        event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Action<Interaction<Message>> {
        if !self.open || state.focus == Focus::None {
            return Action::none();
        }

        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modifiers,
            ..
        }) = event
        else {
            return Action::none();
        };

        if *key == keyboard::key::Named::Tab {
            let focus = if modifiers.shift() {
                state.focus.previous()
            } else {
                state.focus.next()
            };
            return Action::publish(Interaction::Focus(focus));
        }

        let movement = match (state.focus, key) {
            (Focus::Month, keyboard::key::Named::ArrowLeft) => Move::PreviousMonth,
            (Focus::Month, keyboard::key::Named::ArrowRight) => Move::NextMonth,
            (Focus::Year, keyboard::key::Named::ArrowLeft) => Move::PreviousYear,
            (Focus::Year, keyboard::key::Named::ArrowRight) => Move::NextYear,
            (Focus::Day, keyboard::key::Named::ArrowLeft) => Move::PreviousDay,
            (Focus::Day, keyboard::key::Named::ArrowRight) => Move::NextDay,
            (Focus::Day, keyboard::key::Named::ArrowUp) => Move::PreviousWeek,
            (Focus::Day, keyboard::key::Named::ArrowDown) => Move::NextWeek,
            _ => return Action::none(),
        };

        Action::publish(Interaction::Move(movement)).and_capture()
    }

    fn view(
        &self,
        state: &State,
    ) -> impl iced_widget::Widget<Interaction<Message>, Theme, Renderer> + 'a {
        let underlay = self.underlay.lend()._map(Interaction::Underlay);

        let calendar = self.open.then(|| {
            opaque(calendar_overlay(
                self.shown(state),
                state.focus,
                &self.class,
                self.font_size.unwrap_or(DEFAULT_FONT_SIZE),
            ))
        });

        Anchored::new(underlay, calendar, Placement::Center)
    }
}

/// The border drawn around whatever has the keyboard focus.
fn focus_border(style: &Style) -> Border {
    Border {
        radius: style.border_radius.into(),
        width: style.border_width,
        color: style.border_color,
    }
}

/// Builds the calendar shown over the underlay: the month/year bar, the day
/// table and the cancel and submit buttons.
fn calendar_overlay<'a, Message, Theme, Renderer>(
    date: NaiveDate,
    focus: Focus,
    class: &Rc<<Theme as Catalog>::Class<'a>>,
    font_size: Pixels,
) -> Element<'a, Interaction<Message>, Theme, Renderer>
where
    Message: 'a + Clone,
    Theme: 'a + Catalog + button::Catalog + text::Catalog + container::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'a + iced_core::text::Renderer,
{
    let action_button = |(content, font, shaping): (String, Font, Shaping),
                         on_press: Interaction<Message>,
                         target: Focus| {
        let class = Rc::clone(class);
        let is_focused = focus == target;

        let icon_size = {
            let class = Rc::clone(&class);
            Box::new(move |theme: &Theme| {
                Catalog::style(theme, &class, Status::Active).button_font_size
            })
        };

        button(ButtonIcon {
            content,
            font,
            shaping,
            size: font_size,
            styled_size: icon_size,
        })
        .width(Length::Fill)
        .on_press(on_press)
        .style(move |theme: &Theme, status| {
            let status = if is_focused {
                Status::Focused
            } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                Status::Hovered
            } else {
                Status::Active
            };
            let style = Catalog::style(theme, &class, status);

            button::Style {
                background: Some(style.button_background),
                text_color: style.button_text_color,
                border: if is_focused {
                    let focused = Catalog::style(theme, &class, Status::Focused);
                    Border {
                        radius: style.button_border_radius.into(),
                        ..focus_border(&focused)
                    }
                } else {
                    Border {
                        radius: style.button_border_radius.into(),
                        width: style.button_border_width,
                        color: style.button_border_color,
                    }
                },
                ..button::Style::default()
            }
        })
    };

    let buttons = row![
        action_button(cancel(), Interaction::Cancel, Focus::Cancel),
        action_button(ok(), Interaction::Submit, Focus::Submit),
    ]
    .spacing(BUTTON_SPACING.0 * 2.0);

    let class = Rc::clone(class);
    let is_focused = focus == Focus::Overlay;

    container(
        column![calendar(date, focus, &class, font_size), buttons]
            .spacing(SPACING)
            .align_x(Alignment::Center),
    )
    .padding(PADDING)
    .width(Length::Shrink)
    .height(Length::Shrink)
    .style(move |theme: &Theme| {
        let status = if is_focused {
            Status::Focused
        } else {
            Status::Active
        };
        let style = Catalog::style(theme, &class, status);

        container::Style {
            background: Some(style.background),
            border: Border {
                radius: style.border_radius.into(),
                width: style.border_width,
                color: style.border_color,
            },
            ..container::Style::default()
        }
    })
    ._boxed()
}

/// Gives the icon size a style asks for, if any.
type StyledSize<'a, Theme> = Box<dyn Fn(&Theme) -> Option<f32> + 'a>;

/// The icon of the cancel or submit button, drawn at the size the style asks
/// for, which is only known once there is a theme to draw with.
struct ButtonIcon<'a, Theme> {
    /// The icon.
    content: String,
    /// The font of the icon.
    font: Font,
    /// The shaping of the icon.
    shaping: Shaping,
    /// The size the icon is laid out with.
    size: Pixels,
    /// The size the style asks for, if any.
    styled_size: StyledSize<'a, Theme>,
}

impl<Theme> iced_core::widget::Meta for ButtonIcon<'_, Theme> {}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for ButtonIcon<'_, Theme>
where
    Renderer: iced_core::text::Renderer,
{
    fn operate(
        &mut self,
        _tree: &mut iced_core::widget::Tree,
        layout: iced_core::Layout,
        _viewport: &Rectangle,
        _renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        operation.text(None, layout.bounds(), &mut self.content.clone());
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fit)
    }

    fn layout(
        &mut self,
        tree: &mut iced_core::widget::Tree,
        _renderer: &Renderer,
        limits: &Limits,
    ) {
        tree.size = limits.width(Length::Fill).resolve(
            Length::Fill,
            Length::Fit,
            Size::new(0.0, self.size.0 * 1.3),
        );
    }

    fn draw(
        &self,
        _tree: &iced_core::widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced_core::renderer::Style,
        layout: iced_core::Layout,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let size = (self.styled_size)(theme).map_or(self.size, Pixels);

        renderer.fill_text(
            iced_core::Text {
                content: self.content.clone(),
                bounds: bounds.size(),
                size,
                line_height: LineHeight::Relative(1.3),
                font: self.font,
                align_x: iced_core::text::Alignment::Center,
                align_y: Vertical::Center,
                shaping: self.shaping,
                wrapping: iced_core::text::Wrapping::None,
                ellipsis: iced_core::text::Ellipsis::None,
                hint_factor: renderer.hint_factor(),
            },
            bounds.center(),
            style.text_color,
            *viewport,
        );
    }
}

/// Builds the month/year bar and the day table of the calendar from iced's own
/// widgets.
fn calendar<'a, Message, Theme, Renderer>(
    date: NaiveDate,
    focus: Focus,
    class: &Rc<<Theme as Catalog>::Class<'a>>,
    font_size: Pixels,
) -> Element<'a, Interaction<Message>, Theme, Renderer>
where
    Message: 'a + Clone,
    Theme: 'a + Catalog + button::Catalog + text::Catalog + container::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as text::Catalog>::Class<'a>: From<text::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'a + iced_core::text::Renderer,
{
    let style = {
        let class = Rc::clone(class);
        Rc::new(move |theme: &Theme, status: Status| Catalog::style(theme, &class, status))
    };
    let text_in = |status: Status| {
        let style = Rc::clone(&style);
        move |theme: &Theme| text::Style {
            color: Some(style(theme, status).text_color),
            ..text::Style::default()
        }
    };

    // ----------- Month / year bar ----------------------
    let arrow = |(content, font, shaping): (String, Font, Shaping),
                 movement: Move,
                 focused: bool| {
        let style = Rc::clone(&style);

        button(
            Text::new(content)
                .size(font_size)
                .font(font)
                .shaping(shaping)
                .line_height(LineHeight::Relative(1.3)),
        )
        .padding(0)
        .on_press(Interaction::Move(movement))
        .style(move |theme: &Theme, status| {
            let status = if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                Status::Hovered
            } else if focused {
                Status::Focused
            } else {
                Status::Active
            };
            button::Style {
                background: None,
                text_color: style(theme, status).text_color,
                ..button::Style::default()
            }
        })
    };

    // An arrow, the label and an arrow. The label is as wide as `widest`, so the
    // arrows stay put when the label changes.
    let area = |label: String, widest: &'static str, (previous, next): (Move, Move), target| {
        let focused = focus == target;
        let status = if focused {
            Status::Focused
        } else {
            Status::Active
        };

        let label = stack![
            Text::new(widest)
                .size(font_size)
                .line_height(LineHeight::Relative(1.3))
                .style(|_| text::Style {
                    color: Some(Color::TRANSPARENT),
                    ..text::Style::default()
                }),
            container(
                Text::new(label)
                    .size(font_size)
                    .line_height(LineHeight::Relative(1.3))
                    .style(text_in(status)),
            )
            .center(Length::Fill),
        ];

        let style = Rc::clone(&style);

        mouse_area(
            container(
                row![
                    arrow(left_open(), previous, focused),
                    label,
                    arrow(right_open(), next, focused),
                ]
                .spacing(SPACING)
                .align_y(Alignment::Center),
            )
            .style(move |theme: &Theme| container::Style {
                border: if focused {
                    focus_border(&style(theme, Status::Focused))
                } else {
                    Border::default()
                },
                ..container::Style::default()
            }),
        )
        .on_press(Interaction::Focus(target))
    };

    let date_string = date::date_as_string(date);
    let (year, month) = date_string
        .split_once(' ')
        .unwrap_or((date_string.as_str(), ""));

    let month_year = row![
        area(
            month.to_owned(),
            "September",
            (Move::PreviousMonth, Move::NextMonth),
            Focus::Month,
        ),
        area(
            year.to_owned(),
            "9999",
            (Move::PreviousYear, Move::NextYear),
            Focus::Year,
        ),
    ]
    .spacing(SPACING);

    // ----------- Day table ----------------------
    let day_labels = date::WEEKDAY_LABELS.iter().map(|label| {
        container(
            Text::new(label.clone())
                .size(font_size)
                .line_height(LineHeight::Relative(1.3))
                .style(text_in(Status::Active)),
        )
        .center(Length::Fill)
        .padding(DAY_CELL_PADDING)
        ._boxed()
    });

    let cell_height = font_size.0 * 1.3 + DAY_CELL_PADDING.y();
    let cell_radius = cell_height / 2.0;
    let days = (0..6)
        .flat_map(|y| (0..7).map(move |x| (x, y)))
        .map(|(x, y)| {
            let (day, is_in_month) = date::position_to_day(x, y, date.year(), date.month());
            let month = match is_in_month {
                IsInMonth::Previous => date::pred_month(date),
                IsInMonth::Same => date,
                IsInMonth::Next => date::succ_month(date),
            };
            let selected = is_in_month == IsInMonth::Same && date.day() == day as u32;
            let show_focus = selected && focus == Focus::Day;
            let style = Rc::clone(&style);

            button(
                Text::new(format!("{day:02}"))
                    .size(font_size)
                    .line_height(LineHeight::Relative(1.3))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(DAY_CELL_PADDING)
            .on_press_maybe(month.with_day(day as u32).map(Interaction::Pick))
            .style(move |theme: &Theme, status| {
                let status = if selected {
                    Status::Selected
                } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                    Status::Hovered
                } else {
                    Status::Active
                };
                let day_style = style(theme, status);

                button::Style {
                    background: Some(day_style.day_background),
                    text_color: if is_in_month == IsInMonth::Same {
                        day_style.text_color
                    } else {
                        day_style.text_attenuated_color
                    },
                    border: if show_focus {
                        focus_border(&style(theme, Status::Focused))
                    } else {
                        Border {
                            radius: cell_radius.into(),
                            ..Border::default()
                        }
                    },
                    ..button::Style::default()
                }
            })
            ._boxed()
        });

    // Seven columns of equally sized cells, as large as the largest day. The day
    // labels in the first row are centered in cells of that size.
    let table = CustomLayout::new(
        day_labels.chain(days).collect(),
        |cells, trees, renderer, limits| {
            let natural = limits.width(Length::Shrink).height(Length::Shrink);
            let cell = cells
                .iter_mut()
                .zip(trees.iter_mut())
                .skip(7)
                .map(|(cell, tree)| {
                    cell.layout(tree, renderer, &natural);
                    tree.size
                })
                .fold(Size::ZERO, |max, size| {
                    Size::new(max.width.max(size.width), max.height.max(size.height))
                });

            let cell_limits = Limits::new(cell, cell);
            for (i, (cell_element, tree)) in cells.iter_mut().zip(trees.iter_mut()).enumerate() {
                let (x, y) = ((i % 7) as f32, (i / 7) as f32);
                cell_element.layout(tree, renderer, &cell_limits);
                tree.translation = Vector::new(x * (cell.width + SPACING.0), y * cell.height);
            }

            Size::new(7.0 * cell.width + 6.0 * SPACING.0, 7.0 * cell.height)
        },
    );

    let table = mouse_area(table).on_enter(Interaction::Focus(Focus::Day));

    column![month_year, table]
        .spacing(SPACING)
        .align_x(Alignment::Center)
        ._boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    #[allow(dead_code)]
    enum TestMessage {
        Cancel,
        Submit(Date),
    }

    type TestDatePicker<'a> = DatePicker<'a, TestMessage, iced_widget::Theme, ()>;
    type TestPicker<'a> = Picker<'a, TestMessage, iced_widget::Theme, ()>;

    fn date_picker(show_picker: bool, date: Date) -> TestDatePicker<'static> {
        TestDatePicker::new(
            show_picker,
            date,
            iced_widget::text::Text::new("Pick a date"),
            TestMessage::Cancel,
            TestMessage::Submit,
        )
    }

    /// The [`Component`] behind a [`DatePicker`].
    fn picker<'b>(
        date_picker: &'b TestDatePicker<'static>,
    ) -> std::cell::Ref<'b, TestPicker<'static>> {
        date_picker
            .instance
            .component()
            .expect("the date picker has not been shown")
    }

    /// Feeds an [`Interaction`] to the [`Component`] of a [`DatePicker`].
    fn interact(
        date_picker: &TestDatePicker<'static>,
        state: &mut State,
        event: Interaction<TestMessage>,
    ) -> Option<TestMessage> {
        Component::update(&*picker(date_picker), state, event, &())
    }

    #[test]
    fn date_picker_new_creates_instance() {
        let date_picker = date_picker(false, Date::from_ymd(2024, 6, 15));
        let picker = picker(&date_picker);

        assert!(!picker.open);
        assert_eq!(
            picker.date,
            NaiveDate::from_ymd_opt(2024, 6, 15).unwrap_or_default()
        );
        assert!(picker.font_size.is_none());
    }

    #[test]
    fn date_picker_show_picker_true() {
        let date_picker = date_picker(true, Date::from_ymd(2024, 1, 1));

        assert!(picker(&date_picker).open);
    }

    #[test]
    fn date_picker_font_size_sets_value() {
        let date_picker = date_picker(false, Date::from_ymd(2024, 1, 1)).font_size(20.0);

        assert_eq!(picker(&date_picker).font_size, Some(Pixels(20.0)));
    }

    #[test]
    fn date_picker_font_size_from_integer() {
        let date_picker = date_picker(false, Date::from_ymd(2024, 1, 1)).font_size(16);

        assert_eq!(picker(&date_picker).font_size, Some(Pixels(16.0)));
    }

    #[test]
    fn date_picker_size_matches_underlay() {
        let date_picker = date_picker(false, Date::from_ymd(2024, 1, 1));

        let size = Widget::<TestMessage, iced_widget::Theme, ()>::size(&date_picker);
        let underlay =
            Widget::<TestMessage, iced_widget::Theme, ()>::size(&iced_widget::text::Text::<
                iced_widget::Theme,
            >::new("Pick a date"));
        assert_eq!(size, underlay);
    }

    #[test]
    fn date_picker_moves_from_the_given_date() {
        let date_picker = date_picker(true, Date::from_ymd(2024, 1, 31));
        let mut state = State::default();

        let message = interact(&date_picker, &mut state, Interaction::Move(Move::NextMonth));

        assert!(message.is_none());
        assert_eq!(state.date, NaiveDate::from_ymd_opt(2024, 2, 29));
    }

    #[test]
    fn date_picker_submits_the_picked_date() {
        let date_picker = date_picker(true, Date::from_ymd(2024, 1, 1));
        let mut state = State::default();
        let picked = NaiveDate::from_ymd_opt(2024, 3, 7).unwrap_or_default();

        let _ = interact(&date_picker, &mut state, Interaction::Pick(picked));
        let message = interact(&date_picker, &mut state, Interaction::Submit);

        assert!(matches!(
            message,
            Some(TestMessage::Submit(Date {
                year: 2024,
                month: 3,
                day: 7
            }))
        ));
    }

    #[test]
    fn date_picker_cancels() {
        let date_picker = date_picker(true, Date::from_ymd(2024, 1, 1));

        let message = interact(&date_picker, &mut State::default(), Interaction::Cancel);

        assert!(matches!(message, Some(TestMessage::Cancel)));
    }

    #[test]
    fn date_picker_forgets_the_picked_date_when_closed() {
        let mut date_picker = date_picker(false, Date::from_ymd(2024, 1, 1));
        let mut state = State {
            date: NaiveDate::from_ymd_opt(2030, 1, 1),
            focus: Focus::Day,
        };

        Component::<TestMessage, iced_widget::Theme, ()>::diff(date_picker.picker(), &mut state);

        assert_eq!(state.date, None);
        assert_eq!(state.focus, Focus::None);
    }

    #[test]
    fn focus_cycles_through_the_calendar() {
        let mut focus = Focus::Overlay;
        for expected in [
            Focus::Month,
            Focus::Year,
            Focus::Day,
            Focus::Cancel,
            Focus::Submit,
            Focus::Overlay,
        ] {
            focus = focus.next();
            assert_eq!(focus, expected);
        }

        assert_eq!(Focus::Overlay.previous(), Focus::Submit);
        assert_eq!(Focus::None.previous(), Focus::None);
    }

    #[test]
    fn date_from_ymd_creates_correct_date() {
        let date = Date::from_ymd(2024, 7, 20);

        assert_eq!(date.year, 2024);
        assert_eq!(date.month, 7);
        assert_eq!(date.day, 20);
    }
}
