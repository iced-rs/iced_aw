//! Use a color picker as an input element for picking colors.
//!
//! *This API requires the following crate features to be activated: `color_picker`*

use crate::{
    color_picker,
    core::color::{HexString, Hsv},
    style::{
        self,
        color_picker::{Status, Style},
    },
};

use crate::iced_aw_font::advanced_text::{cancel, ok};
use iced_core::{
    Alignment, Border, Color, Event, Length, Overlay, Padding, Pixels, Point, Rectangle,
    Renderer as _, Shell, Size, Text, Vector, Widget,
    alignment::{Horizontal, Vertical},
    event, keyboard,
    layout::Limits,
    mouse::{self, Cursor},
    overlay, renderer,
    text::Renderer as _,
    touch,
    widget::{self, tree::Tree},
};
use iced_widget::{
    Button, Column, Renderer, Row,
    canvas::{self, LineCap, Path, Stroke},
    graphics::geometry::Renderer as _,
    space,
    text::{self, Wrapping},
};
use std::collections::HashMap;

use super::node::{Node, NodeLayout, layout_widget, measure};

/// The padding around the elements.
const PADDING: Padding = Padding::new(10.0);
/// The spacing between the element.
const SPACING: Pixels = Pixels(15.0);
/// The spacing between the buttons.
const BUTTON_SPACING: Pixels = Pixels(5.0);

/// The step value of the keyboard change of the sat/value color values.
const SAT_VALUE_STEP: f32 = 0.005;
/// The step value of the keyboard change of the hue color value.
const HUE_STEP: i32 = 1;
/// The step value of the keyboard change of the RGBA color values.
const RGBA_STEP: i16 = 1;

/// The overlay of the [`ColorPicker`](crate::widget::ColorPicker).
#[allow(missing_debug_implementations)]
pub struct ColorPickerOverlay<'a, 'b, Message, Theme>
where
    Message: Clone,
    Theme: style::color_picker::Catalog + iced_widget::button::Catalog + iced_widget::text::Catalog,
    'b: 'a,
{
    /// The state of the [`ColorPickerOverlay`].
    state: &'a mut State,
    /// The cancel button of the [`ColorPickerOverlay`].
    cancel_button: &'a mut Button<'b, Message, iced_widget::Text<'b, Theme>, Theme>,
    /// The submit button of the [`ColorPickerOverlay`].
    submit_button: &'a mut Button<'b, Message, iced_widget::Text<'b, Theme>, Theme>,
    /// The function that produces a message when the submit button of the [`ColorPickerOverlay`].
    on_submit: &'a dyn Fn(Color) -> Message,
    /// Optional function that produces a message when the color changes during selection (real-time updates).
    on_color_change: Option<&'a dyn Fn(Color) -> Message>,
    /// The position of the [`ColorPickerOverlay`].
    position: Point,
    /// The style of the [`ColorPickerOverlay`].
    class: &'a <Theme as style::color_picker::Catalog>::Class<'b>,
    /// The reference to the tree holding the state of this overlay.
    tree: &'a mut Tree,
    viewport: Rectangle,
    /// The layout of the overlay, computed when it is created.
    node: Node,
    /// The size of the window the overlay is shown in.
    window: Size,
}

