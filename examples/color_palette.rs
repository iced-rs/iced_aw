// This example shows the predefined color palette in `iced_aw::style::colors`.

#[path = "shared/screenshot.rs"]
mod screenshot;
use iced::widget::{column, container, grid, scrollable, text};
use iced::{Border, Color, Element, Length, Theme, Widget as _};
use iced_aw::style::colors;

/// Pairs each named color with its name.
macro_rules! named {
    ($($name:ident),* $(,)?) => {
        &[$((stringify!($name), colors::$name)),*]
    };
}

/// The colors named after what they are for.
const THEME_COLORS: &[(&str, Color)] = named!(
    PRIMARY, SECONDARY, SUCCESS, DANGER, WARNING, INFO, LIGHT, DARK,
);

/// The CSS colors. The `GREY` spellings of the grays are left out.
#[rustfmt::skip]
const CSS_COLORS: &[(&str, Color)] = named!(
    ALICE_BLUE, ANTIQUE_WHITE, AQUA, AQUAMARINE, AZURE, BEIGE, BISQUE, BLACK, BLANCHED_ALMOND,
    BLUE, BLUE_VIOLET, BROWN, BURLY_WOOD, CADET_BLUE, CHARTREUSE, CHOCOLATE, CORAL,
    CORNFLOWER_BLUE, CORNSILK, CRIMSON, CYAN, DARK_BLUE, DARK_CYAN, DARK_GOLDEN_ROD, DARK_GRAY,
    DARK_GREEN, DARK_KHAKI, DARK_MAGENTA, DARK_OLIVE_GREEN, DARK_ORANGE, DARK_ORCHID, DARK_RED,
    DARK_SALMON, DARK_SEA_GREEN, DARK_SLATE_BLUE, DARK_SLATE_GRAY, DARK_TURQUOISE, DARK_VIOLET,
    DEEP_PINK, DEEP_SKY_BLUE, DIM_GRAY, DODGER_BLUE, FIRE_BRICK, FLORAL_WHITE, FOREST_GREEN,
    FUCHSIA, GAINSBORO, GHOST_WHITE, GOLD, GOLDEN_ROD, GRAY, GREEN, GREEN_YELLOW, HONEY_DEW,
    HOT_PINK, INDIAN_RED, INDIGO, IVORY, KHAKI, LAVENDER, LAVENDER_BLUSH, LAWN_GREEN,
    LEMON_CHIFFON, LIGHT_BLUE, LIGHT_CORAL, LIGHT_CYAN, LIGHT_GOLDEN_ROD_YELLOW, LIGHT_GRAY,
    LIGHT_GREEN, LIGHT_PINK, LIGHT_SALMON, LIGHT_SEA_GREEN, LIGHT_SKY_BLUE, LIGHT_SLATE_GRAY,
    LIGHT_STEEL_BLUE, LIGHT_YELLOW, LIME, LIME_GREEN, LINEN, MAGENTA, MAROON,
    MEDIUM_AQUA_MARINE, MEDIUM_BLUE, MEDIUM_ORCHID, MEDIUM_PURPLE, MEDIUM_SEA_GREEN,
    MEDIUM_SLATE_BLUE, MEDIUM_SPRING_GREEN, MEDIUM_TURQUOISE, MEDIUM_VIOLET_RED, MIDNIGHT_BLUE,
    MINT_CREAM, MISTY_ROSE, MOCCASIN, NAVAJO_WHITE, NAVY, OLD_LACE, OLIVE, OLIVE_DRAB, ORANGE,
    ORANGE_RED, ORCHID, PALE_GOLDEN_ROD, PALE_GREEN, PALE_TURQUOISE, PALE_VIOLET_RED,
    PAPAYA_WHIP, PEACH_PUFF, PERU, PINK, PLUM, POWDER_BLUE, PURPLE, REBECCA_PURPLE, RED,
    ROSY_BROWN, ROYAL_BLUE, SADDLE_BROWN, SALMON, SANDY_BROWN, SEA_GREEN, SEA_SHELL, SIENNA,
    SILVER, SKY_BLUE, SLATE_BLUE, SLATE_GRAY, SNOW, SPRING_GREEN, STEEL_BLUE, TAN, TEAL,
    THISTLE, TOMATO, TURQUOISE, VIOLET, WHEAT, WHITE, WHITE_SMOKE, YELLOW, YELLOW_GREEN,
);

fn main() -> iced::Result {
    let application = iced::application(|| (), |_: &mut (), _: ()| {}, view)
        .title(|_: &()| String::from("Color palette"))
        .theme(|_: &()| Theme::Light)
        .window_size((1440.0, 920.0));

    screenshot::run(application, &[])
}

fn view(_: &()) -> Element<'_, ()> {
    let content = column![
        text("Theme colors").size(20),
        swatches(THEME_COLORS),
        text("CSS colors").size(20),
        swatches(CSS_COLORS),
    ]
    .spacing(10)
    .padding(10);

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .boxed()
}

/// A grid of the given colors.
fn swatches(colors: &'static [(&'static str, Color)]) -> Element<'static, ()> {
    grid(colors.iter().map(|&(name, color)| swatch(name, color)))
        .columns(8)
        .spacing(4)
        .height(grid::Sizing::AspectRatio(4.5))
        .boxed()
}

/// A box filled with the color, with its name on it.
fn swatch(name: &'static str, color: Color) -> Element<'static, ()> {
    // Dark text on light colors, and light text on dark ones.
    let luminance = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
    let text_color = if luminance > 0.5 {
        Color::BLACK
    } else {
        Color::WHITE
    };

    container(text(name).size(12).color(text_color))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_y(Length::Fill)
        .padding([0, 8])
        .style(move |_: &Theme| container::Style {
            background: Some(color.into()),
            border: Border {
                color: Color::from_rgb(0.8, 0.8, 0.8),
                width: 1.0,
                radius: 4.0.into(),
            },
            ..container::Style::default()
        })
        .boxed()
}
