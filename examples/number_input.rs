// This example demonstrates how to use the number input widget
//
// It was written by leang27 <52003343+leang27@users.noreply.github.com>

#[path = "shared/screenshot.rs"]
mod screenshot;
use iced::Widget as _;
use iced::{
    Alignment, Element, Length,
    widget::{Container, Row, Text},
};
use iced_aw::ICED_AW_FONT_BYTES;
use iced_aw::number_input;

#[derive(Default, Debug)]
pub struct NumberInputDemo {
    value: i8,
}

#[derive(Debug, Clone)]
pub enum Message {
    NumInpChanged(i8),
    NumInpSubmitted,
}

fn main() -> iced::Result {
    let application = iced::application(
        NumberInputDemo::default,
        NumberInputDemo::update,
        NumberInputDemo::view,
    )
    .window_size(iced::Size {
        width: 250.0,
        height: 200.0,
    })
    .fonts([ICED_AW_FONT_BYTES]);

    screenshot::run(application, &[])
}

impl NumberInputDemo {
    fn update(&mut self, message: self::Message) {
        match message {
            Message::NumInpChanged(val) => {
                println!("Value changed to {val:?}");
                self.value = val;
            }
            Message::NumInpSubmitted => {
                println!("Value submitted");
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let lb_minute = Text::new("Number Input:");
        let txt_minute = number_input(&self.value, -100..=100, Message::NumInpChanged)
            .style(number_input::number_input::primary)
            .on_submit(Message::NumInpSubmitted)
            .step(1);

        Container::new(
            Row::new()
                .spacing(10)
                .align_y(Alignment::Center)
                .push(lb_minute.boxed())
                .push(txt_minute.boxed()),
        )
        .padding(10)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .boxed()
    }
}