impl<'a, 'b, Message, Theme> ColorPickerOverlay<'a, 'b, Message, Theme>
where
    Message: 'static + Clone,
    Theme: 'a
        + style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
    'b: 'a,
{
    /// Creates a new [`ColorPickerOverlay`] on the given position.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        state: &'a mut color_picker::State,
        buttons: &'a mut [Button<'b, Message, iced_widget::Text<'b, Theme>, Theme>; 2],
        on_submit: &'a dyn Fn(Color) -> Message,
        on_color_change: Option<&'a dyn Fn(Color) -> Message>,
        position: Point,
        class: &'a <Theme as style::color_picker::Catalog>::Class<'b>,
        tree: &'a mut Tree,
        viewport: Rectangle,
    ) -> Self {
        let color_picker::State { overlay_state, .. } = state;

        let [cancel_button, submit_button] = buttons;

        ColorPickerOverlay {
            state: overlay_state,
            cancel_button,
            submit_button,
            on_submit,
            on_color_change,
            position,
            class,
            tree,
            viewport,
            node: Node::default(),
            window: Size::ZERO,
        }
    }

    /// Turn this [`ColorPickerOverlay`] into an overlay [`Element`](overlay::Element).
    #[must_use]
    pub fn overlay(
        mut self,
        renderer: &Renderer,
        window: Size,
    ) -> overlay::Element<'a, Message, Theme, Renderer> {
        self.node = self.layout(renderer, window);
        self.window = window;
        overlay::Element::new(Box::new(self))
    }

    /// Force redraw all components if the internal state was changed
    fn clear_cache(&self) {
        self.state.clear_cache();
    }

    /// The event handling for the HSV color area.
    fn on_event_hsv_color(
        &mut self,
        event: &Event,
        layout: NodeLayout<'_>,
        cursor: Cursor,
        shell: &mut Shell<Message>,
    ) -> event::Status {
        let mut hsv_color_children = layout.children();

        let mut color_changed = false;

        let sat_value_bounds = hsv_color_children
            .next()
            .expect("widget: Layout should have a sat/value layout")
            .bounds();
        let hue_bounds = hsv_color_children
            .next()
            .expect("widget: Layout should have a hue layout")
            .bounds();

        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => match delta {
                mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => {
                    let move_value =
                        |value: u16, y: f32| ((i32::from(value) + y as i32).rem_euclid(360)) as u16;

                    if cursor.is_over(hue_bounds) {
                        self.state.set_hsv(Hsv {
                            hue: move_value(self.state.hsv.hue, *y),
                            ..self.state.hsv
                        });
                        color_changed = true;
                    }
                }
            },
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if cursor.is_over(sat_value_bounds) {
                    self.state.color_bar_dragged = ColorBarDragged::SatValue;
                    self.state.focus = Focus::SatValue;
                }
                if cursor.is_over(hue_bounds) {
                    self.state.color_bar_dragged = ColorBarDragged::Hue;
                    self.state.focus = Focus::Hue;
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.state.color_bar_dragged = ColorBarDragged::None;
            }
            _ => {}
        }

        let dragged = match self.state.color_bar_dragged {
            ColorBarDragged::SatValue => Some(sat_value_bounds),
            ColorBarDragged::Hue => Some(hue_bounds),
            _ => None,
        };

        if let Some(bounds) = dragged {
            color_changed |= self.state.drag(cursor, bounds);
        }

        if color_changed {
            // Call on_color_change callback for real-time updates
            if let Some(on_color_change) = self.on_color_change {
                shell.publish(on_color_change(self.state.color));
            }
        }

        if color_changed || dragged.is_some() {
            event::Status::Captured
        } else {
            event::Status::Ignored
        }
    }

    /// The event handling for the RGBA color area.
    #[allow(clippy::too_many_lines)]
    fn on_event_rgba_color(
        &mut self,
        event: &Event,
        layout: NodeLayout<'_>,
        cursor: Cursor,
        shell: &mut Shell<Message>,
    ) -> event::Status {
        let mut rgba_color_children = layout.children();
        let mut color_changed = false;

        let mut red_row_children = rgba_color_children
            .next()
            .expect("widget: Layout should have a red row layout")
            .children();
        let _ = red_row_children.next();
        let red_bar_bounds = red_row_children
            .next()
            .expect("widget: Layout should have a red bar layout")
            .bounds();

        let mut green_row_children = rgba_color_children
            .next()
            .expect("widget: Layout should have a green row layout")
            .children();
        let _ = green_row_children.next();
        let green_bar_bounds = green_row_children
            .next()
            .expect("widget: Layout should have a green bar layout")
            .bounds();

        let mut blue_row_children = rgba_color_children
            .next()
            .expect("widget: Layout should have a blue row layout")
            .children();
        let _ = blue_row_children.next();
        let blue_bar_bounds = blue_row_children
            .next()
            .expect("widget: Layout should have a blue bar layout")
            .bounds();

        let mut alpha_row_children = rgba_color_children
            .next()
            .expect("widget: Layout should have an alpha row layout")
            .children();
        let _ = alpha_row_children.next();
        let alpha_bar_bounds = alpha_row_children
            .next()
            .expect("widget: Layout should have an alpha bar layout")
            .bounds();

        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => match delta {
                mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => {
                    let move_value =
                        //|value: f32, y: f32| (value * 255.0 + y).clamp(0.0, 255.0) / 255.0;
                        |value: f32, y: f32| value.mul_add(255.0, y).clamp(0.0, 255.0) / 255.0;

                    let color = self.state.color;

                    if cursor.is_over(red_bar_bounds) {
                        self.state.set_color(Color {
                            r: move_value(color.r, *y),
                            ..color
                        });
                        color_changed = true;
                    }
                    if cursor.is_over(green_bar_bounds) {
                        self.state.set_color(Color {
                            g: move_value(color.g, *y),
                            ..color
                        });
                        color_changed = true;
                    }
                    if cursor.is_over(blue_bar_bounds) {
                        self.state.set_color(Color {
                            b: move_value(color.b, *y),
                            ..color
                        });
                        color_changed = true;
                    }
                    if cursor.is_over(alpha_bar_bounds) {
                        self.state.set_color(Color {
                            a: move_value(color.a, *y),
                            ..color
                        });
                        color_changed = true;
                    }
                }
            },
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if cursor.is_over(red_bar_bounds) {
                    self.state.color_bar_dragged = ColorBarDragged::Red;
                    self.state.focus = Focus::Red;
                }
                if cursor.is_over(green_bar_bounds) {
                    self.state.color_bar_dragged = ColorBarDragged::Green;
                    self.state.focus = Focus::Green;
                }
                if cursor.is_over(blue_bar_bounds) {
                    self.state.color_bar_dragged = ColorBarDragged::Blue;
                    self.state.focus = Focus::Blue;
                }
                if cursor.is_over(alpha_bar_bounds) {
                    self.state.color_bar_dragged = ColorBarDragged::Alpha;
                    self.state.focus = Focus::Alpha;
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.state.color_bar_dragged = ColorBarDragged::None;
            }
            _ => {}
        }

        let dragged = match self.state.color_bar_dragged {
            ColorBarDragged::Red => Some(red_bar_bounds),
            ColorBarDragged::Green => Some(green_bar_bounds),
            ColorBarDragged::Blue => Some(blue_bar_bounds),
            ColorBarDragged::Alpha => Some(alpha_bar_bounds),
            _ => None,
        };

        if let Some(bounds) = dragged {
            color_changed |= self.state.drag(cursor, bounds);
        }

        if color_changed {
            // Call on_color_change callback for real-time updates
            if let Some(on_color_change) = self.on_color_change {
                shell.publish(on_color_change(self.state.color));
            }
        }

        if color_changed || dragged.is_some() {
            event::Status::Captured
        } else {
            event::Status::Ignored
        }
    }

    /// The even handling for the keyboard input.
    fn on_event_keyboard(&mut self, event: &Event, shell: &mut Shell<Message>) -> event::Status {
        if self.state.focus == Focus::None {
            return event::Status::Ignored;
        }

        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event {
            let mut status = event::Status::Ignored;

            if matches!(key, keyboard::Key::Named(keyboard::key::Named::Tab)) {
                if self.state.keyboard_modifiers.shift() {
                    self.state.focus = self.state.focus.previous();
                } else {
                    self.state.focus = self.state.focus.next();
                }
                // TODO: maybe place this better
                self.clear_cache();
            } else {
                let sat_value_handle = |key_code: &keyboard::Key, hsv_color: &mut Hsv| {
                    let mut status = event::Status::Ignored;

                    match key_code {
                        keyboard::Key::Named(keyboard::key::Named::ArrowLeft) => {
                            hsv_color.saturation -= SAT_VALUE_STEP;
                            status = event::Status::Captured;
                        }
                        keyboard::Key::Named(keyboard::key::Named::ArrowRight) => {
                            hsv_color.saturation += SAT_VALUE_STEP;
                            status = event::Status::Captured;
                        }
                        keyboard::Key::Named(keyboard::key::Named::ArrowUp) => {
                            hsv_color.value -= SAT_VALUE_STEP;
                            status = event::Status::Captured;
                        }
                        keyboard::Key::Named(keyboard::key::Named::ArrowDown) => {
                            hsv_color.value += SAT_VALUE_STEP;
                            status = event::Status::Captured;
                        }
                        _ => {}
                    }

                    hsv_color.saturation = hsv_color.saturation.clamp(0.0, 1.0);
                    hsv_color.value = hsv_color.value.clamp(0.0, 1.0);

                    status
                };

                let hue_handle = |key_code: &keyboard::Key, hsv_color: &mut Hsv| {
                    let mut status = event::Status::Ignored;

                    let mut value = i32::from(hsv_color.hue);

                    match key_code {
                        keyboard::Key::Named(
                            keyboard::key::Named::ArrowLeft | keyboard::key::Named::ArrowDown,
                        ) => {
                            value -= HUE_STEP;
                            status = event::Status::Captured;
                        }
                        keyboard::Key::Named(
                            keyboard::key::Named::ArrowRight | keyboard::key::Named::ArrowUp,
                        ) => {
                            value += HUE_STEP;
                            status = event::Status::Captured;
                        }
                        _ => {}
                    }

                    hsv_color.hue = value.rem_euclid(360) as u16;

                    status
                };

                let rgba_bar_handle = |key_code: &keyboard::Key, value: &mut f32| {
                    let mut byte_value = (*value * 255.0) as i16;
                    let mut status = event::Status::Captured;

                    match key_code {
                        keyboard::Key::Named(
                            keyboard::key::Named::ArrowLeft | keyboard::key::Named::ArrowDown,
                        ) => {
                            byte_value -= RGBA_STEP;
                            status = event::Status::Captured;
                        }
                        keyboard::Key::Named(
                            keyboard::key::Named::ArrowRight | keyboard::key::Named::ArrowUp,
                        ) => {
                            byte_value += RGBA_STEP;
                            status = event::Status::Captured;
                        }
                        _ => {}
                    }
                    *value = f32::from(byte_value.clamp(0, 255)) / 255.0;

                    status
                };

                match self.state.focus {
                    Focus::SatValue | Focus::Hue => {
                        let mut hsv = self.state.hsv;

                        status = if self.state.focus == Focus::SatValue {
                            sat_value_handle(key, &mut hsv)
                        } else {
                            hue_handle(key, &mut hsv)
                        };

                        if status == event::Status::Captured {
                            self.state.set_hsv(hsv);
                        }
                    }
                    Focus::Red | Focus::Green | Focus::Blue | Focus::Alpha => {
                        let mut color = self.state.color;
                        let value = match self.state.focus {
                            Focus::Red => &mut color.r,
                            Focus::Green => &mut color.g,
                            Focus::Blue => &mut color.b,
                            _ => &mut color.a,
                        };

                        status = rgba_bar_handle(key, value);
                        self.state.set_color(color);
                    }
                    _ => {}
                }

                // If color changed via keyboard, call on_color_change callback
                if status == event::Status::Captured
                    && let Some(on_color_change) = self.on_color_change
                {
                    shell.publish(on_color_change(self.state.color));
                }
            }

            status
        } else if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            self.state.keyboard_modifiers = *modifiers;
            event::Status::Ignored
        } else {
            event::Status::Ignored
        }
    }
}

