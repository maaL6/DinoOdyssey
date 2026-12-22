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
const HOT_AIR_PIXELS_PER_SECOND: f64 = 260.0;
/// The shots leave the cannons of the Warden, then come down to where they hurt.
const CANNONS_ABOVE_SHOTS: f32 = 58.0;
const SHOT_COMES_DOWN_IN: f32 = 110.0;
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
    pub fn draw(&self, assets: &Assets, world: &World, alpha: f32, skin: usize) {
        let behind = (1.0 - alpha) * world.speed;
        let ground = self.draw_background(assets, world, behind);

        for area in &world.updrafts {
            draw_hot_air(assets, Rect::new(area.x + behind, area.y, area.w, area.h));
        }
        for platform in &world.platforms {
            if platform.kind == PlatformKind::Ice {
                draw_ice(assets, platform, behind, alpha);
                continue;
            }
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

        for mushroom in &world.mushrooms {
            // Squashed for a moment after throwing the player.
            let squashed = mushroom.x < world.player.right() && !world.on_ground;
            let center = mushroom.x + behind + mushroom.w / 2.0;
            let sprite = Rect::new(center - 48.0, mushroom.bottom() - 74.0, 96.0, 80.0);
            draw_frame(&assets.mushroom, usize::from(squashed), 2, sprite);
        }
        if let Some(boss) = &world.boss {
            draw_boss(assets, boss);
        }
        for obstacle in &world.obstacles {
            let own_step = (1.0 - alpha) * obstacle.own_speed;
            if obstacle.kind == ObstacleKind::Plasma {
                draw_plasma(assets, obstacle, world.boss.as_ref(), behind + own_step);
            } else {
                draw_obstacle(assets, obstacle, behind + own_step);
            }
        }
        let floating = (get_time() * 3.0).sin() as f32 * 3.0;
        for item in &world.power_ups {
            let (area, picture) = (item.area, assets.power_up(item.kind));
            // The glow goes beyond what can be touched.
            let (glow, lift) = match item.kind {
                PowerUpKind::Potion => (0.0, 0.0),
                PowerUpKind::Amber => (9.0, floating),
                _ => (8.0, floating - 6.0),
            };
            let size = area.w + 2.0 * glow;
            draw_in(picture, Rect::new(area.x + behind - glow, area.y - glow + lift, size, size));
        }
        for key in &world.keys {
            let area = Rect::new(key.x + behind - 10.0, key.y - 10.0 + floating, key.w + 20.0, key.h + 20.0);
            draw_in(&assets.key, area);
        }
        for bullet in &world.bullets {
            draw_at(&assets.bullets[skin], bullet.area.x - (1.0 - alpha) * BULLET_SPEED, bullet.area.y);
        }

        draw_player(assets, world, alpha, skin);

        // Time goes slowly under a violet light, which leaves gently.
        let slow = (world.slow_ticks as f32 / 30.0).min(1.0);
        draw_rectangle(-10.0, -10.0, WIDTH + 20.0, HEIGHT + 20.0, Color::new(0.55, 0.35, 1.0, 0.13 * slow));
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

/// Streaks of heat going up, repeated to fill the area.
fn draw_hot_air(assets: &Assets, area: Rect) {
    let (width, height) = (assets.hot_air.width(), assets.hot_air.height());
    let risen = (get_time() * HOT_AIR_PIXELS_PER_SECOND % f64::from(height)) as f32;
    // A glow without hard edges: thinner and thinner bands.
    for band in 0..12 {
        let margin = band as f32 * 6.0 - 30.0;
        draw_rectangle(
            area.x + margin,
            0.0,
            area.w - 2.0 * margin,
            HEIGHT,
            Color::new(1.0, 0.45, 0.2, 0.011),
        );
    }
    let mut done = 0.0;
    while done < area.w {
        let part = (area.w - done).min(width);
        for y in [-risen, height - risen] {
            let params =
                DrawTextureParams { source: Some(Rect::new(0.0, 0.0, part, height)), ..Default::default() };
            draw_texture_ex(&assets.hot_air, area.x + done, y, Color::new(1.0, 1.0, 1.0, 0.6), params);
        }
        done += part;
    }
}

/// Trembles once cracked, then falls.
fn draw_ice(assets: &Assets, ice: &Platform, behind: f32, alpha: f32) {
    let falling = ice.cracking.saturating_sub(ICE_HOLDS_TICKS) as f32;
    let falling = (falling - 1.0 + alpha).max(0.0);
    let trembling = if ice.cracking > 0 && falling == 0.0 { (get_time() * 70.0).sin() as f32 } else { 0.0 };
    let y = ice.y - 7.0 + trembling + 0.35 * falling * falling;
    let tint = Color { a: (1.0 - falling / 40.0).max(0.0), ..WHITE };
    let area = Rect::new(ice.x + behind, y, ice.w, 39.0);
    draw_frame_tinted(&assets.ice, usize::from(ice.cracking > 0), 2, area, tint);
}

fn draw_boss(assets: &Assets, boss: &Boss) {
    let area = boss.area;
    if let Some(shot) = boss.next_shot() {
        // The way of the next shot.
        let blink = 0.13 + 0.07 * (get_time() * 22.0).sin() as f32;
        draw_rectangle(-10.0, shot.y + 4.0, shot.x + 10.0, shot.h - 8.0, Color::new(1.0, 0.3, 0.55, blink));
    }
    let frame = match boss.aim {
        None => 0,
        Some(Aim::Low) => 1,
        Some(Aim::High) => 2,
    };
    let (x, y) = (area.x + area.w / 2.0 - 125.0, area.y + area.h / 2.0 - 133.0);
    draw_frame(&assets.boss, frame, 3, Rect::new(x, y, 240.0, 240.0));
}

fn draw_plasma(assets: &Assets, plasma: &Obstacle, boss: Option<&Boss>, behind: f32) {
    let area = plasma.area;
    let travelled = boss.map_or(SHOT_COMES_DOWN_IN, |boss| boss.area.x - area.x);
    let left = 1.0 - (travelled / SHOT_COMES_DOWN_IN).clamp(0.0, 1.0);
    let center = vec2(area.x + behind + area.w / 2.0, area.y + area.h / 2.0);
    let sprite = Rect::new(center.x - 55.0, center.y - 44.0 - CANNONS_ABOVE_SHOTS * left * left, 132.0, 88.0);
    draw_frame(&assets.plasma, usize::from(get_time() % 0.12 > 0.06), 2, sprite);
}

/// The sprites are larger than the areas that hurt.
fn draw_obstacle(assets: &Assets, obstacle: &Obstacle, behind: f32) {
    let area = obstacle.area;
    let (left, center) = (area.x + behind, area.x + behind + area.w / 2.0);
    let time = get_time() + f64::from(area.w); // any constant: it only sets the rhythm
    match obstacle.kind {
        ObstacleKind::Poison => draw_in(&assets.poison, Rect::new(left - 15.0, area.y - 10.0, 70.0, 70.0)),
        ObstacleKind::Plasma => {} // see `draw_plasma`
        ObstacleKind::Wire => {
            // The end of the wire is at the bottom of the picture; the top is cut to size.
            const END: f32 = 505.0;
            let (width, height) = (assets.wire.width() / 2.0, assets.wire.height());
            let cut = (END - area.h).max(0.0);
            let frame = if time % 0.24 > 0.12 { width } else { 0.0 };
            let source = Some(Rect::new(frame, cut, width, height - cut));
            let params = DrawTextureParams { source, ..Default::default() };
            draw_texture_ex(&assets.wire, center - width / 2.0, area.bottom() - END + cut, WHITE, params);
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
    if world.sliding {
        draw_in(&assets.sliding_dinos[skin], area);
    } else if world.on_ground {
        let frame = (world.distance / PIXELS_PER_RUNNING_FRAME) as usize % RUNNING_FRAMES;
        draw_frame(&assets.dinos[skin], frame, RUNNING_FRAMES, area);
    } else {
        let falling = usize::from(world.velocity_y > 0.0);
        draw_frame(&assets.jumping_dinos[skin], falling, 2, area);
    }
    if world.shield {
        let size = 94.0 + 2.0 * (get_time() * 4.0).sin() as f32;
        let center = vec2(world.player.x + world.player.w / 2.0, feet - STANDING_HEIGHT / 2.0);
        draw_in(&assets.bubble, Rect::new(center.x - size / 2.0, center.y - size / 2.0, size, size));
    }
}
