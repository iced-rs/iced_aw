//! A dummy widget that draws a quad
//!
//! *This API requires the following crate features to be activated: `quad`*

use crate::widget::InnerBounds;
use iced_core::{
    Background, Border, Color, Layout, Length, Rectangle, Shadow, Size, Widget, layout, mouse,
    renderer, widget::Tree,
};

/// A dummy widget that draws a quad
#[allow(missing_debug_implementations)]
pub struct Quad {
    /// Width of the quad
    pub width: Length,
    /// Height of the quad
    pub height: Length,

    /// Methods for creating inner bounds
    pub inner_bounds: InnerBounds,

    /// Color of the quad
    pub quad_color: Background,
    /// Border of the quad
    pub quad_border: Border,
    /// Shadow of the quad
    pub quad_shadow: Shadow,

    /// Background color of the quad
    pub bg_color: Option<Background>,
    /// Border of the background
    pub bg_border: Border,
    /// Shadow of the background
    pub bg_shadow: Shadow,
}
impl Default for Quad {
    fn default() -> Self {
        Self {
            width: Length::Fill,
            height: Length::Fill,
            inner_bounds: InnerBounds::Ratio(0.5, 0.5),

            quad_color: Color::from([0.5; 3]).into(),
            quad_border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            quad_shadow: Shadow::default(),

            bg_color: None,
            bg_border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            bg_shadow: Shadow::default(),
        }
    }
}

impl iced_core::widget::Meta for Quad {}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Quad
where
    Renderer: renderer::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(&mut self, tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) {
        tree.size = layout::atomic(limits, self.width, self.height);
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        if let Some(background) = self.bg_color {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: self.bg_border,
                    shadow: self.bg_shadow,
                    ..renderer::Quad::default()
                },
                background,
            );
        }

        renderer.fill_quad(
            renderer::Quad {
                bounds: self.inner_bounds.get_bounds(bounds),
                border: self.quad_border,
                shadow: self.quad_shadow,
                ..renderer::Quad::default()
            },
            self.quad_color,
        );
    }
}
