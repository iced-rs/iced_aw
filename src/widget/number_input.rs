//! Display fields that can only be filled with numeric type.
//!
//! A [`NumberInput`] is an iced [`Component`]: a stock
//! [`text_input`](fn@iced_widget::text_input) with buttons to step its value,
//! which only lets through text that makes a number within its bounds.
use crate::widget::component::{Instance, forward_widget};
use iced_core::{
    Background, Border, Color, Event, Font, Layout, Length, Padding, Pixels, Rectangle, Shell,
    Size, Vector, Widget, alignment, keyboard, layout, mouse, overlay, renderer,
    widget::{self, Id, Operation, Tree, operation::Focusable},
};
use iced_widget::{
    Component, Text, button, column, container, row, stack,
    text::{self, LineHeight},
    text_input,
};
use num_traits::{Num, NumAssignOps, bounds::Bounded};
use std::{
    fmt::Display,
    ops::{Bound, RangeBounds},
    rc::Rc,
    str::FromStr,
};

use crate::iced_aw_font::advanced_text::{down_open, up_open};
pub use crate::style::number_input::{self, Catalog, Status, Style, StyleFn};

/// The default padding
const DEFAULT_PADDING: Padding = Padding::new(5.0);

/// The default width.
const DEFAULT_WIDTH: f32 = 127.0;

/// The text size used when none is set.
const DEFAULT_TEXT_SIZE: Pixels = Pixels(16.0);

/// A field that can only be filled with numeric type.
///
/// # Example
/// ```ignore
/// # use iced_aw::NumberInput;
/// #
/// #[derive(Debug, Clone)]
/// enum Message {
///     NumberInputChanged(u32),
/// }
///
/// let value = 12;
/// let max = 1275;
///
/// let input = NumberInput::new(
///     &value,
///     0..=max,
///     Message::NumberInputChanged,
/// )
/// .step(2);
/// ```
#[allow(missing_debug_implementations)]
pub struct NumberInput<'a, T, Message, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer>
where
    Theme: number_input::ExtendedCatalog,
{
    /// The [`Component`] that makes up the [`NumberInput`].
    instance: Instance<'a, Input<'a, T, Message, Theme>, Message, Theme, Renderer>,
}

/// The [`Component`] behind a [`NumberInput`].
struct Input<'a, T, Message, Theme>
where
    Theme: number_input::ExtendedCatalog,
{
    /// The current value of the [`NumberInput`].
    value: T,
    /// The step for each modify of the [`NumberInput`].
    step: T,
    /// The min value of the [`NumberInput`].
    min: Bound<T>,
    /// The max value of the [`NumberInput`].
    max: Bound<T>,
    /// The id of the text input.
    id: Option<Id>,
    /// The content padding of the [`NumberInput`].
    padding: Padding,
    /// The text size of the [`NumberInput`].
    size: Option<Pixels>,
    /// The width of the [`NumberInput`].
    width: Length,
    /// The line height of the text.
    line_height: Option<LineHeight>,
    /// The alignment of the text.
    align_x: Option<text::Alignment>,
    /// The font of the text.
    font: Option<Font>,
    /// The ``on_change`` event of the [`NumberInput`].
    on_change: Option<Box<dyn 'a + Fn(T) -> Message>>,
    /// The ``on_submit`` event of the [`NumberInput`].
    on_submit: Option<Message>,
    /// The ``on_paste`` event of the [`NumberInput`]
    on_paste: Option<Box<dyn 'a + Fn(T) -> Message>>,
    /// The style class of the buttons, shared with their style functions.
    class: Rc<<Theme as number_input::Catalog>::Class<'a>>,
    /// The style class of the text input, shared with its style function.
    text_class: Rc<<Theme as text_input::Catalog>::Class<'a>>,
    /// Ignore mouse scroll events for the [`NumberInput`] Default is ``false``.
    ignore_scroll_events: bool,
    /// Ignore drawing increase and decrease buttons [`NumberInput`] Default is ``false``.
    ignore_buttons: bool,
}

/// What happens inside a [`NumberInput`].
#[derive(Debug, Clone)]
enum Interaction {
    /// The text was edited.
    Input(String),
    /// Text was pasted.
    Paste(String),
    /// Enter was pressed.
    Submit,
    /// The value is stepped up.
    Increase,
    /// The value is stepped down.
    Decrease,
}

/// The state of a [`NumberInput`].
#[derive(Debug, Default)]
struct State {
    /// The text being typed, which can differ from the value (`""`, `"-"`,
    /// `"1."`), and the value it was typed for.
    ///
    /// The text is only shown while the value stays the same.
    editing: Option<(String, String)>,
}

