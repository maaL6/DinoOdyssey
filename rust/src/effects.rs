//! Things that only please the eye: sparks, dust, falling snow, floating points and shaking.

use dino_odyssey::world::Area;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::assets::Assets;
use crate::view::{View, HEIGHT, SMALL_FONT_SIZE, WIDTH};

const SHAKE_SECONDS: f32 = 0.3;
const SHAKE_PIXELS: f32 = 6.0;
const TEXT_SECONDS: f32 = 1.0;

const FLASH_SECONDS: f32 = 0.25;
const WAVE_SECONDS: f32 = 0.7;
const WAVE_SIZE: f32 = 1700.0;

const DUST: Color = Color::new(0.75, 0.95, 0.9, 0.55);
const FLAMES: [Color; 3] =
    [Color::new(1.0, 0.42, 0.11, 1.0), Color::new(1.0, 0.7, 0.24, 1.0), Color::new(1.0, 0.95, 0.65, 1.0)];
const METAL: Color = Color::new(0.62, 0.62, 0.85, 1.0);
const ICE: Color = Color::new(0.65, 0.92, 1.0, 1.0);
pub const GOLD: Color = Color::new(1.0, 0.92, 0.51, 1.0);
pub const GREEN: Color = Color::new(0.56, 1.0, 0.45, 1.0);
pub const RED: Color = Color::new(1.0, 0.16, 0.35, 1.0);
pub const PINK: Color = Color::new(1.0, 0.55, 0.75, 1.0);
pub const BLUE: Color = Color::new(0.55, 0.85, 1.0, 1.0);
pub const VIOLET: Color = Color::new(0.82, 0.7, 1.0, 1.0);
const AMBER: Color = Color::new(1.0, 0.72, 0.3, 1.0);

struct Particle {
    position: Vec2,
    velocity: Vec2,
    gravity: f32,
    /// 1 when it stays above the same piece of ground, less when it is in the distance.
    follows_ground: f32,
    size: f32,
    color: Color,
    age: f32,
    life: f32,
}

struct FloatingText {
    text: String,
    position: Vec2,
    color: Color,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    particles: Vec<Particle>,
    texts: Vec<FloatingText>,
    /// The rings of a roar: where they come from, and since when.
    waves: Vec<(Vec2, f32)>,
    flash: Option<(Color, f32)>,
    shake: f32,
    weather: f32,
}

impl Effects {
    /// `scrolled` is how far the ground moved: what was left behind moves with it.
    pub fn update(&mut self, seconds: f32, scrolled: f32) {
        for particle in &mut self.particles {
            particle.age += seconds;
            particle.velocity.y += particle.gravity * seconds;
            particle.position += particle.velocity * seconds;
            particle.position.x -= scrolled * particle.follows_ground;
        }
        self.particles.retain(|p| p.age < p.life && p.position.y < HEIGHT + 20.0 && p.position.x > -30.0);
        for text in &mut self.texts {
            text.age += seconds;
            text.position.y -= 45.0 * seconds;
        }
        self.texts.retain(|text| text.age < TEXT_SECONDS);
        for (_, age) in &mut self.waves {
            *age += seconds;
        }
        self.waves.retain(|(_, age)| *age < WAVE_SECONDS);
        self.flash = self.flash.map(|(color, left)| (color, left - seconds)).filter(|(_, left)| *left > 0.0);
        self.shake = (self.shake - seconds).max(0.0);
    }

    pub fn draw(&self, view: &View, assets: &Assets) {
        for particle in &self.particles {
            let left = 1.0 - particle.age / particle.life;
            let size = particle.size * (0.5 + 0.5 * left);
            let color = Color { a: particle.color.a * (left * 2.5).min(1.0), ..particle.color };
            let corner = particle.position - Vec2::splat(size / 2.0);
            let params = DrawTextureParams { dest_size: Some(Vec2::splat(size)), ..Default::default() };
            draw_texture_ex(&assets.spark, corner.x, corner.y, color, params);
        }
        for (center, age) in &self.waves {
            let progress = age / WAVE_SECONDS;
            let size = Vec2::splat(WAVE_SIZE * progress.sqrt());
            let corner = *center - size / 2.0;
            let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
            draw_texture_ex(&assets.wave, corner.x, corner.y, Color { a: 1.0 - progress, ..GOLD }, params);
        }
        if let Some((color, left)) = self.flash {
            let color = Color { a: 0.24 * left / FLASH_SECONDS, ..color };
            draw_rectangle(-10.0, -10.0, WIDTH + 20.0, HEIGHT + 20.0, color);
        }
        for text in &self.texts {
            let color = Color { a: ((TEXT_SECONDS - text.age) * 3.0).min(1.0), ..text.color };
            let width = view.text_width(&text.text, &assets.font, SMALL_FONT_SIZE);
            let x = (text.position.x - width / 2.0).clamp(5.0, WIDTH - width - 5.0);
            view.text(&text.text, x, text.position.y, &assets.font, SMALL_FONT_SIZE, color);
        }
    }

    /// Where to move the picture while it shakes.
    pub fn shake_offset(&self) -> Vec2 {
        let strength = self.shake / SHAKE_SECONDS * SHAKE_PIXELS;
        vec2(gen_range(-1.0, 1.0), gen_range(-1.0, 1.0)) * strength
    }

