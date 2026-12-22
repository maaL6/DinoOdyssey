//! What the player asks for during a run, with a keyboard or with a touch screen.

use macroquad::prelude::*;

use crate::assets::Assets;
use crate::view::{draw_frame_tinted, View, HEIGHT, WIDTH};

const JUMP_KEYS: [KeyCode; 3] = [KeyCode::Space, KeyCode::Up, KeyCode::W];
const SHOOT_KEYS: [KeyCode; 2] = [KeyCode::M, KeyCode::X];
const PAUSE_KEYS: [KeyCode; 2] = [KeyCode::P, KeyCode::Escape];

/// The top of the screen is for the pause button.
const TOP_BAR: f32 = 70.0;
/// Touching to the right of and below this point shoots, even outside the picture: this is
/// where the thumb rests on a phone. Touching anywhere else jumps.
const SHOOT_FROM: Vec2 = Vec2::new(WIDTH - 200.0, HEIGHT - 220.0);

#[derive(Clone, Copy, Default)]
pub struct Controls {
    /// The jump key was pressed just now.
    pub jump: bool,
    /// It is held right now.
    pub jump_held: bool,
    pub shoot: bool,
    pub shoot_held: bool,
    pub pause: bool,
    /// Like `jump`, but touching the screen does not count.
    pub confirm: bool,
}

/// Remembers whether the player has a touch screen.
#[derive(Default)]
pub struct Input {
    pub touch: bool,
    /// The fingers already on the screen in the previous frame.
    fingers: Vec<u64>,
    waiting_for_release: bool,
}

impl Input {
    /// Ignores what is held now: the finger or key that started a run must not also jump.
    pub fn wait_for_release(&mut self) {
        self.waiting_for_release = true;
    }

    pub fn read(&mut self, view: &View) -> Controls {
        let pressed = |keys: &[KeyCode]| keys.iter().any(|key| is_key_pressed(*key));
        let down = |keys: &[KeyCode]| keys.iter().any(|key| is_key_down(*key));
        let mut controls = Controls {
            jump: pressed(&JUMP_KEYS),
            jump_held: down(&JUMP_KEYS),
            shoot: pressed(&SHOOT_KEYS),
            shoot_held: down(&SHOOT_KEYS),
            pause: pressed(&PAUSE_KEYS),
            confirm: pressed(&JUMP_KEYS),
        };

        let mut fingers = Vec::new();
        for touch in touches() {
            self.touch = true;
            let position = view.window_to_view(touch.position / screen_dpi_scale());
            let held = !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled);
            if held {
                fingers.push(touch.id);
            }
            // Only the last phase of the frame is known: a quick tap may already have ended.
            let is_new = !self.fingers.contains(&touch.id) && touch.phase != TouchPhase::Cancelled;
            let started = is_new || touch.phase == TouchPhase::Started;
            if position.x >= SHOOT_FROM.x && position.y >= SHOOT_FROM.y {
                controls.shoot |= started;
                controls.shoot_held |= held;
            } else if position.y > TOP_BAR {
                controls.jump |= started;
                controls.jump_held |= held;
            }
        }
        self.fingers = fingers;

        if self.waiting_for_release {
            self.waiting_for_release = controls.jump_held || controls.shoot_held;
            return Controls { pause: controls.pause, ..Default::default() };
        }
        controls
    }

    /// Shows where to touch.
    pub fn draw(&self, assets: &Assets, controls: Controls, can_shoot: bool) {
        if !self.touch {
            return;
        }
        let show = |image, active, x, opacity| {
            let area = Rect::new(x, HEIGHT - 205.0, 120.0, 120.0);
            draw_frame_tinted(image, usize::from(active), 2, area, Color::new(1.0, 1.0, 1.0, opacity));
        };
        show(&assets.touch_jump, controls.jump_held, 20.0, 0.7);
        show(&assets.touch_shoot, controls.shoot_held, WIDTH - 140.0, if can_shoot { 0.8 } else { 0.25 });
    }
}