impl<'a, T, Message, Theme, Renderer> NumberInput<'a, T, Message, Theme, Renderer>
where
    T: Num + NumAssignOps + PartialOrd + Display + FromStr + Clone + Bounded + 'a,
    Message: Clone + 'a,
    Renderer: 'a + iced_core::text::Renderer + 'static,
    Theme: 'a + number_input::ExtendedCatalog + button::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as text_input::Catalog>::Class<'a>: From<text_input::StyleFn<'a, Theme>>,
{
    /// Creates a new [`NumberInput`].
    ///
    /// It expects:
    /// - the current value
    /// - the bound values
    /// - a function that produces a message when the [`NumberInput`] changes
    pub fn new<F>(value: &T, bounds: impl RangeBounds<T>, on_change: F) -> Self
    where
        F: 'a + Fn(T) -> Message + Clone,
    {
        Self {
            instance: Instance::new(Input {
                value: value.clone(),
                step: T::one(),
                min: bounds.start_bound().cloned(),
                max: bounds.end_bound().cloned(),
                id: None,
                padding: DEFAULT_PADDING,
                size: None,
                width: Length::Fixed(DEFAULT_WIDTH),
                line_height: None,
                align_x: None,
                font: None,
                on_change: Some(Box::new(on_change)),
                on_submit: None,
                on_paste: None,
                class: Rc::new(<Theme as number_input::Catalog>::default()),
                text_class: Rc::new(Theme::default_input()),
                ignore_scroll_events: false,
                ignore_buttons: false,
            }),
        }
    }
}

