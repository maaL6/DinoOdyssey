//! Draws the world of a run.

use dino_odyssey::world::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;

use crate::assets::{Assets, ZONE_LAYER};
use crate::view::{draw_at, draw_frame, draw_frame_tinted, draw_in, HEIGHT, WIDTH};

const RUNNING_FRAMES: usize = 4;
const PIXELS_PER_RUNNING_FRAME: f64 = 22.5;
/// How much faster each background layer moves than the one behind it, compared with the ground.
const LAYER_SPEED_STEP: f64 = 0.05;
const BLINK_TICKS: u32 = 6;
const HURT_FLASH_TICKS: u32 = 15;
const HURT_FLASH_ALPHA: f32 = 0.24;
/// How long the colors of a zone take to replace those of the previous one.
const ZONE_FADE_TICKS: f32 = 150.0;

/// Repaints the city in the colors of a zone: dark parts take one color, light parts another.
const TONE_SHADER: &str = "#version 100
precision mediump float;
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform vec4 shadows;
uniform vec4 lights;
void main() {
    vec4 pixel = texture2D(Texture, uv) * color;
    float light = clamp((dot(pixel.rgb, vec3(0.3, 0.59, 0.11)) - 0.12) / 0.55, 0.0, 1.0);
    vec3 repainted = mix(shadows.rgb, lights.rgb, light);
    gl_FragColor = vec4(mix(pixel.rgb, repainted, shadows.a), pixel.a);
}";

const VERTEX_SHADER: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}";

#[derive(Clone, Copy)]
struct Tone {
    /// The last number is how much of the original colors is replaced.
    shadows: [f32; 4],
    lights: [f32; 4],
    ground: [f32; 4],
}

const TONES: [Tone; ZONES] = [
    Tone { shadows: [0.2, 0.13, 0.3, 0.0], lights: [0.8, 0.85, 0.9, 1.0], ground: [1.0, 1.0, 1.0, 1.0] },
    Tone {
        shadows: [0.05, 0.19, 0.21, 0.86],
        lights: [0.77, 0.96, 0.75, 1.0],
        ground: [0.86, 1.0, 0.72, 1.0],
    },
    Tone {
        shadows: [0.08, 0.11, 0.31, 0.86],
        lights: [0.84, 0.96, 1.0, 1.0],
        ground: [0.86, 0.95, 1.0, 1.0],
    },
    Tone { shadows: [0.2, 0.06, 0.12, 0.86], lights: [1.0, 0.75, 0.59, 1.0], ground: [1.0, 0.78, 0.62, 1.0] },
];

fn mix(from: [f32; 4], to: [f32; 4], amount: f32) -> [f32; 4] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * amount)
}

pub struct Scene {
    tone: Material,
}

impl Scene {
    pub fn new() -> Result<Self, String> {
        let source = ShaderSource::Glsl { vertex: VERTEX_SHADER, fragment: TONE_SHADER };
        let blending = BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        );
        let params = MaterialParams {
            uniforms: vec![
                UniformDesc::new("shadows", UniformType::Float4),
                UniformDesc::new("lights", UniformType::Float4),
            ],
            pipeline_params: PipelineParams { color_blend: Some(blending), ..Default::default() },
            ..Default::default()
        };
        let tone =
            load_material(source, params).map_err(|error| format!("Can not use the shader: {error}"))?;
        Ok(Self { tone })
    }

    /// Draws the world between its previous tick (alpha 0) and its current one (alpha 1), so
    /// that movement stays smooth on displays faster than the world.
    pub fn draw(&self, assets: &Assets, world: &World, alpha: f32, skin: usize, calm: bool) {
        let behind = (1.0 - alpha) * world.speed;
        let ground = self.draw_background(assets, world, behind);

        for platform in &world.platforms {
            // Long platforms repeat the picture, every other time mirrored to hide the joints.
            let (width, height) = (assets.ground.width(), assets.ground.height());
            let mut done = 0.0;
            let mut mirrored = false;
            while done < platform.w {
                let part = (platform.w - done).min(width);
                let source = Rect::new(if mirrored { width - part } else { 0.0 }, 0.0, part, height);
                let params = DrawTextureParams {
                    source: Some(source),
                    dest_size: Some(vec2(part, 10.0)),
                    flip_x: mirrored,
                    ..Default::default()
                };
                draw_texture_ex(&assets.ground, platform.x + behind + done, platform.y, ground, params);
                done += part;
                mirrored = !mirrored;
            }
        }

        for obstacle in &world.obstacles {
            let own_step = (1.0 - alpha) * obstacle.own_speed;
            draw_obstacle(assets, obstacle, behind + own_step);
        }
        let floating = (get_time() * 3.0).sin() as f32 * 3.0;
        for item in &world.power_ups {
            let area = item.area;
            draw_in(&assets.power_up, Rect::new(area.x + behind, area.y, area.w, area.h));
        }
        for key in &world.keys {
            let area = Rect::new(key.x + behind - 10.0, key.y - 10.0 + floating, key.w + 20.0, key.h + 20.0);
            draw_in(&assets.key, area);
        }
        for bullet in &world.bullets {
            draw_at(&assets.bullets[skin], bullet.area.x - (1.0 - alpha) * BULLET_SPEED, bullet.area.y);
        }

        draw_player(assets, world, alpha, skin);

        let flash = world.invincible_ticks.saturating_sub(INVINCIBLE_TICKS - HURT_FLASH_TICKS);
        if flash > 0 && !world.dead && !calm {
            let alpha = HURT_FLASH_ALPHA * flash as f32 / HURT_FLASH_TICKS as f32;
            draw_rectangle(-10.0, -10.0, WIDTH + 20.0, HEIGHT + 20.0, Color::new(1.0, 0.16, 0.35, alpha));
        }
    }

    /// Returns the color of the ground.
    fn draw_background(&self, assets: &Assets, world: &World, behind: f32) -> Color {
        let zone = world.zone();
        let previous = if world.zones_entered() == 0 { zone } else { (zone + ZONES - 1) % ZONES };
        let fade = (world.ticks_in_zone() as f32 / ZONE_FADE_TICKS).min(1.0);
        let (from, to) = (TONES[previous], TONES[zone]);

        self.tone.set_uniform("shadows", mix(from.shadows, to.shadows, fade));
        self.tone.set_uniform("lights", mix(from.lights, to.lights, fade));

        let scrolled = (world.distance - f64::from(behind)).max(0.0);
        for (index, layer) in assets.background.iter().enumerate() {
            let speed = index as f64 * LAYER_SPEED_STEP;
            if index != ZONE_LAYER {
                gl_use_material(&self.tone);
                draw_layer(layer, scrolled * speed, 1.0);
                gl_use_default_material();
                continue;
            }
            // The silhouettes of a zone are painted in their own colors.
            let silhouettes =
                |zone: usize| if zone == 0 { layer } else { &assets.zone_backgrounds[zone - 1] };
            // The new ones appear before the old ones leave, or the distance would show through.
            if previous != zone && fade < 1.0 {
                draw_layer(silhouettes(previous), scrolled * speed, (2.0 - 2.0 * fade).min(1.0));
                draw_layer(silhouettes(zone), scrolled * speed, (2.0 * fade).min(1.0));
            } else {
                draw_layer(silhouettes(zone), scrolled * speed, 1.0);
            }
        }
        draw_at(&assets.background_shade, 0.0, 0.0);
        Color::from(mix(from.ground, to.ground, fade))
    }
}

