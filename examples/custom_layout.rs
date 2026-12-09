#[path = "shared/screenshot.rs"]
mod screenshot;
use iced::Widget;
use iced::advanced::Widget as _;

/// Takes three child elements and places them in a row. The elements are placed left center right.
/// The widget in the middle is placed in the center of the whole row rather than in the middle between the other two widgets.
/// This means that the middle element is placed in the absolute center, not depending on the size of the other widgets.
pub fn three_split_row<'a, Message: 'a>(
    left: impl Widget<Message> + 'a,
    middle: impl Widget<Message> + 'a,
    right: impl Widget<Message> + 'a,
    alignment: iced::alignment::Vertical,
) -> iced::Element<'a, Message> {
    iced_aw::widget::CustomLayout::new(
        vec![left.boxed(), middle.boxed(), right.boxed()],
        move |elements, trees, renderer, limits| {
            elements[1].layout(&mut trees[1], renderer, limits);
            let middle = trees[1].size;

            let side_limits = iced::advanced::layout::Limits::new(
                (limits.min - middle) * 0.5,
                (limits.max - middle) * 0.5,
            );
            elements[0].layout(&mut trees[0], renderer, &side_limits);
            elements[2].layout(&mut trees[2], renderer, &side_limits);
            let (left, right) = (trees[0].size, trees[2].size);

            let height = middle.height.max(left.height).max(right.height);

            trees[0].translation =
                iced::Vector::new(0.0, align_position(height, left.height, alignment));
            trees[1].translation = iced::Vector::new(
                align_position(limits.max.width, middle.width, iced::Alignment::Center),
                align_position(height, middle.height, alignment),
            );
            trees[2].translation = iced::Vector::new(
                align_position(limits.max.width, right.width, iced::Alignment::End),
                align_position(height, right.height, alignment),
            );

            iced::Size::new(limits.max.width, height)
        },
    )
    .width(iced::Fill)
    .boxed()
}

fn align_position(limit: f32, size: f32, alignment: impl Into<iced::Alignment>) -> f32 {
    match alignment.into() {
        iced::Alignment::Start => 0.0,
        iced::Alignment::Center => (limit - size) / 2.0,
        iced::Alignment::End => limit - size,
    }
}

fn view(_: &u8) -> iced::Element<'_, ()> {
    three_split_row(
        iced::widget::button("back").on_press(()),
        iced::widget::text("center text"),
        iced::widget::button("next with some larger button").on_press(()),
        iced::alignment::Vertical::Center,
    )
}

fn main() {
    let application = iced::application(|| 0, |_: &mut u8, _: ()| {}, view)
        .title(|_: &u8| String::from("custom_layout example"))
        .theme(|_: &u8| iced::Theme::Light);

    screenshot::run(application, &[]).unwrap()
}
