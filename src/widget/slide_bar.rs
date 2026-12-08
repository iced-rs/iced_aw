//! A bar that can be clicked or dragged to pick a value from a range.
//!
//! *This API requires the following crate features to be activated: `slide_bar`*
//!
//! [`SlideBar`] is composed from iced's own [`slider`](fn@iced_widget::slider) (with its handle hidden
//! and its rail stretched to the full height) inside a styled [`container`](fn@iced_widget::container).

use crate::widget::component::{Instance, forward_widget};
use iced_core::{Border, Color, Element, Length, Widget, renderer};
use iced_widget::{container, responsive, slider};
use num_traits::{AsPrimitive, FromPrimitive};

use std::{ops::RangeInclusive, rc::Rc};

/// Constant Default height of `SlideBar`.
pub const DEFAULT_HEIGHT: f32 = 30.0;

/// A widget that draws a `SlideBar`
#[allow(missing_debug_implementations)]
pub struct SlideBar<'a, T, Message, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer> {
    /// The configuration, turned into stock widgets when iced first asks for it.
    instance: Instance<'a, Config<'a, T, Message>, Message, Theme, Renderer>,
}

/// The configuration of a [`SlideBar`].
struct Config<'a, T, Message> {
    /// Width of the bar
    width: Length,
    /// Height of the bar
    height: Option<Length>,
    /// Color of the bar
    color: Color,
    /// Background color of the bar
    background: Option<Color>,
    /// Border radius of the bar
    border_radius: f32,
    /// Border width of the bar
    border_width: f32,
    /// Border color of the bar
    border_color: Color,
    /// value Range
    range: RangeInclusive<T>,
    /// smallest value within moveable limitations.
    step: T,
    /// Value of the bar
    value: T,
    /// Change event of the bar when a value is modified
    on_change: Box<dyn Fn(T) -> Message + 'a>,
    /// Release event when the mouse is released.
    on_release: Option<Message>,
}

impl<'a, T, Message, Theme, Renderer> SlideBar<'a, T, Message, Theme, Renderer>
where
    T: 'a + Copy + From<u8> + PartialOrd + AsPrimitive<f64> + FromPrimitive,
    Message: 'a + Clone,
    Theme: 'a + slider::Catalog + container::Catalog,
    <Theme as slider::Catalog>::Class<'a>: From<slider::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'a + renderer::Renderer,
{
    /// Creates a new [`SlideBar`].
    ///
    /// It expects:
    ///   * an inclusive range of possible values
    ///   * the current value of the [`SlideBar`]
    ///   * a function that will be called when the [`SlideBar`] is dragged.
    ///   * the new value of the [`SlideBar`] and must produce a `Message`.
    pub fn new<F>(range: RangeInclusive<T>, value: T, on_change: F) -> Self
    where
        F: 'a + Fn(T) -> Message,
    {
        let value = if value >= *range.start() {
            value
        } else {
            *range.start()
        };

        let value = if value <= *range.end() {
            value
        } else {
            *range.end()
        };

        Self {
            instance: Instance::with(
                Config {
                    width: Length::Fill,
                    height: None,
                    color: Color::from([0.5; 3]),
                    background: None,
                    border_radius: 5.0,
                    border_width: 1.0,
                    border_color: Color::BLACK,
                    step: T::from(1),
                    value,
                    range,
                    on_change: Box::new(on_change),
                    on_release: None,
                },
                build,
            ),
        }
    }
}

impl<'a, T, Message, Theme, Renderer> SlideBar<'a, T, Message, Theme, Renderer> {
    /// The configuration of the [`SlideBar`].
    fn config(&mut self) -> &mut Config<'a, T, Message> {
        self.instance.component_mut()
    }

    /// Sets the release message of the [`SlideBar`].
    /// This is called when the mouse is released from the slider.
    ///
    /// Typically, the user's interaction with the slider is finished when this message is produced.
    /// This is useful if you need to spawn a long-running task from the slider's result, where
    /// the default `on_change` message could create too many events.
    #[must_use]
    pub fn on_release(mut self, on_release: Message) -> Self {
        self.config().on_release = Some(on_release);
        self
    }

    /// Sets the width of the [`SlideBar`].
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.config().width = width.into();
        self
    }

    /// Sets the height of the [`SlideBar`].
    #[must_use]
    pub fn height(mut self, height: Option<Length>) -> Self {
        self.config().height = height;
        self
    }

    /// Sets the step size of the [`SlideBar`].
    #[must_use]
    pub fn step(mut self, step: impl Into<T>) -> Self {
        self.config().step = step.into();
        self
    }

    /// Sets the color of the filled part of the [`SlideBar`].
    #[must_use]
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.config().color = color.into();
        self
    }

    /// Sets the background color of the [`SlideBar`], white by default.
    #[must_use]
    pub fn background(mut self, background: impl Into<Color>) -> Self {
        self.config().background = Some(background.into());
        self
    }

    /// Sets the border radius of the [`SlideBar`].
    #[must_use]
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.config().border_radius = radius;
        self
    }

    /// Sets the border width of the [`SlideBar`].
    #[must_use]
    pub fn border_width(mut self, width: f32) -> Self {
        self.config().border_width = width;
        self
    }

    /// Sets the border color of the [`SlideBar`].
    #[must_use]
    pub fn border_color(mut self, color: impl Into<Color>) -> Self {
        self.config().border_color = color.into();
        self
    }
}