    pub fn shake(&mut self) {
        self.shake = SHAKE_SECONDS;
    }

    pub fn flash(&mut self, color: Color) {
        self.flash = Some((color, FLASH_SECONDS));
    }

    pub fn wave(&mut self, from: &Area) {
        self.waves.push((vec2(from.x + from.w, from.y + 10.0), 0.0));
    }

    pub fn stop_shaking(&mut self) {
        self.shake = 0.0;
    }

    pub fn text(&mut self, text: String, over: &Area, color: Color) {
        let position = vec2(over.x + over.w / 2.0, over.y - 24.0);
        self.texts.push(FloatingText { text, position, color, age: 0.0 });
    }

    fn burst(
        &mut self,
        count: usize,
        from: &Area,
        speed: f32,
        gravity: f32,
        sizes: (f32, f32),
        colors: &[Color],
    ) {
        let center = vec2(from.x + from.w / 2.0, from.y + from.h / 2.0);
        for index in 0..count {
            let direction = Vec2::from_angle(gen_range(0.0, std::f32::consts::TAU));
            self.particles.push(Particle {
                position: center + direction * gen_range(0.0, from.w / 3.0),
                velocity: direction * gen_range(0.25, 1.0) * speed,
                gravity,
                follows_ground: 1.0,
                size: gen_range(sizes.0, sizes.1),
                color: colors[index % colors.len()],
                age: 0.0,
                life: gen_range(0.35, 0.8),
            });
        }
    }

    pub fn explosion(&mut self, area: &Area) {
        self.burst(20, area, 260.0, 60.0, (12.0, 34.0), &FLAMES);
        self.burst(12, area, 330.0, 700.0, (5.0, 10.0), &[METAL]);
    }

    pub fn splinters(&mut self, area: &Area) {
        let foot = Area::new(area.x, area.bottom() - 14.0, area.w, 10.0);
        self.burst(14, &foot, 230.0, 800.0, (5.0, 12.0), &[ICE, WHITE]);
    }

    pub fn sparkle(&mut self, area: &Area, color: Color) {
        self.burst(18, area, 170.0, 40.0, (7.0, 16.0), &[color, WHITE]);
    }

    pub fn amber(&mut self, area: &Area) {
        self.burst(5, area, 120.0, 40.0, (5.0, 10.0), &[AMBER, WHITE]);
    }

    /// A shield, or ice, breaking all along an area.
    pub fn shards(&mut self, area: &Area) {
        let parts = (area.w / 40.0).ceil().max(1.0);
        for part in 0..parts as usize {
            let part = Area::new(area.x + area.w * part as f32 / parts, area.y, area.w / parts, area.h);
            self.burst(6, &part, 240.0, 700.0, (5.0, 13.0), &[ICE, WHITE, BLUE]);
        }
    }

    /// Where a shot hits the Warden: the side facing the player.
    pub fn sparks(&mut self, boss: &Area) {
        let side = Area::new(boss.x - 10.0, boss.y + boss.h * 0.55, 30.0, 40.0);
        self.burst(14, &side, 280.0, 300.0, (6.0, 16.0), &[FLAMES[1], FLAMES[2], METAL]);
    }

    pub fn big_explosion(&mut self, boss: &Area) {
        for _ in 0..7 {
            let x = boss.x + gen_range(0.0, boss.w - 40.0);
            let y = boss.y + gen_range(0.0, boss.h - 40.0);
            self.explosion(&Area::new(x, y, 50.0, 50.0));
        }
    }

    /// Small clouds on both sides of the feet.
    pub fn dust(&mut self, player: &Area, count: usize) {
        for _ in 0..count {
            self.particles.push(Particle {
                position: vec2(player.x + gen_range(0.0, player.w), player.bottom() - 2.0),
                velocity: vec2(gen_range(-90.0, 90.0), gen_range(-60.0, -8.0)),
                gravity: 60.0,
                follows_ground: 1.0,
                size: gen_range(9.0, 20.0),
                color: DUST,
                age: 0.0,
                life: gen_range(0.25, 0.5),
            });
        }
    }

    /// Something in the air for each zone: spores, snow, then embers.
    pub fn weather(&mut self, zone: usize, seconds: f32) {
        self.weather += seconds * [0.0, 9.0, 34.0, 16.0][zone];
        while self.weather >= 1.0 {
            self.weather -= 1.0;
            let x = gen_range(0.0, WIDTH * 1.5);
            let (position, velocity, size, color) = match zone {
                1 => {
                    let color = Color::new(0.7, 1.0, 0.5, 0.7);
                    (vec2(x, gen_range(120.0, 380.0)), vec2(-12.0, gen_range(-26.0, -8.0)), (4.0, 9.0), color)
                }
                2 => (
                    vec2(x, -8.0),
                    vec2(-35.0, gen_range(70.0, 130.0)),
                    (4.0, 9.0),
                    Color { a: 0.85, ..WHITE },
                ),
                _ => (vec2(x, 400.0), vec2(-20.0, gen_range(-120.0, -50.0)), (3.0, 8.0), FLAMES[1]),
            };
            self.particles.push(Particle {
                position,
                velocity,
                gravity: 0.0,
                follows_ground: 0.4,
                size: gen_range(size.0, size.1),
                color,
                age: 0.0,
                life: gen_range(2.5, 4.5),
            });
        }
    }
}