impl<'a, Message, Theme> ColorPickerOverlay<'a, '_, Message, Theme>
where
    Message: 'static + Clone,
    Theme: 'a
        + style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
{
    /// Lays out the overlay in a window of the given size.
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> Node {
        let (max_width, max_height) = if bounds.width > bounds.height {
            (600.0, 300.0)
        } else {
            (300.0, 600.0)
        };

        let limits = Limits::new(Size::ZERO, bounds)
            .shrink(PADDING)
            .width(Length::Fill.max(max_width))
            .height(Length::Fill.max(max_height));

        // The trees of the buttons come first.
        if self.tree.children.len() < 2 {
            self.tree.children.resize_with(2, Tree::empty);
        }
        Tree::diff::<Message, Theme, Renderer>(
            &mut self.tree.children[0],
            &mut *self.cancel_button,
        );
        Tree::diff::<Message, Theme, Renderer>(
            &mut self.tree.children[1],
            &mut *self.submit_button,
        );

        let fill = || space().width(Length::Fill).height(Length::Fill);
        let divider = if bounds.width > bounds.height {
            measure::<(), Theme, Renderer>(
                Row::from_vec(vec![fill(), fill()])
                    .spacing(SPACING)
                    .width(Length::Fill)
                    .height(Length::Fill),
                renderer,
                &limits,
            )
        } else {
            measure::<(), Theme, Renderer>(
                Column::from_vec(vec![fill(), fill()])
                    .spacing(SPACING)
                    .width(Length::Fill)
                    .height(Length::Fill),
                renderer,
                &limits,
            )
        };

        let mut divider_children = divider.children().iter();

        let block1_bounds = divider_children
            .next()
            .expect("Divider should have a first child")
            .bounds();
        let block2_bounds = divider_children
            .next()
            .expect("Divider should have a second child")
            .bounds();

        // ----------- Block 1 ----------------------
        let block1_node = block1_layout(self, renderer, block1_bounds);

        // ----------- Block 2 ----------------------
        let block2_node = block2_layout(self, renderer, block2_bounds);

        let (width, height) = if bounds.width > bounds.height {
            (
                block1_node.size().width + block2_node.size().width + SPACING.0, // + (2.0 * PADDING as f32),
                block2_node.size().height,
            )
        } else {
            (
                block2_node.size().width,
                block1_node.size().height + block2_node.size().height + SPACING.0,
            )
        };

        let mut node =
            Node::with_children(Size::new(width, height), vec![block1_node, block2_node]);

        node.center_and_bounce(self.position, bounds);
        node
    }
}

impl<'a, Message, Theme> Overlay<Message, Theme, Renderer>
    for ColorPickerOverlay<'a, '_, Message, Theme>
where
    Message: 'static + Clone,
    Theme: 'a
        + style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
{
    fn update(
        &mut self,
        event: &Event,
        cursor: Cursor,
        renderer: &Renderer,
        shell: &mut Shell<Message>,
    ) {
        let node = self.node.clone();
        let layout = NodeLayout::new(&node);
        if event::Status::Captured == self.on_event_keyboard(event, shell) {
            self.clear_cache();
            shell.capture_event();
            shell.request_redraw();
            return;
        }

        let mut children = layout.children();
        // ----------- Block 1 ----------------------
        let block1_layout = children
            .next()
            .expect("widget: Layout should have a 1. block layout");
        let hsv_color_status = self.on_event_hsv_color(event, block1_layout, cursor, shell);
        // ----------- Block 1 end ------------------

        // ----------- Block 2 ----------------------
        let mut block2_children = children
            .next()
            .expect("widget: Layout should have a 2. block layout")
            .children();

        // ----------- RGB Color -----------------------
        let rgba_color_layout = block2_children
            .next()
            .expect("widget: Layout should have a RGBA color layout");
        let rgba_color_status = self.on_event_rgba_color(event, rgba_color_layout, cursor, shell);

        let mut fake_messages = iced_core::shell::Bus::<Message>::new();

        // ----------- Text input ----------------------
        let _text_input_layout = block2_children
            .next()
            .expect("widget: Layout should have a hex text layout");

        // ----------- Buttons -------------------------
        let cancel_button_layout = block2_children
            .next()
            .expect("widget: Layout should have a cancel button layout for a ColorPicker");
        self.cancel_button.update(
            &mut self.tree.children[0],
            event,
            cancel_button_layout.to_layout(),
            cursor,
            renderer,
            shell,
            &layout.bounds(),
        );

        let submit_button_layout = block2_children
            .next()
            .expect("widget: Layout should have a submit button layout for a ColorPicker");
        self.submit_button.update(
            &mut self.tree.children[1],
            event,
            submit_button_layout.to_layout(),
            cursor,
            renderer,
            &mut shell.local(&mut fake_messages),
            &layout.bounds(),
        );

        if !fake_messages.is_empty() {
            shell.publish((self.on_submit)(self.state.color));
            shell.capture_event();
            shell.request_redraw();
        }
        // ----------- Block 2 end ------------------

        if hsv_color_status == event::Status::Captured
            || rgba_color_status == event::Status::Captured
        {
            self.clear_cache();
            shell.capture_event();
            shell.request_redraw();
        }
    }

    fn mouse_interaction(&self, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        let layout = NodeLayout::new(&self.node);
        let mut children = layout.children();

        let mouse_interaction = mouse::Interaction::default();

        // Block 1
        let block1_layout = children
            .next()
            .expect("Graphics: Layout should have a 1. block layout");
        let mut block1_mouse_interaction = mouse::Interaction::default();
        // HSV color
        let mut hsv_color_children = block1_layout.children();
        let sat_value_layout = hsv_color_children
            .next()
            .expect("Graphics: Layout should have a sat/value layout");
        if cursor.is_over(sat_value_layout.bounds()) {
            block1_mouse_interaction = block1_mouse_interaction.max(mouse::Interaction::Pointer);
        }
        let hue_layout = hsv_color_children
            .next()
            .expect("Graphics: Layout should have a hue layout");
        if cursor.is_over(hue_layout.bounds()) {
            block1_mouse_interaction = block1_mouse_interaction.max(mouse::Interaction::Pointer);
        }

        // Block 2
        let block2_layout = children
            .next()
            .expect("Graphics: Layout should have a 2. block layout");
        let mut block2_mouse_interaction = mouse::Interaction::default();
        let mut block2_children = block2_layout.children();
        // RGBA color
        let rgba_color_layout = block2_children
            .next()
            .expect("Graphics: Layout should have a RGBA color layout");
        let mut rgba_color_children = rgba_color_layout.children();

        let f = |layout: NodeLayout<'_>, cursor: Cursor| {
            let mut children = layout.children();

            let _label_layout = children.next();
            let bar_layout = children
                .next()
                .expect("Graphics: Layout should have a bar layout");

            if cursor.is_over(bar_layout.bounds()) {
                mouse::Interaction::ResizingHorizontally
            } else {
                mouse::Interaction::default()
            }
        };
        let red_row_layout = rgba_color_children
            .next()
            .expect("Graphics: Layout should have a red row layout");
        block2_mouse_interaction = block2_mouse_interaction.max(f(red_row_layout, cursor));
        let green_row_layout = rgba_color_children
            .next()
            .expect("Graphics: Layout should have a green row layout");
        block2_mouse_interaction = block2_mouse_interaction.max(f(green_row_layout, cursor));
        let blue_row_layout = rgba_color_children
            .next()
            .expect("Graphics: Layout should have a blue row layout");
        block2_mouse_interaction = block2_mouse_interaction.max(f(blue_row_layout, cursor));
        let alpha_row_layout = rgba_color_children
            .next()
            .expect("Graphics: Layout should have an alpha row layout");
        block2_mouse_interaction = block2_mouse_interaction.max(f(alpha_row_layout, cursor));

        let _hex_text_layout = block2_children.next();

        // Buttons
        let cancel_button_layout = block2_children
            .next()
            .expect("Graphics: Layout should have a cancel button layout for a ColorPicker");
        let cancel_mouse_interaction = self.cancel_button.mouse_interaction(
            &self.tree.children[1],
            cancel_button_layout.to_layout(),
            cursor,
            &self.viewport,
            renderer,
        );

        let submit_button_layout = block2_children
            .next()
            .expect("Graphics: Layout should have a submit button layout for a ColorPicker");
        let submit_mouse_interaction = self.submit_button.mouse_interaction(
            &self.tree.children[1],
            submit_button_layout.to_layout(),
            cursor,
            &self.viewport,
            renderer,
        );

        mouse_interaction
            .max(block1_mouse_interaction)
            .max(block2_mouse_interaction)
            .max(cancel_mouse_interaction)
            .max(submit_mouse_interaction)
    }

    fn operate(&mut self, renderer: &Renderer, operation: &mut dyn widget::Operation) {
        let node = self.node.clone();
        let layout = NodeLayout::new(&node);
        let mut children = layout.children();

        // Skip block 1 (HSV color area)
        let _block1_layout = children.next();

        // Block 2 contains the buttons
        if let Some(block2_layout) = children.next() {
            let mut block2_children = block2_layout.children();

            // Skip rgba_colors, hex_text
            let _rgba_layout = block2_children.next();
            let _hex_text_layout = block2_children.next();

            // Operate on cancel button
            if let Some(cancel_layout) = block2_children.next() {
                Widget::operate(
                    &mut *self.cancel_button,
                    &mut self.tree.children[0],
                    cancel_layout.to_layout(),
                    &self.viewport,
                    renderer,
                    operation,
                );
            }

            // Operate on submit button
            if let Some(submit_layout) = block2_children.next() {
                Widget::operate(
                    &mut *self.submit_button,
                    &mut self.tree.children[1],
                    submit_layout.to_layout(),
                    &self.viewport,
                    renderer,
                    operation,
                );
            }
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: Cursor,
    ) {
        let layout = NodeLayout::new(&self.node);
        renderer.with_layer(Rectangle::with_size(self.window), |renderer| {
            let bounds = layout.bounds();
            let mut children = layout.children();

            let mut style_sheet: HashMap<Status, Style> = HashMap::new();
            let _ = style_sheet.insert(
                Status::Active,
                style::color_picker::Catalog::style(theme, self.class, Status::Active),
            );
            let _ = style_sheet.insert(
                Status::Selected,
                style::color_picker::Catalog::style(theme, self.class, Status::Selected),
            );
            let _ = style_sheet.insert(
                Status::Hovered,
                style::color_picker::Catalog::style(theme, self.class, Status::Hovered),
            );
            let _ = style_sheet.insert(
                Status::Focused,
                style::color_picker::Catalog::style(theme, self.class, Status::Focused),
            );

            let mut style_state = Status::Active;
            if self.state.focus == Focus::Overlay {
                style_state = style_state.max(Status::Focused);
            }
            if cursor.is_over(bounds) {
                style_state = style_state.max(Status::Hovered);
            }

            if (bounds.width > 0.) && (bounds.height > 0.) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: Border {
                            radius: style_sheet[&style_state].border_radius.into(),
                            width: style_sheet[&style_state].border_width,
                            color: style_sheet[&style_state].border_color,
                        },
                        ..renderer::Quad::default()
                    },
                    style_sheet[&style_state].background,
                );
            }

            // ----------- Block 1 ----------------------
            let block1_layout = children
                .next()
                .expect("Graphics: Layout should have a 1. block layout");
            block1(renderer, self, block1_layout, cursor, &style_sheet);

            // ----------- Block 2 ----------------------
            let block2_layout = children
                .next()
                .expect("Graphics: Layout should have a 2. block layout");
            block2(
                renderer,
                self,
                block2_layout,
                cursor,
                theme,
                style,
                &bounds,
                &style_sheet,
            );
        });
    }
}