impl<'a, T, Message, Theme, Renderer> NumberInput<'a, T, Message, Theme, Renderer>
where
    Theme: number_input::ExtendedCatalog,
{
    /// The [`Component`] behind the [`NumberInput`].
    fn input(&mut self) -> &mut Input<'a, T, Message, Theme> {
        self.instance.component_mut()
    }

    /// Sets the [`Id`] of the underlying [`TextInput`](iced_widget::TextInput).
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.input().id = Some(id.into());
        self
    }

    /// Sets the message that should be produced when some valid text is typed into [`NumberInput`]
    ///
    /// If neither this method nor [`on_submit`](Self::on_submit) is called, the [`NumberInput`] will be disabled
    #[must_use]
    pub fn on_input<F>(mut self, callback: F) -> Self
    where
        F: 'a + Fn(T) -> Message,
    {
        self.input().on_change = Some(Box::new(callback));
        self
    }

    /// Sets the message that should be produced when some text is typed into the [`NumberInput`], if `Some`.
    ///
    /// If `None`, and there is no [`on_submit`](Self::on_submit), the [`NumberInput`] will be disabled.
    #[must_use]
    pub fn on_input_maybe<F>(mut self, callback: Option<F>) -> Self
    where
        F: 'a + Fn(T) -> Message,
    {
        self.input().on_change = callback.map(|callback| Box::new(callback) as Box<_>);
        self
    }

    /// Sets the message that should be produced when the [`NumberInput`] is
    /// focused and the enter key is pressed.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.input().on_submit = Some(message);
        self
    }

    /// Sets the message that should be produced when the [`NumberInput`] is
    /// focused and the enter key is pressed, if `Some`.
    ///
    /// If `None`, and there is no [`on_input`](Self::on_input), the [`NumberInput`] will be disabled.
    #[must_use]
    pub fn on_submit_maybe(mut self, message: Option<Message>) -> Self {
        self.input().on_submit = message;
        self
    }

    /// Sets the message that should be produced when some text is pasted into the [`NumberInput`], resulting in a valid value
    #[must_use]
    pub fn on_paste<F>(mut self, callback: F) -> Self
    where
        F: 'a + Fn(T) -> Message,
    {
        self.input().on_paste = Some(Box::new(callback));
        self
    }

    /// Sets the message that should be produced when some text is pasted into the [`NumberInput`], resulting in a valid value, if `Some`
    #[must_use]
    pub fn on_paste_maybe<F>(mut self, callback: Option<F>) -> Self
    where
        F: 'a + Fn(T) -> Message,
    {
        self.input().on_paste = callback.map(|callback| Box::new(callback) as Box<_>);
        self
    }

    /// Sets the [`Font`] of the [`Text`].
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.input().font = Some(font);
        self
    }

    /// Sets the width of the [`NumberInput`].
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.input().width = width.into();
        self
    }

    /// Sets the padding of the [`NumberInput`].
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.input().padding = padding.into();
        self
    }

    /// Sets the text size of the [`NumberInput`].
    #[must_use]
    pub fn set_size(mut self, size: impl Into<Pixels>) -> Self {
        self.input().size = Some(size.into());
        self
    }

    /// Sets the [`text::LineHeight`] of the [`NumberInput`].
    #[must_use]
    pub fn line_height(mut self, line_height: impl Into<LineHeight>) -> Self {
        self.input().line_height = Some(line_height.into());
        self
    }

    /// Sets the horizontal alignment of the [`NumberInput`].
    #[must_use]
    pub fn align_x(mut self, alignment: impl Into<text::Alignment>) -> Self {
        self.input().align_x = Some(alignment.into());
        self
    }

    /// Sets the style of the buttons of the [`NumberInput`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        <Theme as number_input::Catalog>::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.input().class = Rc::new((Box::new(style) as StyleFn<'a, Theme>).into());
        self
    }

    /// Sets the style of the input of the [`NumberInput`].
    #[must_use]
    pub fn input_style(
        mut self,
        style: impl Fn(&Theme, text_input::Status) -> text_input::Style + 'a,
    ) -> Self
    where
        <Theme as text_input::Catalog>::Class<'a>: From<text_input::StyleFn<'a, Theme>>,
    {
        self.input().text_class =
            Rc::new((Box::new(style) as text_input::StyleFn<'a, Theme>).into());
        self
    }

    /// Sets the class of the buttons of the [`NumberInput`].
    #[must_use]
    pub fn class(mut self, class: impl Into<<Theme as number_input::Catalog>::Class<'a>>) -> Self {
        self.input().class = Rc::new(class.into());
        self
    }

    /// Sets the min and max bounds of the [`NumberInput`].
    #[must_use]
    pub fn bounds(mut self, bounds: impl RangeBounds<T>) -> Self
    where
        T: Clone,
    {
        self.input().min = bounds.start_bound().cloned();
        self.input().max = bounds.end_bound().cloned();
        self
    }

    /// Sets the step of the [`NumberInput`].
    #[must_use]
    pub fn step(mut self, step: T) -> Self {
        self.input().step = step;
        self
    }

    /// Enable or disable increase and decrease buttons of the [`NumberInput`], by default this is set to
    /// ``false``.
    #[must_use]
    pub fn ignore_buttons(mut self, ignore: bool) -> Self {
        self.input().ignore_buttons = ignore;
        self
    }

    /// Enable or disable mouse scrolling events of the [`NumberInput`], by default this is set to
    /// ``false``.
    #[must_use]
    pub fn ignore_scroll(mut self, ignore: bool) -> Self {
        self.input().ignore_scroll_events = ignore;
        self
    }
}

forward_widget!(
    impl['a, T, Message, Theme, Renderer] NumberInput<'a, T, Message, Theme, Renderer>
        => <Message, Theme, Renderer>
    where [Theme: number_input::ExtendedCatalog]
);

impl<T, Message, Theme> Input<'_, T, Message, Theme>
where
    T: Num + PartialOrd + Clone + Bounded,
    Theme: number_input::ExtendedCatalog,
{
    /// `value` plus the step, or `None` if that would overflow `T`.
    ///
    /// `std::ops` panic on overflow, and only integers have checked operations.
    fn step_up(&self, value: &T) -> Option<T> {
        let overflows = if self.step > T::zero() {
            *value > T::max_value() - self.step.clone()
        } else {
            *value < T::min_value() - self.step.clone()
        };

        (!overflows).then(|| value.clone() + self.step.clone())
    }

    /// `value` minus the step, or `None` if that would overflow `T`.
    fn step_down(&self, value: &T) -> Option<T> {
        let overflows = if self.step > T::zero() {
            *value < T::min_value() + self.step.clone()
        } else {
            *value > T::max_value() + self.step.clone()
        };

        (!overflows).then(|| value.clone() - self.step.clone())
    }

    /// The smallest value the [`NumberInput`] can take.
    fn min(&self) -> T {
        match &self.min {
            Bound::Included(n) => n.clone(),
            Bound::Excluded(n) => self.step_up(n).unwrap_or_else(T::max_value),
            Bound::Unbounded => T::min_value(),
        }
    }

    /// The largest value the [`NumberInput`] can take.
    fn max(&self) -> T {
        match &self.max {
            Bound::Included(n) => n.clone(),
            Bound::Excluded(n) => self.step_down(n).unwrap_or_else(T::min_value),
            Bound::Unbounded => T::max_value(),
        }
    }

    /// Whether the value lies within the bounds.
    fn valid(&self, value: &T) -> bool {
        (match &self.min {
            Bound::Included(n) if *n > *value => false,
            Bound::Excluded(n) if *n >= *value => false,
            _ => true,
        }) && (match &self.max {
            Bound::Included(n) if *n < *value => false,
            Bound::Excluded(n) if *n <= *value => false,
            _ => true,
        })
    }

    /// Whether the value can be stepped up.
    fn can_increase(&self) -> bool {
        self.value < self.max()
    }

    /// Whether the value can be stepped down.
    fn can_decrease(&self) -> bool {
        self.value > self.min()
    }

    /// Whether the bounds leave no room for a value.
    fn disabled(&self) -> bool {
        match (&self.min, &self.max) {
            (Bound::Included(n) | Bound::Excluded(n), Bound::Included(m) | Bound::Excluded(m)) => {
                *n >= *m
            }
            _ => false,
        }
    }

    /// The value one step up, if it can be stepped up.
    fn increased(&self) -> Option<T> {
        if !self.can_increase() {
            return None;
        }

        // A step that overshoots, or overflows `T`, stops at the largest value.
        let max = self.max();
        let next = self
            .step_up(&self.value)
            .filter(|next| *next <= max && self.valid(next));

        Some(next.unwrap_or(max))
    }

    /// The value one step down, if it can be stepped down.
    fn decreased(&self) -> Option<T> {
        if !self.can_decrease() {
            return None;
        }

        let min = self.min();
        let next = self
            .step_down(&self.value)
            .filter(|next| *next >= min && self.valid(next));

        Some(next.unwrap_or(min))
    }

    /// Whether the user is still typing a number that `text` is the start of,
    /// like `""` or `"-"`.
    fn is_partial(&self, text: &str) -> bool {
        text.is_empty() || (text == "-" && self.min() < T::zero())
    }
}

impl<'a, T, Message, Theme, Renderer> Component<'a, Message, Theme, Renderer>
    for Input<'a, T, Message, Theme>
where
    T: Num + NumAssignOps + PartialOrd + Display + FromStr + Clone + Bounded + 'a,
    Message: Clone + 'a,
    Renderer: 'a + iced_core::text::Renderer + 'static,
    Theme: 'a + number_input::ExtendedCatalog + button::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
    <Theme as text_input::Catalog>::Class<'a>: From<text_input::StyleFn<'a, Theme>>,
{
    type State = State;
    type Event = Interaction;

    fn update(
        &self,
        state: &mut State,
        event: Interaction,
        _renderer: &Renderer,
    ) -> Option<Message> {
        match event {
            Interaction::Input(text) => {
                if self.is_partial(&text) {
                    state.editing = Some((text, self.value.to_string()));
                    return None;
                }

                let value = T::from_str(&text).ok().filter(|value| self.valid(value))?;
                state.editing = Some((text, value.to_string()));

                if value == self.value {
                    return None;
                }

                self.on_change.as_ref().map(|on_change| on_change(value))
            }
            Interaction::Paste(text) => {
                let value = T::from_str(text.trim())
                    .ok()
                    .filter(|value| self.valid(value))?;
                state.editing = None;

                match (&self.on_paste, &self.on_change) {
                    (Some(on_paste), _) => Some(on_paste(value)),
                    (None, Some(on_change)) => Some(on_change(value)),
                    (None, None) => None,
                }
            }
            Interaction::Submit => {
                state.editing = None;
                self.on_submit.clone()
            }
            Interaction::Increase => {
                state.editing = None;
                let value = self.increased()?;
                self.on_change.as_ref().map(|on_change| on_change(value))
            }
            Interaction::Decrease => {
                state.editing = None;
                let value = self.decreased()?;
                self.on_change.as_ref().map(|on_change| on_change(value))
            }
        }
    }

    fn view(&self, state: &State) -> impl iced_widget::Widget<Interaction, Theme, Renderer> + 'a {
        let current = self.value.to_string();
        let text = match &state.editing {
            Some((text, typed_for)) if *typed_for == current => text.clone(),
            _ => current,
        };

        let disabled = self.disabled();
        let editable = !disabled && (self.on_change.is_some() || self.on_submit.is_some());
        let input_class = Rc::clone(&self.text_class);

        let mut input = text_input::TextInput::new("", text)
            .width(self.width)
            .padding(self.padding)
            .on_input_maybe(editable.then_some(Interaction::Input))
            .on_paste_maybe(editable.then_some(Interaction::Paste))
            .on_submit_maybe(editable.then_some(Interaction::Submit))
            .style(move |theme: &Theme, status| {
                text_input::Catalog::style(theme, &input_class, status)
            });

        if let Some(id) = self.id.clone() {
            input = input.id(id);
        }
        if let Some(size) = self.size {
            input = input.size(size);
        }
        if let Some(line_height) = self.line_height {
            input = input.line_height(line_height);
        }
        if let Some(align_x) = self.align_x {
            input = input.align_x(align_x);
        }
        if let Some(font) = self.font {
            input = input.font(font);
        }

        let can_increase = editable && self.can_increase();
        let can_decrease = editable && self.can_decrease();

        let buttons = (!self.ignore_buttons).then(|| {
            let icon_size = self.size.unwrap_or(DEFAULT_TEXT_SIZE).0 * 2.5 / 4.0;

            // With little padding there is no room to stack the buttons, so they sit
            // side by side instead.
            let side_by_side = self.padding.top < DEFAULT_PADDING.top
                || self.padding.bottom < DEFAULT_PADDING.bottom
                || self.padding.right < DEFAULT_PADDING.right;

            container(step_buttons(
                &self.class,
                icon_size,
                side_by_side,
                can_increase,
                can_decrease,
            ))
            .align_right(Length::Fill)
            .center_y(Length::Fill)
            .padding(Padding {
                right: 1.0,
                ..Padding::ZERO
            })
        });

        Stepper {
            content: stack![input, buttons],
            can_increase,
            can_decrease,
            ignore_scroll: self.ignore_scroll_events || !editable,
        }
    }
}

/// Builds the increase and decrease buttons.
fn step_buttons<'a, Theme, Renderer>(
    class: &Rc<<Theme as number_input::Catalog>::Class<'a>>,
    icon_size: f32,
    side_by_side: bool,
    can_increase: bool,
    can_decrease: bool,
) -> iced_core::Element<'a, Interaction, Theme, Renderer>
where
    Renderer: 'a + iced_core::text::Renderer,
    Theme: 'a + number_input::Catalog + button::Catalog + text::Catalog,
    <Theme as button::Catalog>::Class<'a>: From<button::StyleFn<'a, Theme>>,
{
    let height = icon_size * 1.3;
    // Side by side, the buttons are a little narrower to leave room for the value.
    let width = if side_by_side { icon_size } else { height };

    let step_button = |step: Interaction, enabled: bool| {
        let (content, font, shaping) = match step {
            Interaction::Increase => up_open(),
            _ => down_open(),
        };
        let class = Rc::clone(class);

        button(
            Text::new(content)
                .size(icon_size)
                .font(font)
                .shaping(shaping)
                .line_height(LineHeight::Relative(1.3))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center),
        )
        .width(width)
        .height(height)
        .padding(0)
        .on_press_maybe(enabled.then_some(step))
        .style(move |theme: &Theme, status| {
            let status = match status {
                button::Status::Active => Status::Active,
                button::Status::Hovered => Status::Hovered,
                button::Status::Pressed => Status::Pressed,
                button::Status::Disabled => Status::Disabled,
            };
            let style = number_input::Catalog::style(theme, &class, status);

            button::Style {
                background: Some(
                    style
                        .button_background
                        .unwrap_or(Background::Color(Color::TRANSPARENT)),
                ),
                text_color: style.icon_color,
                border: Border {
                    radius: 3.0.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
    };

    let increase = step_button(Interaction::Increase, can_increase);
    let decrease = step_button(Interaction::Decrease, can_decrease);

    if side_by_side {
        row![increase, decrease].spacing(1)._boxed()
    } else {
        column![increase, decrease].spacing(1)._boxed()
    }
}

/// Steps the value with the arrow keys while the text input is focused, and
/// with the mouse wheel while the cursor is over the [`NumberInput`].
struct Stepper<W> {
    /// The text input and the buttons.
    content: W,
    /// Whether the value can be stepped up.
    can_increase: bool,
    /// Whether the value can be stepped down.
    can_decrease: bool,
    /// Whether the mouse wheel is ignored.
    ignore_scroll: bool,
}

/// An [`Operation`] that finds out whether a widget is focused.
struct IsFocused(bool);

impl Operation for IsFocused {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0 |= state.is_focused();
    }
}

impl<W> widget::Meta for Stepper<W> {}

impl<W, Theme, Renderer> Widget<Interaction, Theme, Renderer> for Stepper<W>
where
    W: Widget<Interaction, Theme, Renderer>,
{
    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn tag(&self) -> widget::tree::Tag {
        self.content.tag()
    }

    fn state(&self) -> widget::tree::State {
        self.content.state()
    }

    fn diff(&mut self, tree: &mut Tree) {
        self.content.diff(tree);
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(tree, renderer, limits);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Interaction>,
        viewport: &Rectangle,
    ) {
        let step = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named),
                text,
                modifiers,
                ..
            }) => {
                // Arrow keys that type text come from the numpad and are mislabeled.
                // See https://github.com/iced-rs/iced/pull/2278
                let has_text = !modifiers.command()
                    && text
                        .as_ref()
                        .is_some_and(|text| text.chars().any(|c| !c.is_control()));

                let step = match named {
                    keyboard::key::Named::ArrowUp if !has_text => Some(Interaction::Increase),
                    keyboard::key::Named::ArrowDown if !has_text => Some(Interaction::Decrease),
                    _ => None,
                };

                step.filter(|_| {
                    let mut is_focused = IsFocused(false);
                    self.content
                        .operate(tree, layout, viewport, renderer, &mut is_focused);
                    is_focused.0
                })
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if !self.ignore_scroll && cursor.is_over(layout.bounds()) =>
            {
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) =
                    delta;

                if *y == 0.0 {
                    None
                } else if y.is_sign_positive() {
                    Some(Interaction::Increase)
                } else {
                    Some(Interaction::Decrease)
                }
            }
            _ => None,
        };

        if let Some(step) = step {
            let can_step = match step {
                Interaction::Increase => self.can_increase,
                _ => self.can_decrease,
            };

            if can_step {
                shell.publish(step);
            }

            shell.capture_event();
            shell.request_redraw();
            return;
        }

        self.content
            .update(tree, event, layout, cursor, renderer, shell, viewport);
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
        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .operate(tree, layout, viewport, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Interaction, Theme, Renderer>> {
        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_widget::Renderer;

    #[derive(Clone, Debug, PartialEq)]
    #[allow(dead_code)]
    enum TestMessage {
        Changed(u32),
        Submit,
    }

    type TestNumberInput<'a> = NumberInput<'a, u32, TestMessage, iced_widget::Theme, Renderer>;
    type TestInput<'a> = Input<'a, u32, TestMessage, iced_widget::Theme>;

    /// The [`Component`] behind a [`NumberInput`].
    fn input<'b>(input: &'b TestNumberInput<'static>) -> std::cell::Ref<'b, TestInput<'static>> {
        input
            .instance
            .component()
            .expect("the number input has not been shown")
    }

    /// Feeds an [`Interaction`] to the [`Component`] of a [`NumberInput`].
    fn interact(
        number_input: &TestNumberInput<'static>,
        state: &mut State,
        event: Interaction,
    ) -> Option<TestMessage> {
        Component::<TestMessage, iced_widget::Theme, ()>::update(
            &*input(number_input),
            state,
            event,
            &(),
        )
    }

    #[test]
    fn number_input_new_creates_instance() {
        let value = 10u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed);
        let input = input(&number_input);

        assert_eq!(input.value, 10);
        assert_eq!(input.step, 1);
        assert!(matches!(input.min, Bound::Included(0)));
        assert!(matches!(input.max, Bound::Included(100)));
        assert!(!input.ignore_scroll_events);
        assert!(!input.ignore_buttons);
    }

    #[test]
    fn number_input_with_step() {
        let value = 10u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed).step(5);

        assert_eq!(input(&number_input).step, 5);
    }

    #[test]
    fn number_input_ignore_buttons() {
        let value = 10u32;
        let number_input =
            TestNumberInput::new(&value, 0..=100, TestMessage::Changed).ignore_buttons(true);

        assert!(input(&number_input).ignore_buttons);
    }

    #[test]
    fn number_input_ignore_scroll() {
        let value = 10u32;
        let number_input =
            TestNumberInput::new(&value, 0..=100, TestMessage::Changed).ignore_scroll(true);

        assert!(input(&number_input).ignore_scroll_events);
    }

    #[test]
    fn number_input_bounds() {
        let value = 50u32;
        let number_input =
            TestNumberInput::new(&value, 0..=100, TestMessage::Changed).bounds(10..=90);
        let input = input(&number_input);

        assert!(matches!(input.min, Bound::Included(10)));
        assert!(matches!(input.max, Bound::Included(90)));
    }

    #[test]
    fn number_input_can_increase() {
        let value = 50u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed).step(10);

        assert!(input(&number_input).can_increase());
    }

    #[test]
    fn number_input_cannot_increase_at_max() {
        let value = 100u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed);

        assert!(!input(&number_input).can_increase());
    }

    #[test]
    fn number_input_can_decrease() {
        let value = 50u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed).step(10);

        assert!(input(&number_input).can_decrease());
    }

    #[test]
    fn number_input_cannot_decrease_at_min() {
        let value = 0u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed);

        assert!(!input(&number_input).can_decrease());
    }

    #[test]
    fn number_input_valid_value() {
        let value = 50u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed);
        let input = input(&number_input);

        assert!(input.valid(&50));
        assert!(input.valid(&0));
        assert!(input.valid(&100));
        assert!(!input.valid(&150));
    }

    #[test]
    fn number_input_min_max_values() {
        let value = 50u32;
        let number_input = TestNumberInput::new(&value, 10..=90, TestMessage::Changed);
        let input = input(&number_input);

        assert_eq!(input.min(), 10);
        assert_eq!(input.max(), 90);
    }

    #[test]
    fn number_input_min_max_with_excluded_bounds() {
        let value = 50u32;
        let number_input = TestNumberInput::new(&value, 10..90, TestMessage::Changed).step(1);
        let input = input(&number_input);

        // Range 10..90 means start is Included(10), end is Excluded(90)
        assert_eq!(input.min(), 10); // Included bound
        assert_eq!(input.max(), 89); // Excluded bound - step
    }

    #[test]
    fn number_input_disabled_when_bounds_too_tight() {
        let value = 50u32;
        // When min == max (50..=50), the widget is disabled because there's no room to change
        let number_input = TestNumberInput::new(&value, 50..=50, TestMessage::Changed);
        assert!(input(&number_input).disabled());

        // When min < max, the widget is not disabled
        let number_input = TestNumberInput::new(&value, 49..=50, TestMessage::Changed);
        assert!(!input(&number_input).disabled());
    }

    #[test]
    fn number_input_does_not_overflow_when_max_is_type_min() {
        // Regression test for #419: unsigned bounds whose max() is 0 must not
        // panic with "attempt to subtract with overflow".
        type U8Input<'a> = NumberInput<'a, u8, TestMessage, iced_widget::Theme, Renderer>;

        let value = 0u8;

        // Inclusive `0..=0`, as in the minimal reproduction.
        let number_input: U8Input = NumberInput::new(&value, 0..=0u8, |_| TestMessage::Submit);
        let input = number_input.instance.component().expect("not shown");
        assert!(!input.can_increase());
        assert!(!input.can_decrease());
        drop(input);

        // Exclusive `0..1`, as produced by `0..vector.len()` for a one-element vector.
        let number_input: U8Input = NumberInput::new(&value, 0..1u8, |_| TestMessage::Submit);
        let input = number_input.instance.component().expect("not shown");
        assert!(!input.can_increase());
        assert!(!input.can_decrease());
    }

    #[test]
    fn number_input_steps_do_not_overflow() {
        type U8Input<'a> = NumberInput<'a, u8, TestMessage, iced_widget::Theme, Renderer>;

        let value = 250u8;
        let number_input: U8Input = NumberInput::new(&value, .., |_| TestMessage::Submit).step(10);
        let input = number_input.instance.component().expect("not shown");

        assert_eq!(input.increased(), Some(255));
        assert_eq!(input.decreased(), Some(240));
    }

    /// <https://github.com/iced-rs/iced_aw/issues/446>
    #[test]
    fn number_input_without_room_to_step_does_not_panic() {
        for number_input in [
            TestNumberInput::new(&0, 0..=0, TestMessage::Changed),
            TestNumberInput::new(&0, 0..0, TestMessage::Changed),
        ] {
            let input = input(&number_input);

            assert_eq!(input.increased(), None);
            assert_eq!(input.decreased(), None);
        }
    }

    #[test]
    fn number_input_signed_steps_do_not_overflow() {
        type I8Input<'a> = NumberInput<'a, i8, TestMessage, iced_widget::Theme, Renderer>;
        type I64Input<'a> = NumberInput<'a, i64, TestMessage, iced_widget::Theme, Renderer>;

        let step = |value: i8, bounds: (Bound<i8>, Bound<i8>), step: i8| {
            let number_input: I8Input =
                NumberInput::new(&value, bounds, |_| TestMessage::Submit).step(step);
            let input = number_input.instance.component().expect("not shown");

            (input.decreased(), input.increased())
        };

        // From one end to the other of `-100..=100` is more than an `i8` holds.
        let wide = (Bound::Included(-100), Bound::Included(100));
        assert_eq!(step(-100, wide, 1), (None, Some(-99)));
        assert_eq!(step(100, wide, 1), (Some(99), None));

        let unbounded = (Bound::Unbounded, Bound::Unbounded);
        assert_eq!(step(-120, unbounded, 10), (Some(i8::MIN), Some(-110)));
        assert_eq!(step(120, unbounded, 10), (Some(110), Some(i8::MAX)));

        for value in [-5, 0, 5] {
            let number_input: I64Input = NumberInput::new(&value, .., |_| TestMessage::Submit);
            let input = number_input.instance.component().expect("not shown");

            assert_eq!(input.decreased(), Some(value - 1));
            assert_eq!(input.increased(), Some(value + 1));
        }
    }

    #[test]
    fn number_input_excluded_bounds_at_the_ends_of_the_type_do_not_overflow() {
        type U8Input<'a> = NumberInput<'a, u8, TestMessage, iced_widget::Theme, Renderer>;

        for (value, bounds) in [
            (u8::MAX, (Bound::Excluded(u8::MAX), Bound::Unbounded)),
            (0, (Bound::Unbounded, Bound::Excluded(0))),
        ] {
            let number_input: U8Input = NumberInput::new(&value, bounds, |_| TestMessage::Submit);
            let input = number_input.instance.component().expect("not shown");

            assert_eq!(input.decreased(), None);
            assert_eq!(input.increased(), None);
        }
    }

    #[test]
    fn number_input_different_values() {
        let test_values = [(0, 0..=100), (50, 0..=100), (100, 0..=100), (25, 10..=50)];

        for (value, range) in test_values {
            let number_input = TestNumberInput::new(&value, range, TestMessage::Changed);
            assert_eq!(input(&number_input).value, value);
        }
    }

    #[test]
    fn number_input_with_on_submit() {
        let value = 10u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed)
            .on_submit(TestMessage::Submit);

        assert!(input(&number_input).on_submit.is_some());
    }

    #[test]
    fn number_input_padding() {
        let value = 10u32;
        let custom_padding = Padding::new(10.0);
        let number_input =
            TestNumberInput::new(&value, 0..=100, TestMessage::Changed).padding(custom_padding);

        assert_eq!(input(&number_input).padding, custom_padding);
    }

    #[test]
    fn number_input_size() {
        let value = 10u32;
        let number_input =
            TestNumberInput::new(&value, 0..=100, TestMessage::Changed).set_size(20.0);

        assert_eq!(input(&number_input).size, Some(Pixels(20.0)));
    }

    #[test]
    fn number_input_width() {
        let value = 10u32;
        let number_input = TestNumberInput::new(&value, 0..=100, TestMessage::Changed).width(200);

        assert_eq!(input(&number_input).width, Length::Fixed(200.0));
    }

    #[test]
    fn typing_a_valid_number_changes_the_value() {
        let number_input = TestNumberInput::new(&10, 0..=100, TestMessage::Changed);
        let mut state = State::default();

        let message = interact(&number_input, &mut state, Interaction::Input("42".into()));

        assert_eq!(message, Some(TestMessage::Changed(42)));
    }

    #[test]
    fn typing_out_of_bounds_or_not_a_number_is_ignored() {
        let number_input = TestNumberInput::new(&10, 0..=100, TestMessage::Changed);
        let mut state = State::default();

        assert_eq!(
            interact(&number_input, &mut state, Interaction::Input("420".into())),
            None
        );
        assert_eq!(
            interact(&number_input, &mut state, Interaction::Input("4a".into())),
            None
        );
        assert!(state.editing.is_none());
    }

    #[test]
    fn clearing_the_text_keeps_it_until_the_value_changes() {
        let number_input = TestNumberInput::new(&10, 0..=100, TestMessage::Changed);
        let mut state = State::default();

        let message = interact(&number_input, &mut state, Interaction::Input(String::new()));

        assert_eq!(message, None);
        assert_eq!(state.editing, Some((String::new(), "10".to_owned())));
    }

    #[test]
    fn stepping_produces_the_next_value() {
        let number_input = TestNumberInput::new(&10, 0..=100, TestMessage::Changed).step(5);
        let mut state = State::default();

        assert_eq!(
            interact(&number_input, &mut state, Interaction::Increase),
            Some(TestMessage::Changed(15))
        );
        assert_eq!(
            interact(&number_input, &mut state, Interaction::Decrease),
            Some(TestMessage::Changed(5))
        );
    }

    #[test]
    fn stepping_stops_at_the_bounds() {
        let number_input = TestNumberInput::new(&98, 0..=100, TestMessage::Changed).step(5);
        let mut state = State::default();

        assert_eq!(
            interact(&number_input, &mut state, Interaction::Increase),
            Some(TestMessage::Changed(100))
        );

        let number_input = TestNumberInput::new(&100, 0..=100, TestMessage::Changed);
        assert_eq!(
            interact(&number_input, &mut state, Interaction::Increase),
            None
        );
    }

    #[test]
    fn pasting_uses_on_paste_when_set() {
        let number_input = TestNumberInput::new(&10, 0..=100, TestMessage::Changed)
            .on_paste(|_| TestMessage::Submit);
        let mut state = State::default();

        assert_eq!(
            interact(&number_input, &mut state, Interaction::Paste(" 7 ".into())),
            Some(TestMessage::Submit)
        );
    }
}