fn draw_layer(layer: &Texture2D, scrolled: f64, opacity: f32) {
    let offset = (scrolled % f64::from(layer.width())).floor() as f32;
    let tint = Color { a: opacity, ..WHITE };
    draw_texture(layer, -offset, 0.0, tint);
    draw_texture(layer, layer.width() - offset, 0.0, tint);
}

/// The sprites are larger than the areas that hurt.
fn draw_obstacle(assets: &Assets, obstacle: &Obstacle, behind: f32) {
    let area = obstacle.area;
    let (left, center) = (area.x + behind, area.x + behind + area.w / 2.0);
    let time = get_time() + f64::from(area.w); // any constant: it only sets the rhythm
    match obstacle.kind {
        ObstacleKind::Poison => draw_in(&assets.poison, Rect::new(left - 15.0, area.y - 10.0, 70.0, 70.0)),
        ObstacleKind::Plasma => draw_in(&assets.spark, Rect::new(left, area.y, area.w, area.h)),
        ObstacleKind::Wire => {
            draw_line(center, area.y, center, area.bottom(), 4.0, Color::new(0.2, 0.13, 0.3, 1.0));
        }
        ObstacleKind::Robot => {
            let bob = (time * 5.0).sin() as f32 * 1.5;
            draw_in(&assets.robot, Rect::new(left - 10.0, area.y - 20.0 + bob, 70.0, 70.0));
        }
        ObstacleKind::Plant => {
            let frame = usize::from(time % 0.7 > 0.4);
            let sprite = Rect::new(center - 38.0, area.bottom() - 101.0, 78.0, 106.0);
            draw_frame(&assets.plant, frame, 2, sprite);
        }
        ObstacleKind::Crystal => {
            draw_in(&assets.crystal, Rect::new(center - 33.0, area.bottom() - 61.0, 66.0, 71.0));
        }
        ObstacleKind::Drone => {
            let frame = usize::from(time % 0.16 > 0.08);
            let bob = (time * 9.0).sin() as f32 * 2.0;
            let sprite = Rect::new(center - 48.0, area.y + area.h / 2.0 - 45.0 + bob, 108.0, 86.0);
            draw_frame(&assets.drone, frame, 2, sprite);
        }
    }
}

fn draw_player(assets: &Assets, world: &World, alpha: f32, skin: usize) {
    let blinked_off = !world.dead && world.invincible_ticks / BLINK_TICKS % 2 == 1;
    if blinked_off {
        return;
    }
    let feet = world.previous_feet + (world.player.bottom() - world.previous_feet) * alpha;
    let area = Rect::new(world.player.x - 31.0, feet - 73.0, 100.0, 100.0);
    if world.on_ground {
        let frame = (world.distance / PIXELS_PER_RUNNING_FRAME) as usize % RUNNING_FRAMES;
        draw_frame(&assets.dinos[skin], frame, RUNNING_FRAMES, area);
    } else {
        let falling = usize::from(world.velocity_y > 0.0);
        draw_frame_tinted(&assets.jumping_dinos[skin], falling, 2, area, WHITE);
    }
}
