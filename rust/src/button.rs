use macroquad::prelude::*;

use crate::view::{draw_frame, View};

/// A clickable image made of two sprites side by side: normal, then under the mouse.
pub struct Button {
    x: f32,
    y: f32,
    /// Clickable part, relative to the corner of the image.
    hit: Rect,
    hover_first: bool,
}

impl Button {
    /// Large button with a word on it.
    pub const fn wide(x: f32, y: f32) -> Self {
        Self { x, y, hit: Rect::new(29.0, 23.0, 120.0, 40.0), hover_first: false }
    }

    /// Small button with a symbol on it.
    pub const fn small(x: f32, y: f32) -> Self {
        Self { x, y, hit: Rect::new(15.0, 15.0, 30.0, 30.0), hover_first: false }
    }

    /// For images whose two sprites are swapped.
    pub const fn hover_first(self) -> Self {
        Self { hover_first: true, ..self }
    }

    pub fn is_hovered(&self, view: &View) -> bool {
        self.hit.offset(vec2(self.x, self.y)).contains(view.mouse())
    }

    /// Draws the button and tells whether it was clicked during this frame.
    pub fn show(&self, view: &View, image: &Texture2D) -> bool {
        let hovered = self.is_hovered(view);
        let sprite = usize::from(hovered != self.hover_first);
        let area = Rect::new(self.x, self.y, image.width() / 2.0, image.height());
        draw_frame(image, sprite, 2, area);
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }
}
