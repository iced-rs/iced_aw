#![cfg(feature = "custom_layout")]

//! Integration tests for the CustomLayout widget
//!
//! These tests verify the CustomLayout widget's behavior and functionality
//! by actually exercising the widget through the iced test framework.

#[macro_use]
mod common;

use iced::Widget as _;

use iced::{Length, Point, Size};
use iced_aw::widget::CustomLayout;
use iced_core::Widget as _;
use iced_core::layout::Limits;
use iced_widget::text::Text;

// Message type for the tests (unused but required by iced)
#[derive(Clone, Debug)]
enum Message {}

// Generate test helpers for this Message type
test_helpers!(Message);

#[test]
fn custom_layout_with_fixed_size_renders() {
    run_test(|| {
        let elements = vec![Text::new("Test").boxed()];
        CustomLayout::new(elements, |_, _, _, _| Size::new(200.0, 100.0)).boxed()
    })
}

#[test]
fn custom_layout_with_single_child_renders() {
    run_test(|| {
        let elements = vec![Text::new("Child").boxed()];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = Point::new(10.0, 20.0) - Point::ORIGIN;
            }
            Size::new(200.0, 100.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_horizontal_layout_renders() {
    run_test(|| {
        let elements = vec![
            Text::new("A").boxed(),
            Text::new("B").boxed(),
            Text::new("C").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            let mut x_offset = 0.0;
            let spacing = 10.0;

            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = Point::new(x_offset, 0.0) - Point::ORIGIN;
                x_offset += tree.size.width + spacing;
            }
            Size::new(x_offset, 50.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_vertical_layout_renders() {
    run_test(|| {
        let elements = vec![
            Text::new("Line 1").boxed(),
            Text::new("Line 2").boxed(),
            Text::new("Line 3").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            let mut y_offset = 0.0;
            let spacing = 5.0;

            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = Point::new(0.0, y_offset) - Point::ORIGIN;
                y_offset += tree.size.height + spacing;
            }
            Size::new(200.0, y_offset)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_grid_layout_renders() {
    run_test(|| {
        let elements = vec![
            Text::new("1").boxed(),
            Text::new("2").boxed(),
            Text::new("3").boxed(),
            Text::new("4").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            let cols = 2;
            let cell_width = 100.0;
            let cell_height = 50.0;

            for (i, (element, tree)) in elements.iter_mut().zip(trees.iter_mut()).enumerate() {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);

                let col = i % cols;
                let row = i / cols;
                let x = col as f32 * cell_width;
                let y = row as f32 * cell_height;

                tree.translation = Point::new(x, y) - Point::ORIGIN;
            }
            Size::new(200.0, 100.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_centered_element_renders() {
    run_test(|| {
        let elements = vec![Text::new("Centered").boxed()];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            if let (Some(element), Some(tree)) = (elements.first_mut(), trees.first_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);

                let container_size = Size::new(200.0, 100.0);
                let child_size = tree.size;
                let x = (container_size.width - child_size.width) / 2.0;
                let y = (container_size.height - child_size.height) / 2.0;

                tree.translation = Point::new(x, y) - Point::ORIGIN;
                container_size
            } else {
                Size::new(200.0, 100.0)
            }
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_empty_elements_renders() {
    run_test(|| {
        let elements = vec![];
        CustomLayout::new(elements, |_, _, _, _| Size::new(100.0, 50.0)).boxed()
    })
}

#[test]
fn custom_layout_with_constrained_children_renders() {
    run_test(|| {
        let elements = vec![
            Text::new("Constrained 1").boxed(),
            Text::new("Constrained 2").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, _limits| {
            let max_child_width = 100.0;
            let max_child_height = 50.0;

            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits =
                    Limits::new(Size::ZERO, Size::new(max_child_width, max_child_height));
                element.layout(tree, renderer, &child_limits);
            }
            Size::new(200.0, 100.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_width_setting_renders() {
    run_test(|| {
        let elements = vec![Text::new("Test").boxed()];
        CustomLayout::new(elements, |_, _, _, _| Size::new(100.0, 50.0))
            .width(Length::Fixed(300.0))
            .boxed()
    })
}

#[test]
fn custom_layout_with_height_setting_renders() {
    run_test(|| {
        let elements = vec![Text::new("Test").boxed()];
        CustomLayout::new(elements, |_, _, _, _| Size::new(100.0, 50.0))
            .height(Length::Fixed(200.0))
            .boxed()
    })
}

#[test]
fn custom_layout_with_overlapping_elements_renders() {
    run_test(|| {
        let elements = vec![
            Text::new("Background").boxed(),
            Text::new("Foreground").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = Point::new(50.0, 50.0) - Point::ORIGIN;
            }
            Size::new(200.0, 200.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_responsive_behavior_renders() {
    run_test(|| {
        let elements = vec![Text::new("Item 1").boxed(), Text::new("Item 2").boxed()];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            let available_width = limits.max.width;
            let spacing = if available_width > 400.0 { 20.0 } else { 10.0 };

            let mut x_offset = 0.0;
            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = Point::new(x_offset, 0.0) - Point::ORIGIN;
                x_offset += tree.size.width + spacing;
            }
            Size::new(x_offset, 50.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_zero_size_renders() {
    run_test(|| {
        let elements = vec![Text::new("Zero").boxed()];
        CustomLayout::new(elements, |_, _, _, _| Size::new(0.0, 0.0)).boxed()
    })
}

#[test]
fn custom_layout_with_absolute_positioning_renders() {
    run_test(|| {
        let elements = vec![
            Text::new("Top-left").boxed(),
            Text::new("Bottom-right").boxed(),
            Text::new("Center").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            let positions = [
                Point::new(0.0, 0.0),
                Point::new(150.0, 150.0),
                Point::new(100.0, 100.0),
            ];

            for ((element, tree), position) in elements
                .iter_mut()
                .zip(trees.iter_mut())
                .zip(positions.iter())
            {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = *position - Point::ORIGIN;
            }
            Size::new(200.0, 200.0)
        })
        .boxed()
    })
}

#[test]
fn custom_layout_with_different_widget_types_renders() {
    use iced_widget::Button;

    run_test(|| {
        let elements = vec![
            Text::new("Text element").boxed(),
            Button::new(Text::new("Button")).boxed(),
            Text::new("Another text").boxed(),
        ];
        CustomLayout::new(elements, |elements, trees, renderer, limits| {
            let mut y_offset = 0.0;

            for (element, tree) in elements.iter_mut().zip(trees.iter_mut()) {
                let child_limits = Limits::new(Size::ZERO, limits.max);
                element.layout(tree, renderer, &child_limits);
                tree.translation = Point::new(0.0, y_offset) - Point::ORIGIN;
                y_offset += tree.size.height + 10.0;
            }
            Size::new(300.0, y_offset)
        })
        .boxed()
    })
}
