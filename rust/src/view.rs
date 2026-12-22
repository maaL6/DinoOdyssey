//! A fixed 800x500 drawing area, scaled and centred in a window of any size.

use macroquad::prelude::*;

pub const WIDTH: f32 = 800.0;
pub const HEIGHT: f32 = 500.0;

pub const FONT_SIZE: f32 = 28.0;
pub const SMALL_FONT_SIZE: f32 = 20.0;

pub struct View {
    scale: f32,
    left: f32,
    top: f32,
}

impl View {
    /// Starts a frame: everything drawn until `end` uses the 800x500 coordinates.
    pub fn begin(font: &Font) -> Self {
        let (window_width, window_height) = (screen_width(), screen_height());
        let scale = (window_width / WIDTH).min(window_height / HEIGHT);
        clear_background(BLACK);
        let view = Self {
            scale,
            left: (window_width - WIDTH * scale) / 2.0,
            top: (window_height - HEIGHT * scale) / 2.0,
        };
        view.prepare_letters(font);
        view.look_at(Vec2::ZERO);
        view
    }

    /// Moves the picture by a few pixels, and enlarges it just enough to hide its borders.
    pub fn look_at(&self, offset: Vec2) {
        let enlarged = self.scale * (1.0 + 2.0 * offset.abs().max_element() / HEIGHT);
        set_camera(&Camera2D {
            target: vec2(WIDTH / 2.0, HEIGHT / 2.0) + offset,
            zoom: vec2(2.0 * enlarged / screen_width(), 2.0 * enlarged / screen_height()),
            ..Default::default()
        });
    }

    /// New letters can replace the texture holding all of them, which makes the text already
    /// drawn in the same frame vanish. So they are all prepared before drawing anything.
    fn prepare_letters(&self, font: &Font) {
        for size in [FONT_SIZE, SMALL_FONT_SIZE] {
            let (font_size, _) = self.font_size(size);
            for letter in ' '..='~' {
                font.populate_font_cache(&[letter], font_size);
            }
        }
    }

    /// Hides what was drawn outside the 800x500 area.
    pub fn end(self) {
        set_default_camera();
        let (window_width, window_height) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, self.left, window_height, BLACK);
        draw_rectangle(window_width - self.left, 0.0, self.left, window_height, BLACK);
        draw_rectangle(0.0, 0.0, window_width, self.top, BLACK);
        draw_rectangle(0.0, window_height - self.top, window_width, self.top, BLACK);
    }

    pub fn mouse(&self) -> Vec2 {
        self.window_to_view(mouse_position().into())
    }

    /// Converts a position in the window to the 800x500 coordinates.
    pub fn window_to_view(&self, position: Vec2) -> Vec2 {
        (position - vec2(self.left, self.top)) / self.scale
    }

    /// Draws text whose top left corner is at (x, y).
    pub fn text(&self, text: &str, x: f32, y: f32, font: &Font, size: f32, color: Color) {
        let (font_size, font_scale) = self.font_size(size);
        let params = TextParams { font: Some(font), font_size, font_scale, color, ..Default::default() };
        draw_text_ex(text, x, y + size, params);
    }

    pub fn text_centered(&self, text: &str, y: f32, font: &Font, size: f32, color: Color) {
        let x = (WIDTH - self.text_width(text, font, size)) / 2.0;
        self.text(text, x, y, font, size, color);
    }

    pub fn text_width(&self, text: &str, font: &Font, size: f32) -> f32 {
        let (font_size, font_scale) = self.font_size(size);
        measure_text(text, Some(font), font_size, font_scale).width
    }

    /// Letters are prepared at least as large as they appear in the window, to stay sharp when
    /// it is enlarged. Going by half steps keeps few sizes in memory while it is being resized.
    fn font_size(&self, size: f32) -> (u16, f32) {
        let enlarged = (self.scale * screen_dpi_scale() * 2.0).ceil().max(1.0) / 2.0;
        let pixels = (size * enlarged).round();
        (pixels as u16, size / pixels)
    }
}

/// Draws one frame of a sheet whose frames stand side by side.
pub fn draw_frame(sheet: &Texture2D, index: usize, count: usize, area: Rect) {
    draw_frame_tinted(sheet, index, count, area, WHITE);
}

pub fn draw_frame_tinted(sheet: &Texture2D, index: usize, count: usize, area: Rect, tint: Color) {
    let width = sheet.width() / count as f32;
    let source = Some(Rect::new(width * index as f32, 0.0, width, sheet.height()));
    let params = DrawTextureParams { source, dest_size: Some(area.size()), ..Default::default() };
    draw_texture_ex(sheet, area.x, area.y, tint, params);
}

pub fn draw_in(texture: &Texture2D, area: Rect) {
    draw_frame(texture, 0, 1, area);
}

pub fn draw_at(texture: &Texture2D, x: f32, y: f32) {
    draw_texture(texture, x, y, WHITE);
}