/// Defines the layout of the 1. block of the color picker containing the HSV part.
fn block1_layout<'a, Message, Theme>(
    _color_picker: &mut ColorPickerOverlay<'_, '_, Message, Theme>,
    renderer: &Renderer,
    bounds: Rectangle,
) -> Node
where
    Message: 'static + Clone,
    Theme: 'a
        + style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
{
    let block1_limits = Limits::new(Size::ZERO, bounds.size())
        .width(Length::Fill)
        .height(Length::Fill);

    let block1_node = measure::<(), Theme, Renderer>(
        Column::from_vec(vec![
            space().width(Length::Fill).height(Length::FillPortion(7)),
            space().width(Length::Fill).height(Length::FillPortion(1)),
        ])
        .spacing(PADDING.y() / 2.) // Average vertical padding
        .width(Length::Fill)
        .height(Length::Fill),
        renderer,
        &block1_limits,
    );

    block1_node.move_to(Point::new(bounds.x + PADDING.left, bounds.y + PADDING.top))
}

/// Defines the layout of the 2. block of the color picker containing the RGBA part, Hex and buttons.
fn block2_layout<'a, Message, Theme>(
    color_picker: &mut ColorPickerOverlay<'_, '_, Message, Theme>,
    renderer: &Renderer,
    bounds: Rectangle,
) -> Node
where
    Message: 'static + Clone,
    Theme: 'a
        + style::color_picker::Catalog
        + iced_widget::button::Catalog
        + iced_widget::text::Catalog,
{
    let block2_limits = Limits::new(Size::ZERO, bounds.size())
        .width(Length::Fill)
        .height(Length::Fill);

    // Pre-Buttons TODO: get rid of it
    let cancel_limits = block2_limits;
    let cancel_button = layout_widget(
        &mut *color_picker.cancel_button,
        &mut color_picker.tree.children[0],
        renderer,
        &cancel_limits,
    );

    let hex_text_limits = block2_limits;

    let mut hex_text_layout = Node::new(hex_text_limits.resolve(
        Length::Fill,
        Length::Fixed(renderer.text_size().0 + PADDING.y()),
        Size::ZERO,
    ));

    let block2_limits = block2_limits.shrink(Size::new(
        0.0,
        cancel_button.bounds().height + hex_text_layout.bounds().height + 2.0 * SPACING.0,
    ));

    // RGBA Colors
    let rgba_row = || {
        Row::from_vec(vec![
            widget::Text::new("X:")
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                ._boxed(),
            space()
                .width(Length::FillPortion(5))
                .height(Length::Fill)
                ._boxed(),
            widget::Text::new("XXX")
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                ._boxed(),
        ])
        .align_y(Alignment::Center)
        .spacing(SPACING)
        .padding(PADDING)
        .width(Length::Fill)
        .height(Length::Fill)
    };
    let rgba_colors = Column::from_vec((0..4).map(|_| rgba_row()).collect())
        .width(Length::Fill)
        .height(Length::Fill);

    let mut rgba_colors = measure::<(), Theme, Renderer>(rgba_colors, renderer, &block2_limits);

    let rgba_bounds = rgba_colors.bounds();
    rgba_colors = rgba_colors.move_to(Point::new(
        rgba_bounds.x + PADDING.left,
        rgba_bounds.y + PADDING.top,
    ));
    let rgba_bounds = rgba_colors.bounds();

    // Hex text
    let hex_bounds = hex_text_layout.bounds();
    hex_text_layout = hex_text_layout.move_to(Point::new(
        hex_bounds.x + PADDING.left,
        hex_bounds.y + rgba_bounds.height + PADDING.top + SPACING.0,
    ));
    let hex_bounds = hex_text_layout.bounds();

    let button_max_width = ((rgba_bounds.width / 2.0) - BUTTON_SPACING.0).max(0.0);

    let cancel_limits = block2_limits.width(Length::Fill.max(button_max_width));
    let mut cancel_button = layout_widget(
        &mut *color_picker.cancel_button,
        &mut color_picker.tree.children[0],
        renderer,
        &cancel_limits,
    );

    let submit_limits = block2_limits.width(Length::Fill.max(button_max_width));
    let mut submit_button = layout_widget(
        &mut *color_picker.submit_button,
        &mut color_picker.tree.children[1],
        renderer,
        &submit_limits,
    );

    let cancel_bounds = cancel_button.bounds();
    cancel_button = cancel_button.move_to(Point::new(
        cancel_bounds.x + PADDING.left,
        cancel_bounds.y + rgba_bounds.height + hex_bounds.height + PADDING.top + 2.0 * SPACING.0,
    ));
    let cancel_bounds = cancel_button.bounds();

    let submit_bounds = submit_button.bounds();
    submit_button = submit_button.move_to(Point::new(
        submit_bounds.x + rgba_colors.bounds().width - submit_bounds.width + PADDING.left,
        submit_bounds.y + rgba_bounds.height + hex_bounds.height + PADDING.top + 2.0 * SPACING.0,
    ));

    Node::with_children(
        Size::new(
            rgba_bounds.width + PADDING.x(),
            rgba_bounds.height
                + hex_bounds.height
                + cancel_bounds.height
                + PADDING.y()
                + (2.0 * SPACING.0),
        ),
        vec![rgba_colors, hex_text_layout, cancel_button, submit_button],
    )
    .move_to(Point::new(bounds.x, bounds.y))
}

