// This example demonstrates how to use the spinner widget
//
// This was written by Iohann Rabeson <irabeson42@gmail.com>

#[path = "shared/screenshot.rs"]
mod screenshot;
use iced::Widget as _;
use iced::widget::PickList;
use iced::{
    Element, Length, Theme,
    widget::{column, container},
};
use iced_aw::ICED_AW_FONT_BYTES;
use iced_aw::Spinner;

struct SpinnerExample {
    theme: Theme,
}

impl Default for SpinnerExample {
    fn default() -> Self {
        Self {
            theme: Theme::Light,
        }
    }
}

#[derive(Clone, Debug)]
enum Message {
    ThemeChanged(Theme),
}

impl SpinnerExample {
    fn update(&mut self, message: Message) {
        match message {
            Message::ThemeChanged(theme) => {
                self.theme = theme;
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        column![
            container(Spinner::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
            PickList::new(Some(&self.theme), Theme::ALL, Theme::to_string)
                .on_select(Message::ThemeChanged),
        ]
        .boxed()
    }

    fn theme(&self) -> Theme {
        self.theme.clone()
    }
}

fn main() -> iced::Result {
    let application = iced::application(
        SpinnerExample::default,
        SpinnerExample::update,
        SpinnerExample::view,
    )
    .fonts([ICED_AW_FONT_BYTES])
    .theme(SpinnerExample::theme);

    screenshot::run(application, &[])
}
