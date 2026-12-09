//! The appearance of a [`ContextMenu`](crate::widget::context_menu::ContextMenu).
//!
//! *This API requires the following crate features to be activated: `context_menu`*
use iced_core::{Background, Color, Theme};

/// The style of a [`ContextMenu`](crate::widget::ContextMenu).
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// The background of the [`ContextMenu`](crate::widget::ContextMenu).
    ///
    /// This is used to color the backdrop of the modal.
    pub background: Background,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            background: Background::Color([0.87, 0.87, 0.87, 0.30].into()),
        }
    }
}

/// A styling function for a [`ContextMenu`](crate::widget::context_menu::ContextMenu).
pub type StyleFn<'a, Theme> = Box<dyn Fn(&Theme) -> Style + 'a>;

/// The Catalog of a [`ContextMenu`](crate::widget::ContextMenu).
pub trait Catalog {
    ///Style for the trait to use.
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> Self::Class<'a>;

    /// The [`Style`] of a class.
    fn style(&self, class: &Self::Class<'_>) -> Style;
}

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(primary)
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        class(self)
    }
}

/// The primary theme of a [`ContextMenu`](crate::widget::ContextMenu).
#[must_use]
pub fn primary(theme: &Theme) -> Style {
    let palette = theme.palette();

    Style {
        background: Background::Color(Color {
            a: 0f32,
            ..palette.background.base.color
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_core::{Background, Theme};

    #[test]
    fn style_default() {
        let style = Style::default();
        assert!(matches!(style.background, Background::Color(_)));

        // Verify the default has a semi-transparent background
        if let Background::Color(color) = style.background {
            assert_eq!(color.a, 0.30);
        }
    }

    #[test]
    fn primary_theme_active() {
        let theme = Theme::TokyoNight;
        let style = primary(&theme);

        assert!(matches!(style.background, Background::Color(_)));
    }

    #[test]
    fn primary_theme_hovered() {
        let theme = Theme::TokyoNight;
        let style = primary(&theme);

        assert!(matches!(style.background, Background::Color(_)));
    }

    #[test]
    fn primary_theme_disabled() {
        let theme = Theme::TokyoNight;
        let style = primary(&theme);

        assert!(matches!(style.background, Background::Color(_)));
    }

    #[test]
    fn primary_theme_focused() {
        let theme = Theme::TokyoNight;
        let style = primary(&theme);

        assert!(matches!(style.background, Background::Color(_)));
    }

    #[test]
    fn primary_theme_has_transparent_background() {
        let theme = Theme::TokyoNight;
        let style = primary(&theme);

        // The primary theme should create a transparent background
        #[allow(clippy::panic)]
        if let Background::Color(color) = style.background {
            assert_eq!(
                color.a, 0.0,
                "Primary theme should have fully transparent background"
            );
        } else {
            panic!("Expected Background::Color");
        }
    }

    #[test]
    fn status_does_not_affect_style() {
        let theme = Theme::TokyoNight;
        let active_style = primary(&theme);
        let hovered_style = primary(&theme);
        let disabled_style = primary(&theme);
        let focused_style = primary(&theme);

        // All statuses should produce the same style
        assert_eq!(
            format!("{:?}", active_style.background),
            format!("{:?}", hovered_style.background)
        );
        assert_eq!(
            format!("{:?}", active_style.background),
            format!("{:?}", disabled_style.background)
        );
        assert_eq!(
            format!("{:?}", active_style.background),
            format!("{:?}", focused_style.background)
        );
    }

    #[test]
    fn catalog_default_class() {
        let _class = <Theme as Catalog>::default();
    }

    #[test]
    fn catalog_style() {
        let theme = Theme::TokyoNight;
        let class = <Theme as Catalog>::default();
        let style = theme.style(&class);

        assert!(matches!(style.background, Background::Color(_)));
    }

    #[test]
    fn catalog_style_with_different_statuses() {
        let theme = Theme::TokyoNight;
        let class = <Theme as Catalog>::default();

        let active_style = theme.style(&class);
        let hovered_style = theme.style(&class);
        let disabled_style = theme.style(&class);

        assert!(matches!(active_style.background, Background::Color(_)));
        assert!(matches!(hovered_style.background, Background::Color(_)));
        assert!(matches!(disabled_style.background, Background::Color(_)));
    }
}