/// Draws the 1. block of the color picker containing the HSV part.
fn block1<Message, Theme>(
    renderer: &mut Renderer,
    color_picker: &ColorPickerOverlay<'_, '_, Message, Theme>,
    layout: NodeLayout<'_>,
    cursor: Cursor,
    style_sheet: &HashMap<Status, Style>,
) where
    Message: Clone,
    Theme: style::color_picker::Catalog + iced_widget::button::Catalog + iced_widget::text::Catalog,
{
    // ----------- Block 1 ----------------------
    let hsv_color_layout = layout;

    // ----------- HSV Color ----------------------
    hsv_color(
        renderer,
        color_picker,
        hsv_color_layout,
        cursor,
        style_sheet,
    );

    // ----------- Block 1 end ------------------
}

/// Draws the 2. block of the color picker containing the RGBA part, Hex and buttons.
#[allow(clippy::too_many_arguments)]
fn block2<Message, Theme>(
    renderer: &mut Renderer,
    color_picker: &ColorPickerOverlay<'_, '_, Message, Theme>,
    layout: NodeLayout<'_>,
    cursor: Cursor,
    theme: &Theme,
    style: &renderer::Style,
    viewport: &Rectangle,
    style_sheet: &HashMap<Status, Style>,
) where
    Message: 'static + Clone,
    Theme: style::color_picker::Catalog + iced_widget::button::Catalog + iced_widget::text::Catalog,
{
    // ----------- Block 2 ----------------------
    let mut block2_children = layout.children();

    // ----------- RGBA Color ----------------------
    let rgba_color_layout = block2_children
        .next()
        .expect("Graphics: Layout should have a RGBA color layout");
    rgba_color(
        renderer,
        rgba_color_layout,
        &color_picker.state.color,
        cursor,
        style,
        style_sheet,
        color_picker.state.focus,
    );

    // ----------- Hex text ----------------------
    let hex_text_layout = block2_children
        .next()
        .expect("Graphics: Layout should have a hex text layout");
    hex_text(
        renderer,
        hex_text_layout,
        &color_picker.state.color,
        cursor,
        style,
        style_sheet,
        color_picker.state.focus,
    );

    // ----------- Buttons -------------------------
    let cancel_button_layout = block2_children
        .next()
        .expect("Graphics: Layout should have a cancel button layout for a ColorPicker");

    color_picker.cancel_button.draw(
        &color_picker.tree.children[0],
        renderer,
        theme,
        style,
        cancel_button_layout.to_layout(),
        cursor,
        viewport,
    );

    let submit_button_layout = block2_children
        .next()
        .expect("Graphics: Layout should have a submit button layout for a ColorPicker");

    color_picker.submit_button.draw(
        &color_picker.tree.children[1],
        renderer,
        theme,
        style,
        submit_button_layout.to_layout(),
        cursor,
        viewport,
    );

    // Buttons are not focusable right now...
    if color_picker.state.focus == Focus::Cancel {
        let bounds = cancel_button_layout.bounds();
        if (bounds.width > 0.) && (bounds.height > 0.) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: style_sheet[&Status::Focused].border_radius.into(),
                        width: style_sheet[&Status::Focused].border_width,
                        color: style_sheet[&Status::Focused].border_color,
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }
    }

    if color_picker.state.focus == Focus::Submit {
        let bounds = submit_button_layout.bounds();
        if (bounds.width > 0.) && (bounds.height > 0.) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: style_sheet[&Status::Focused].border_radius.into(),
                        width: style_sheet[&Status::Focused].border_width,
                        color: style_sheet[&Status::Focused].border_color,
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }
    }
    // ----------- Block 2 end ------------------
}

