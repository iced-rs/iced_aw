// This example demonstrates how to use the `ContextMenu` widget
//
// It was written by wiiznokes <wiiznokes2@gmail.com>

#[path = "shared/screenshot.rs"]
mod screenshot;
use iced::Widget;
use iced::{
    Alignment, Element, Theme,
    widget::{Button, Container, Row, Text, column},
};

use iced_aw::ContextMenu;

fn main() -> iced::Result {
    let application = iced::application(
        ContextMenuExample::default,
        ContextMenuExample::update,
        ContextMenuExample::view,
    );

    screenshot::run(
        application,
        &[screenshot::Step::RightClick("right click me!")],
    )
}

#[derive(Clone, Debug)]
pub enum Message {
    ButtonClicked,
    Choice1,
    Choice2,
    Choice3,
    Choice4,
}

#[derive(Default)]
struct ContextMenuExample {
    last_message: Option<Message>,
}

impl ContextMenuExample {
    fn update(&mut self, message: Message) {
        self.last_message = Some(message);
    }

    fn view(&self) -> Element<'_, Message> {
        let underlay = Container::new(
            Row::new()
                .spacing(10)
                .align_y(Alignment::Center)
                .push(
                    Button::new(Text::new("right click me!"))
                        .on_press(Message::ButtonClicked)
                        .boxed(),
                )
                .push(
                    Text::new(format!(
                        "Last message: {}",
                        match self.last_message.as_ref() {
                            Some(message) => match message {
                                Message::ButtonClicked => "button clicked",
                                Message::Choice1 => "choice 1",
                                Message::Choice2 => "choice 2",
                                Message::Choice3 => "choice 3",
                                Message::Choice4 => "choice 4",
                            },
                            None => "None",
                        }
                    ))
                    .boxed(),
                ),
        );

        ContextMenu::new(underlay, || {
            column(vec![
                iced::widget::button("Choice 1")
                    .on_press(Message::Choice1)
                    .boxed(),
                iced::widget::button("Choice 2")
                    .on_press(Message::Choice2)
                    .boxed(),
                iced::widget::button("Choice 3")
                    .on_press(Message::Choice3)
                    .boxed(),
                iced::widget::button("Choice 4")
                    .on_press(Message::Choice4)
                    .boxed(),
            ])
            .boxed()
        })
        .style(|t: &Theme| iced_aw::context_menu::Style {
            background: iced::Background::Color(t.seed().primary),
        })
        .boxed()
    }
}
