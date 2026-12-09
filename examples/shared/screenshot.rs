//! Runs an example, or takes a screenshot of it.
//!
//! When the `ICED_AW_SCREENSHOT` environment variable is set, an example does
//! not open a window. It boots its application in the `Simulator` of
//! `iced_test`, plays the given [`Step`]s, and saves what it shows as a PNG
//! image at the path in the variable.
//!
//! `just screenshots` does this for every example.
#![allow(dead_code)]

use iced::Program;
use iced::theme::{self, Base};
use iced::window;
use iced::{Event, Point, mouse};

/// Something done to an example before its screenshot is taken.
#[derive(Debug, Clone, Copy)]
pub enum Step {
    /// Clicks the widget with the given text, and updates the application
    /// with the messages this produces.
    Click(&'static str),
    /// Clicks at the given position in the window, and updates the
    /// application with the messages this produces.
    ClickAt(f32, f32),
    /// Clicks the widget with the given text, ignoring the messages this
    /// produces, so the state the widgets keep themselves stays.
    Tap(&'static str),
    /// Right clicks the widget with the given text, ignoring the messages
    /// this produces.
    RightClick(&'static str),
    /// Moves the mouse cursor over the widget with the given text.
    Hover(&'static str),
    /// Scrolls down this many pixels, with the mouse cursor in the middle of
    /// the window.
    Scroll(f32),
}

/// Runs the application, or takes a screenshot of it after the given steps
/// when `ICED_AW_SCREENSHOT` is set.
pub fn run<P>(application: iced::Application<P>, steps: &[Step]) -> iced::Result
where
    P: Program + 'static,
    P::Message: iced::message::MaybeDebug + iced::message::MaybeClone,
    P::Renderer: iced::advanced::renderer::Headless,
{
    match std::env::var_os("ICED_AW_SCREENSHOT") {
        Some(path) => {
            screenshot(&application, steps, std::path::Path::new(&path));
            Ok(())
        }
        None => application.run(),
    }
}

/// Takes a screenshot of the application after the given steps, and saves it
/// at the given path.
fn screenshot<P>(application: &P, steps: &[Step], path: &std::path::Path)
where
    P: Program + 'static,
    P::Renderer: iced::advanced::renderer::Headless,
{
    let window = window::Id::unique();
    let size = application
        .window()
        .map_or(window::Settings::default().size, |settings| settings.size);
    let (mut state, _) = application.boot();

    // Clicks that produce messages update the application, which is then
    // shown again in a new simulator.
    let mut start = 0;
    let mut steps_left = steps;

    let snapshot = loop {
        let mut ui = iced_test::Simulator::with_size(
            application.settings(),
            size,
            application.view(&state, window),
        );

        let mut messages = Vec::new();

        for (index, step) in steps_left.iter().enumerate() {
            match *step {
                Step::Click(text) | Step::Tap(text) => {
                    let _ = ui
                        .click(text)
                        .unwrap_or_else(|error| panic!("can't click {text:?}: {error}"));
                }
                Step::ClickAt(x, y) => {
                    press(&mut ui, Point::new(x, y), mouse::Button::Left);
                }
                Step::RightClick(text) => {
                    let center = center(&mut ui, text);
                    press(&mut ui, center, mouse::Button::Right);
                }
                Step::Hover(text) => {
                    let center = center(&mut ui, text);
                    move_to(&mut ui, center);
                }
                Step::Scroll(pixels) => {
                    move_to(&mut ui, Point::new(size.width / 2.0, size.height / 2.0));
                    let _ = ui.simulate([Event::Mouse(mouse::Event::WheelScrolled {
                        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -pixels },
                    })]);
                }
            }

            // Let the widgets that track the cursor or animate catch up.
            ui.draw(&theme(application, &state, window));

            let drained: Vec<_> = ui.drain().collect();

            if let Step::Click(_) | Step::ClickAt(..) = step
                && !drained.is_empty()
            {
                messages = drained;
                start = index + 1;
                break;
            }
        }

        if messages.is_empty() {
            break ui
                .snapshot(&theme(application, &state, window))
                .expect("the simulator takes a snapshot");
        }

        drop(ui);

        for message in messages {
            let _ = application.update(&mut state, message);
        }

        steps_left = &steps_left[start..];
        start = 0;
    };

    // The simulator names the image after its renderer; give it the asked name.
    let directory = path.parent().unwrap_or(std::path::Path::new("."));
    std::fs::create_dir_all(directory).expect("the screenshot directory is created");

    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let base = directory.join(&stem);

    let renderer_images = |directory: &std::path::Path| {
        std::fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|candidate| {
                candidate
                    .extension()
                    .is_some_and(|extension| extension == "png")
                    && candidate
                        .file_stem()
                        .is_some_and(|name| name.to_string_lossy().starts_with(&format!("{stem}-")))
            })
            .collect::<Vec<_>>()
    };

    for old in renderer_images(directory) {
        let _ = std::fs::remove_file(old);
    }

    let _ = snapshot
        .matches_image(&base)
        .expect("the screenshot is saved");

    let saved = renderer_images(directory)
        .into_iter()
        .next()
        .expect("the simulator saved the screenshot");

    std::fs::rename(&saved, path).expect("the screenshot is renamed");
}

/// The simulator an example is shown in.
type Simulator<'a, Message, Theme, Renderer> = iced_test::Simulator<'a, Message, Theme, Renderer>;

/// The center of the widget with the given text.
fn center<'a, Message, Theme, Renderer>(
    ui: &mut Simulator<'a, Message, Theme, Renderer>,
    text: &str,
) -> Point
where
    Message: 'a,
    Theme: Base + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::renderer::Headless + 'a,
{
    ui.find(text)
        .unwrap_or_else(|error| panic!("can't find {text:?}: {error}"))
        .visible_bounds()
        .unwrap_or_else(|| panic!("{text:?} is not visible"))
        .center()
}

/// Moves the mouse cursor to the given position.
fn move_to<'a, Message, Theme, Renderer>(
    ui: &mut Simulator<'a, Message, Theme, Renderer>,
    position: Point,
) where
    Message: 'a,
    Theme: Base + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::renderer::Headless + 'a,
{
    ui.point_at(position);
    let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
}

/// Presses and releases the given mouse button at the given position.
fn press<'a, Message, Theme, Renderer>(
    ui: &mut Simulator<'a, Message, Theme, Renderer>,
    position: Point,
    button: mouse::Button,
) where
    Message: 'a,
    Theme: Base + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::renderer::Headless + 'a,
{
    move_to(ui, position);
    let _ = ui.simulate([
        Event::Mouse(mouse::Event::ButtonPressed(button)),
        Event::Mouse(mouse::Event::ButtonReleased(button)),
    ]);
}

/// The theme the application is shown with.
fn theme<P: Program>(application: &P, state: &P::State, window: window::Id) -> P::Theme {
    application
        .theme(state, window)
        .unwrap_or_else(|| <P::Theme as Base>::default(theme::Mode::None))
}