/// Draws the HSV color area.
#[allow(clippy::too_many_lines)]
fn hsv_color<Message, Theme>(
    renderer: &mut Renderer,
    color_picker: &ColorPickerOverlay<'_, '_, Message, Theme>,
    layout: NodeLayout<'_>,
    cursor: Cursor,
    style_sheet: &HashMap<Status, Style>,
) where
    Message: Clone,
    Theme: style::color_picker::Catalog + iced_widget::button::Catalog + iced_widget::text::Catalog,
{
    let mut hsv_color_children = layout.children();
    let hsv_color = color_picker.state.hsv;

    let sat_value_layout = hsv_color_children
        .next()
        .expect("Graphics: Layout should have a sat/value layout");
    let mut sat_value_style_state = Status::Active;
    if color_picker.state.focus == Focus::SatValue {
        sat_value_style_state = sat_value_style_state.max(Status::Focused);
    }
    if cursor.is_over(sat_value_layout.bounds()) {
        sat_value_style_state = sat_value_style_state.max(Status::Hovered);
    }

    let geometry = color_picker.state.sat_value_canvas_cache.draw(
        renderer,
        sat_value_layout.bounds().size(),
        |frame| {
            let column_count = frame.width() as u16;
            let row_count = frame.height() as u16;

            for column in 0..column_count {
                for row in 0..row_count {
                    let saturation = f32::from(column) / frame.width();
                    let value = f32::from(row) / frame.height();

                    frame.fill_rectangle(
                        Point::new(f32::from(column), f32::from(row)),
                        Size::new(1.0, 1.0),
                        Color::from(Hsv::from_hsv(hsv_color.hue, saturation, value)),
                    );
                }
            }

            let stroke = Stroke {
                style: canvas::Style::Solid(
                    Hsv {
                        hue: 0,
                        saturation: 0.0,
                        value: 1.0 - hsv_color.value,
                    }
                    .into(),
                ),
                width: 3.0,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };

            let saturation = hsv_color.saturation * frame.width();
            let value = hsv_color.value * frame.height();

            frame.stroke(
                &Path::line(
                    Point::new(saturation, 0.0),
                    Point::new(saturation, frame.height()),
                ),
                stroke,
            );

            frame.stroke(
                &Path::line(Point::new(0.0, value), Point::new(frame.width(), value)),
                stroke,
            );

            let stroke = Stroke {
                style: canvas::Style::Solid(
                    style_sheet
                        .get(&sat_value_style_state)
                        .expect("Style Sheet not found.")
                        .bar_border_color,
                ),
                width: 2.0,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };

            frame.stroke(
                &Path::rectangle(
                    Point::new(0.0, 0.0),
                    Size::new(frame.size().width - 0.0, frame.size().height - 0.0),
                ),
                stroke,
            );
        },
    );

    let translation = Vector::new(sat_value_layout.bounds().x, sat_value_layout.bounds().y);
    renderer.with_translation(translation, |renderer| {
        renderer.draw_geometry(geometry);
    });

    let hue_layout = hsv_color_children
        .next()
        .expect("Graphics: Layout should have a hue layout");
    let mut hue_style_state = Status::Active;
    if color_picker.state.focus == Focus::Hue {
        hue_style_state = hue_style_state.max(Status::Focused);
    }
    if cursor.is_over(hue_layout.bounds()) {
        hue_style_state = hue_style_state.max(Status::Hovered);
    }

    let geometry =
        color_picker
            .state
            .hue_canvas_cache
            .draw(renderer, hue_layout.bounds().size(), |frame| {
                let column_count = frame.width() as u16;

                for column in 0..column_count {
                    let hue = (f32::from(column) * 360.0 / frame.width()) as u16;

                    let hsv_color = Hsv::from_hsv(hue, 1.0, 1.0);
                    let stroke = Stroke {
                        style: canvas::Style::Solid(hsv_color.into()),
                        width: 1.0,
                        line_cap: LineCap::Round,
                        ..Stroke::default()
                    };

                    frame.stroke(
                        &Path::line(
                            Point::new(f32::from(column), 0.0),
                            Point::new(f32::from(column), frame.height()),
                        ),
                        stroke,
                    );
                }

                let stroke = Stroke {
                    style: canvas::Style::Solid(Color::BLACK),
                    width: 3.0,
                    line_cap: LineCap::Round,
                    ..Stroke::default()
                };

                let column = f32::from(hsv_color.hue) * frame.width() / 360.0;

                frame.stroke(
                    &Path::line(Point::new(column, 0.0), Point::new(column, frame.height())),
                    stroke,
                );

                let stroke = Stroke {
                    style: canvas::Style::Solid(
                        style_sheet
                            .get(&hue_style_state)
                            .expect("Style Sheet not found.")
                            .bar_border_color,
                    ),
                    width: 2.0,
                    line_cap: LineCap::Round,
                    ..Stroke::default()
                };

                frame.stroke(
                    &Path::rectangle(
                        Point::new(0.0, 0.0),
                        Size::new(frame.size().width, frame.size().height),
                    ),
                    stroke,
                );
            });

    let translation = Vector::new(hue_layout.bounds().x, hue_layout.bounds().y);
    renderer.with_translation(translation, |renderer| {
        renderer.draw_geometry(geometry);
    });
}

/// Draws the RGBA color area.
#[allow(clippy::too_many_lines)]
fn rgba_color(
    renderer: &mut Renderer,
    layout: NodeLayout<'_>,
    color: &Color,
    cursor: Cursor,
    style: &renderer::Style,
    style_sheet: &HashMap<Status, Style>,
    focus: Focus,
) {
    let mut rgba_color_children = layout.children();

    let f = |renderer: &mut Renderer,
             layout: NodeLayout<'_>,
             label: &str,
             color: Color,
             value: f32,
             cursor: Cursor,
             target: Focus| {
        let mut children = layout.children();

        let label_layout = children
            .next()
            .expect("Graphics: Layout should have a label layout");
        let bar_layout = children
            .next()
            .expect("Graphics: Layout should have a bar layout");
        let value_layout = children
            .next()
            .expect("Graphics: Layout should have a value layout");

        // Label
        renderer.fill_text(
            Text {
                content: label.to_owned(),
                bounds: Size::new(label_layout.bounds().width, label_layout.bounds().height),
                size: renderer.text_size(),
                font: renderer.font(),
                align_x: text::Alignment::Center,
                align_y: Vertical::Center,
                line_height: text::LineHeight::Relative(1.3),
                shaping: text::Shaping::Basic,
                wrapping: Wrapping::None,
                ellipsis: text::Ellipsis::None,
                hint_factor: renderer.hint_factor(),
            },
            Point::new(
                label_layout.bounds().center_x(),
                label_layout.bounds().center_y(),
            ),
            style.text_color,
            label_layout.bounds(),
        );

        let bar_bounds = bar_layout.bounds();

        let bar_style_state = if cursor.is_over(bar_bounds) {
            Status::Hovered
        } else {
            Status::Active
        };

        // Bar background
        let background_bounds = Rectangle {
            x: bar_bounds.x,
            y: bar_bounds.y,
            width: bar_bounds.width * value,
            height: bar_bounds.height,
        };
        if (background_bounds.width > 0.) && (background_bounds.height > 0.) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: background_bounds,
                    border: Border {
                        radius: style_sheet
                            .get(&bar_style_state)
                            .expect("Style Sheet not found.")
                            .bar_border_radius
                            .into(),
                        width: style_sheet
                            .get(&bar_style_state)
                            .expect("Style Sheet not found.")
                            .bar_border_width,
                        color: Color::TRANSPARENT,
                    },
                    ..renderer::Quad::default()
                },
                color,
            );
        }

        // Bar
        if (bar_bounds.width > 0.) && (bar_bounds.height > 0.) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: bar_bounds,
                    border: Border {
                        radius: style_sheet
                            .get(&bar_style_state)
                            .expect("Style Sheet not found.")
                            .bar_border_radius
                            .into(),
                        width: style_sheet
                            .get(&bar_style_state)
                            .expect("Style Sheet not found.")
                            .bar_border_width,
                        color: style_sheet
                            .get(&bar_style_state)
                            .expect("Style Sheet not found.")
                            .bar_border_color,
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }

        // Value
        renderer.fill_text(
            Text {
                content: format!("{}", (255.0 * value) as u8),
                bounds: Size::new(value_layout.bounds().width, value_layout.bounds().height),
                size: renderer.text_size(),
                font: renderer.font(),
                align_x: text::Alignment::Center,
                align_y: Vertical::Center,
                line_height: iced_widget::text::LineHeight::Relative(1.3),
                shaping: iced_widget::text::Shaping::Basic,
                wrapping: Wrapping::None,
                ellipsis: text::Ellipsis::None,
                hint_factor: renderer.hint_factor(),
            },
            Point::new(
                value_layout.bounds().center_x(),
                value_layout.bounds().center_y(),
            ),
            style.text_color,
            value_layout.bounds(),
        );

        let bounds = layout.bounds();
        if (focus == target) && (bounds.width > 0.) && (bounds.height > 0.) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: style_sheet
                            .get(&Status::Focused)
                            .expect("Style Sheet not found.")
                            .border_radius
                            .into(),
                        width: style_sheet
                            .get(&Status::Focused)
                            .expect("Style Sheet not found.")
                            .border_width,
                        color: style_sheet
                            .get(&Status::Focused)
                            .expect("Style Sheet not found.")
                            .border_color,
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }
    };

    // Red
    let red_row_layout = rgba_color_children
        .next()
        .expect("Graphics: Layout should have a red row layout");

    f(
        renderer,
        red_row_layout,
        "R",
        Color::from_rgb(color.r, 0.0, 0.0),
        color.r,
        cursor,
        Focus::Red,
    );

    // Green
    let green_row_layout = rgba_color_children
        .next()
        .expect("Graphics: Layout should have a green row layout");

    f(
        renderer,
        green_row_layout,
        "G",
        Color::from_rgb(0.0, color.g, 0.0),
        color.g,
        cursor,
        Focus::Green,
    );

    // Blue
    let blue_row_layout = rgba_color_children
        .next()
        .expect("Graphics: Layout should have a blue row layout");

    f(
        renderer,
        blue_row_layout,
        "B",
        Color::from_rgb(0.0, 0.0, color.b),
        color.b,
        cursor,
        Focus::Blue,
    );

    // Alpha
    let alpha_row_layout = rgba_color_children
        .next()
        .expect("Graphics: Layout should have an alpha row layout");

    f(
        renderer,
        alpha_row_layout,
        "A",
        Color::from_rgba(0.0, 0.0, 0.0, color.a),
        color.a,
        cursor,
        Focus::Alpha,
    );
}