forward_widget!(
    impl['a, T, Message, Theme, Renderer] SlideBar<'a, T, Message, Theme, Renderer>
        => <Message, Theme, Renderer>
    where []
);

/// Builds a [`SlideBar`] from iced's own widgets.
fn build<'a, T, Message, Theme, Renderer>(
    config: Config<'a, T, Message>,
) -> Element<'a, Message, Theme, Renderer>
where
    T: 'a + Copy + From<u8> + PartialOrd + AsPrimitive<f64> + FromPrimitive,
    Message: 'a + Clone,
    Theme: 'a + slider::Catalog + container::Catalog,
    <Theme as slider::Catalog>::Class<'a>: From<slider::StyleFn<'a, Theme>>,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'a + renderer::Renderer,
{
    let Config {
        width,
        height,
        color,
        background,
        border_radius,
        border_width,
        border_color,
        range,
        step,
        value,
        on_change,
        on_release,
    } = config;

    let height = height.unwrap_or(Length::Fixed(DEFAULT_HEIGHT));
    let on_change: Rc<dyn Fn(T) -> Message + 'a> = Rc::from(on_change);

    // The slider only takes a pixel height, so measure the space we were given
    // and stretch its rail over all of it.
    let bar = responsive(move |size| {
        let on_change = Rc::clone(&on_change);

        let bar = slider(range.clone(), value, move |value| on_change(value))
            .step(step)
            .height(size.height)
            .style(move |_, _| slider::Style {
                rail: slider::Rail {
                    backgrounds: (color.into(), Color::TRANSPARENT.into()),
                    width: size.height,
                    border: Border {
                        radius: border_radius.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                },
                handle: slider::Handle {
                    shape: slider::HandleShape::Rectangle {
                        width: 0,
                        border_radius: 0.0.into(),
                    },
                    background: Color::TRANSPARENT.into(),
                    border_width: 0.0,
                    border_color: Color::TRANSPARENT,
                },
            });

        match on_release.clone() {
            Some(message) => bar.on_release(message),
            None => bar,
        }
    })
    .width(width)
    .height(height);

    container(bar)
        .width(width)
        .height(height)
        .style(move |_| container::Style {
            background: Some(background.unwrap_or(Color::WHITE).into()),
            border: Border {
                radius: border_radius.into(),
                width: border_width,
                color: border_color,
            },
            ..container::Style::default()
        })
        ._boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    enum Message {
        Changed(#[allow(dead_code)] u32),
    }

    type Bar = SlideBar<'static, u32, Message>;

    fn config(bar: &Bar) -> std::cell::Ref<'_, Config<'static, u32, Message>> {
        bar.instance
            .component()
            .expect("the slide bar has not been shown")
    }

    #[test]
    fn test_slide_bar_new() {
        let slider = Bar::new(0..=100, 50, Message::Changed);
        assert_eq!(config(&slider).value, 50);
        assert_eq!(*config(&slider).range.start(), 0);
        assert_eq!(*config(&slider).range.end(), 100);
    }

    #[test]
    fn test_slide_bar_value_clamped_to_range() {
        // Value below range
        let slider = Bar::new(10..=100, 5, Message::Changed);
        assert_eq!(config(&slider).value, 10);

        // Value above range
        let slider = Bar::new(0..=50, 100, Message::Changed);
        assert_eq!(config(&slider).value, 50);

        // Value within range
        let slider = Bar::new(0..=100, 50, Message::Changed);
        assert_eq!(config(&slider).value, 50);
    }

    #[test]
    fn test_slide_bar_with_step() {
        let slider = Bar::new(0u32..=100, 50, Message::Changed).step(10u32);
        assert_eq!(config(&slider).step, 10);
    }

    #[test]
    fn test_slide_bar_with_on_release() {
        let slider = Bar::new(0..=100, 50, Message::Changed).on_release(Message::Changed(0));
        assert!(config(&slider).on_release.is_some());
    }

    #[test]
    fn test_slide_bar_with_width() {
        let slider = Bar::new(0..=100, 50, Message::Changed).width(Length::Fixed(300.0));
        assert_eq!(config(&slider).width, Length::Fixed(300.0));
    }

    #[test]
    fn test_slide_bar_with_height() {
        let slider = Bar::new(0..=100, 50, Message::Changed).height(Some(Length::Fixed(50.0)));
        assert_eq!(config(&slider).height, Some(Length::Fixed(50.0)));
    }

    #[test]
    fn test_slide_bar_style_setters() {
        let slider = Bar::new(0..=100, 50, Message::Changed)
            .color(Color::BLACK)
            .background(Color::WHITE)
            .border_radius(2.0)
            .border_width(3.0)
            .border_color(Color::WHITE);
        let config = config(&slider);
        assert_eq!(config.color, Color::BLACK);
        assert_eq!(config.background, Some(Color::WHITE));
        assert_eq!(config.border_radius, 2.0);
        assert_eq!(config.border_width, 3.0);
        assert_eq!(config.border_color, Color::WHITE);
    }
}