/// Draws the hex text representation of the color.
fn hex_text(
    renderer: &mut Renderer,
    layout: NodeLayout<'_>,
    color: &Color,
    cursor: Cursor,
    _style: &renderer::Style,
    style_sheet: &HashMap<Status, Style>,
    _focus: Focus,
) {
    let hsv: Hsv = (*color).into();

    let hex_text_style_state = if cursor.is_over(layout.bounds()) {
        Status::Hovered
    } else {
        Status::Active
    };

    let bounds = layout.bounds();
    if (bounds.width > 0.) && (bounds.height > 0.) {
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    radius: style_sheet[&hex_text_style_state].bar_border_radius.into(),
                    width: style_sheet[&hex_text_style_state].bar_border_width,
                    color: style_sheet[&hex_text_style_state].bar_border_color,
                },
                ..renderer::Quad::default()
            },
            *color,
        );
    }

    renderer.fill_text(
        Text {
            content: color.as_hex_string(),
            bounds: Size::new(bounds.width, bounds.height),
            size: renderer.text_size(),
            font: renderer.font(),
            align_x: text::Alignment::Center,
            align_y: Vertical::Center,
            line_height: text::LineHeight::Relative(1.3),
            shaping: text::Shaping::Basic,
            wrapping: Wrapping::default(),
            ellipsis: text::Ellipsis::None,
            hint_factor: renderer.hint_factor(),
        },
        Point::new(bounds.center_x(), bounds.center_y()),
        Color {
            a: 1.0,
            ..Hsv {
                hue: 0,
                saturation: 0.0,
                value: if hsv.value < 0.5 { 1.0 } else { 0.0 },
            }
            .into()
        },
        bounds,
    );
}

/// The state of the [`ColorPickerOverlay`].
#[derive(Debug)]
pub struct State {
    /// The selected color of the [`ColorPickerOverlay`].
    ///
    /// Set it with [`State::set_color`] or [`State::set_hsv`], which keep it
    /// and [`State::hsv`] in step.
    pub(crate) color: Color,
    /// The selected color in HSV, which the HSV area shows and changes.
    ///
    /// The picker keeps it, rather than computing it from [`State::color`],
    /// because the hue of a gray and the saturation of black are lost in RGB,
    /// and converting back and forth makes the hue drift.
    pub(crate) hsv: Hsv,
    /// The color used to initialize [`ColorPickerOverlay`].
    pub(crate) initial_color: Color,
    /// The cache of the sat/value canvas of the [`ColorPickerOverlay`].
    pub(crate) sat_value_canvas_cache: canvas::Cache,
    /// The cache of the hue canvas of the [`ColorPickerOverlay`].
    pub(crate) hue_canvas_cache: canvas::Cache,
    /// The dragged color bar of the [`ColorPickerOverlay`].
    pub(crate) color_bar_dragged: ColorBarDragged,
    /// the focus of the [`ColorPickerOverlay`].
    pub(crate) focus: Focus,
    /// The previously pressed keyboard modifiers.
    pub(crate) keyboard_modifiers: keyboard::Modifiers,
}

impl State {
    /// Creates a new State with the given color.
    #[must_use]
    pub fn new(color: Color) -> Self {
        Self {
            color,
            hsv: color.into(),
            initial_color: color,
            ..Self::default()
        }
    }

    /// Sets the color, and the HSV color from it when its red, green or blue
    /// changed. The hue of a gray, and the saturation of black, are not in the
    /// color, so they stay as they were.
    pub(crate) fn set_color(&mut self, color: Color) {
        if (color.r, color.g, color.b) != (self.color.r, self.color.g, self.color.b) {
            let mut hsv = Hsv::from(color);

            if hsv.value == 0.0 {
                hsv.saturation = self.hsv.saturation;
            }
            if hsv.value == 0.0 || hsv.saturation == 0.0 {
                hsv.hue = self.hsv.hue;
            }

            self.hsv = hsv;
        }

        self.color = color;
    }

    /// Sets the HSV color, and the color from it, which keeps its alpha.
    pub(crate) fn set_hsv(&mut self, hsv: Hsv) {
        self.hsv = hsv;
        self.color = Color {
            a: self.color.a,
            ..hsv.into()
        };
    }

    /// Sets the dragged area of the picker, whose bounds are given, to where
    /// the cursor is. Past an edge of the area, the cursor counts as on that
    /// edge, so the ends of every range can be reached. Without a cursor
    /// position, nothing changes.
    ///
    /// Returns whether the color changed.
    pub(crate) fn drag(&mut self, cursor: Cursor, bounds: Rectangle) -> bool {
        let Some(position) = cursor.position() else {
            return false;
        };

        let x = ((position.x - bounds.x) / bounds.width).clamp(0.0, 1.0);
        let y = ((position.y - bounds.y) / bounds.height).clamp(0.0, 1.0);
        let (color, hsv) = (self.color, self.hsv);

        match self.color_bar_dragged {
            ColorBarDragged::SatValue => self.set_hsv(Hsv {
                saturation: x,
                value: y,
                ..hsv
            }),
            ColorBarDragged::Hue => self.set_hsv(Hsv {
                hue: (x * 360.0) as u16,
                ..hsv
            }),
            ColorBarDragged::Red => self.set_color(Color { r: x, ..color }),
            ColorBarDragged::Green => self.set_color(Color { g: x, ..color }),
            ColorBarDragged::Blue => self.set_color(Color { b: x, ..color }),
            ColorBarDragged::Alpha => self.set_color(Color { a: x, ..color }),
            ColorBarDragged::None => {}
        }

        self.color != color || self.hsv != hsv
    }

    /// Reset cached canvas when internal state is modified.
    ///
    /// If the color has changed, empty all canvas caches
    /// as they (unfortunately) do not depend on the picker state.
    fn clear_cache(&self) {
        self.sat_value_canvas_cache.clear();
        self.hue_canvas_cache.clear();
    }

    /// Synchronize the color with an externally provided value.
    pub(crate) fn force_synchronize(&mut self, color: Color) {
        self.initial_color = color;
        self.set_color(color);
        self.clear_cache();
    }
}

impl Default for State {
    fn default() -> Self {
        let default_color = Color::from_rgb(0.5, 0.25, 0.25);
        Self {
            color: default_color,
            hsv: default_color.into(),
            initial_color: default_color,
            sat_value_canvas_cache: canvas::Cache::default(),
            hue_canvas_cache: canvas::Cache::default(),
            color_bar_dragged: ColorBarDragged::None,
            focus: Focus::default(),
            keyboard_modifiers: keyboard::Modifiers::default(),
        }
    }
}

/// The cancel and submit buttons of a color picker.
///
/// The picker keeps them, rather than its overlay, so they remember their
/// status between frames.
pub(crate) fn buttons<'a, Message, Theme>(
    on_cancel: Message,
) -> [Button<'a, Message, iced_widget::Text<'a, Theme>, Theme>; 2]
where
    Message: Clone + 'a,
    Theme: iced_widget::button::Catalog + iced_widget::text::Catalog + 'a,
{
    let (cancel_content, cancel_font, _cancel_shaping) = cancel();
    let (submit_content, submit_font, _submit_shaping) = ok();

    let icon = |content, font| {
        iced_widget::Text::new(content)
            .align_x(Horizontal::Center)
            .width(Length::Fill)
            .font(font)
    };

    [
        Button::new(icon(cancel_content, cancel_font))
            .width(Length::Fill)
            .on_press(on_cancel.clone()),
        // The overlay turns the press of this button into the submit message.
        Button::new(icon(submit_content, submit_font))
            .width(Length::Fill)
            .on_press(on_cancel),
    ]
}

/// The state of the currently dragged area.
#[derive(Copy, Clone, Debug, Default)]
pub enum ColorBarDragged {
    /// No area is focussed.
    #[default]
    None,

    /// The saturation/value area is focussed.
    SatValue,

    /// The hue area is focussed.
    Hue,

    /// The red area is focussed.
    Red,

    /// The green area is focussed.
    Green,

    /// The blue area is focussed.
    Blue,

    /// The alpha area is focussed.
    Alpha,
}

/// An enumeration of all focusable element of the [`ColorPickerOverlay`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum Focus {
    /// Nothing is in focus.
    #[default]
    None,

    /// The overlay itself is in focus.
    Overlay,

    /// The saturation and value area is in focus.
    SatValue,

    /// The hue bar is in focus.
    Hue,

    /// The red bar is in focus.
    Red,

    /// The green bar is in focus.
    Green,

    /// The blue bar is in focus.
    Blue,

    /// The alpha bar is in focus.
    Alpha,

    /// The cancel button is in focus.
    Cancel,

    /// The submit button is in focus.
    Submit,
}

impl Focus {
    /// Gets the next focusable element.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Overlay => Self::SatValue,
            Self::SatValue => Self::Hue,
            Self::Hue => Self::Red,
            Self::Red => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Alpha,
            Self::Alpha => Self::Cancel,
            Self::Cancel => Self::Submit,
            Self::Submit | Self::None => Self::Overlay,
        }
    }

    /// Gets the previous focusable element.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Overlay => Self::Submit,
            Self::SatValue => Self::Overlay,
            Self::Hue => Self::SatValue,
            Self::Red => Self::Hue,
            Self::Green => Self::Red,
            Self::Blue => Self::Green,
            Self::Alpha => Self::Blue,
            Self::Cancel => Self::Alpha,
            Self::Submit => Self::Cancel,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bounds of the dragged area in these tests.
    const BOUNDS: Rectangle = Rectangle {
        x: 10.0,
        y: 10.0,
        width: 100.0,
        height: 50.0,
    };

    /// A state dragging the given area, with the given HSV color.
    fn dragging(area: ColorBarDragged, hsv: Hsv) -> State {
        let mut state = State::default();
        state.set_hsv(hsv);
        state.color_bar_dragged = area;
        state
    }

    /// The cursor at the given position.
    fn at(x: f32, y: f32) -> Cursor {
        Cursor::Available(Point::new(x, y))
    }

    #[test]
    fn dragging_past_the_right_edge_selects_the_maximum() {
        let mut state = dragging(ColorBarDragged::Red, Hsv::from_hsv(0, 0.0, 0.0));

        assert!(state.drag(at(500.0, 20.0), BOUNDS));

        assert_eq!(state.color, Color::from_rgb(1.0, 0.0, 0.0), "#FF0000");
    }

    #[test]
    fn dragging_past_the_left_edge_selects_the_minimum() {
        let mut state = dragging(ColorBarDragged::Green, Hsv::from_hsv(120, 1.0, 1.0));

        assert!(state.drag(at(-500.0, 20.0), BOUNDS));

        assert_eq!(state.color.g, 0.0);
    }

    #[test]
    fn dragging_onto_the_right_edge_selects_the_maximum() {
        let mut state = dragging(ColorBarDragged::Blue, Hsv::from_hsv(0, 0.0, 0.0));

        let _ = state.drag(at(BOUNDS.x + BOUNDS.width, 20.0), BOUNDS);

        assert_eq!(state.color.b, 1.0, "the right edge itself is the maximum");
    }

    #[test]
    fn dragging_without_a_cursor_position_changes_nothing() {
        let mut state = dragging(ColorBarDragged::Alpha, Hsv::from_hsv(0, 1.0, 1.0));
        let color = state.color;

        assert!(!state.drag(Cursor::Unavailable, BOUNDS));

        assert_eq!(state.color, color);
    }

    #[test]
    fn dragging_the_hue_past_the_right_edge_stays_at_the_edge() {
        let mut state = dragging(ColorBarDragged::Hue, Hsv::from_hsv(180, 1.0, 1.0));

        let _ = state.drag(at(500.0, 20.0), BOUNDS);

        assert_eq!(state.hsv.hue, 360, "not back at the left edge");
        assert_eq!(state.color, Color::from_rgb(1.0, 0.0, 0.0));
    }

    #[test]
    fn dragging_the_saturation_and_value_past_the_corner_selects_both_maximums() {
        let mut state = dragging(ColorBarDragged::SatValue, Hsv::from_hsv(120, 0.5, 0.5));

        let _ = state.drag(at(500.0, 500.0), BOUNDS);

        assert_eq!(state.hsv, Hsv::from_hsv(120, 1.0, 1.0));
        assert_eq!(state.color, Color::from_rgb(0.0, 1.0, 0.0));
    }

    #[test]
    fn a_gray_keeps_its_hue() {
        let mut state = dragging(ColorBarDragged::SatValue, Hsv::from_hsv(200, 1.0, 1.0));

        // All the way to the left: no saturation, so a gray.
        let _ = state.drag(at(0.0, 500.0), BOUNDS);
        assert_eq!(state.hsv.saturation, 0.0);

        // And back: the hue is still there.
        let _ = state.drag(at(500.0, 500.0), BOUNDS);
        assert_eq!(state.hsv, Hsv::from_hsv(200, 1.0, 1.0));
    }

    #[test]
    fn black_keeps_its_hue_and_saturation() {
        let mut state = State::default();
        state.set_hsv(Hsv::from_hsv(200, 0.8, 0.5));

        state.set_color(Color::BLACK);

        assert_eq!(state.hsv, Hsv::from_hsv(200, 0.8, 0.0));
    }

    #[test]
    fn the_hue_does_not_drift_while_dragging_the_saturation() {
        let mut state = dragging(ColorBarDragged::SatValue, Hsv::from_hsv(200, 0.5, 0.5));

        for step in 0..100 {
            let _ = state.drag(at(10.0 + step as f32, 10.0 + (step % 50) as f32), BOUNDS);
        }

        assert_eq!(state.hsv.hue, 200);
    }

    #[test]
    fn changing_only_the_alpha_keeps_the_hsv_color() {
        let mut state = State::default();
        let hsv = Hsv::from_hsv(123, 0.4, 0.6);
        state.set_hsv(hsv);

        state.set_color(Color {
            a: 0.5,
            ..state.color
        });

        assert_eq!(state.hsv, hsv);
        assert_eq!(state.color.a, 0.5);
    }

    #[test]
    fn changing_the_red_updates_the_hsv_color() {
        let mut state = State::default();
        state.set_hsv(Hsv::from_hsv(0, 0.0, 0.0));

        state.set_color(Color::from_rgb(1.0, 0.0, 0.0));

        assert_eq!(state.hsv, Hsv::from_hsv(0, 1.0, 1.0));
    }
}
