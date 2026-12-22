//! What the player asks for during a run, with a keyboard or with a touch screen.

use macroquad::prelude::*;

use crate::assets::Assets;
use crate::view::{draw_frame_tinted, View, HEIGHT, WIDTH};

const JUMP_KEYS: [KeyCode; 3] = [KeyCode::Space, KeyCode::Up, KeyCode::W];
const SLIDE_KEYS: [KeyCode; 2] = [KeyCode::Down, KeyCode::S];
const SHOOT_KEYS: [KeyCode; 2] = [KeyCode::M, KeyCode::X];
const ROAR_KEYS: [KeyCode; 2] = [KeyCode::N, KeyCode::C];
const PAUSE_KEYS: [KeyCode; 2] = [KeyCode::P, KeyCode::Escape];

/// The top of the screen is for the pause button.
const TOP_BAR: f32 = 70.0;
// Touching near a corner does something special, even outside the picture: this is where the
// thumbs rest on a phone. Touching anywhere else jumps.
const RIGHT_SIDE: f32 = WIDTH - 200.0;
const SHOOT_FROM: f32 = 280.0;
const ROAR_FROM: f32 = 150.0;
const ROAR_SIDE: f32 = WIDTH - 160.0;
const LEFT_SIDE: f32 = 160.0;
const SLIDE_FROM: f32 = 310.0;
/// Moving a finger down by this much slides, or falls faster.
const SWIPE: f32 = 40.0;
/// Unless it moves slower than this, in units per second: a thumb that rests on the screen
/// drifts.
const DRIFT: f32 = 160.0;

#[derive(Clone, Copy, Default)]
pub struct Controls {
    /// The jump key was pressed just now.
    pub jump: bool,
    /// It is held right now.
    pub jump_held: bool,
    pub slide: bool,
    pub slide_held: bool,
    pub shoot: bool,
    pub shoot_held: bool,
    pub roar: bool,
    pub pause: bool,
    /// Like `jump`, but touching the screen does not count.
    pub confirm: bool,
}

/// What a finger does, from the moment it touches the screen until it leaves it.
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Jump,
    Slide,
    Shoot,
    Roar,
    Nothing,
}

#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    role: Role,
    /// Where a swipe down is measured from. It slowly follows the finger.
    top: f32,
}

/// Remembers whether the player has a touch screen.
#[derive(Default)]
pub struct Input {
    pub touch: bool,
    /// The fingers already on the screen in the previous frame.
    fingers: Vec<Finger>,
    waiting_for_release: bool,
}

fn role_at(position: Vec2) -> Role {
    if position.y <= TOP_BAR {
        Role::Nothing
    } else if position.x >= RIGHT_SIDE && position.y >= SHOOT_FROM {
        Role::Shoot
    } else if position.x >= ROAR_SIDE && position.y >= ROAR_FROM {
        Role::Roar // even when it is too early: a place that jumps or roars would be a trap
    } else if position.x < LEFT_SIDE && position.y >= SLIDE_FROM {
        Role::Slide
    } else {
        Role::Jump
    }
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
            slide: pressed(&SLIDE_KEYS),
            slide_held: down(&SLIDE_KEYS),
            shoot: pressed(&SHOOT_KEYS),
            shoot_held: down(&SHOOT_KEYS),
            roar: pressed(&ROAR_KEYS),
            pause: pressed(&PAUSE_KEYS),
            confirm: pressed(&JUMP_KEYS),
        };

        let mut fingers = Vec::new();
        for touch in touches() {
            self.touch = true;
            let position = view.window_to_view(touch.position / screen_dpi_scale());
            let held = !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled);
            // Only the last phase of the frame is known: a quick tap may already have ended.
            let known = self.fingers.iter().find(|finger| finger.id == touch.id).copied();
            let known = known.filter(|_| touch.phase != TouchPhase::Started);
            if known.is_none() && touch.phase == TouchPhase::Cancelled {
                continue;
            }
            let started = known.is_none();
            let mut finger =
                known.unwrap_or_else(|| Finger { id: touch.id, role: role_at(position), top: position.y });
            finger.top = position.y.min(finger.top + DRIFT * get_frame_time());
            let swiped = finger.role == Role::Jump && position.y - finger.top > SWIPE;
            if swiped {
                finger.role = Role::Slide;
            }

            match finger.role {
                Role::Jump => {
                    controls.jump |= started;
                    controls.jump_held |= held;
                }
                Role::Slide => {
                    controls.slide |= started || swiped;
                    controls.slide_held |= held;
                }
                Role::Shoot => {
                    controls.shoot |= started;
                    controls.shoot_held |= held;
                }
                Role::Roar => controls.roar |= started,
                Role::Nothing => {}
            }
            if held {
                fingers.push(finger);
            }
        }
        self.fingers = fingers;

        if self.waiting_for_release {
            self.waiting_for_release = controls.jump_held || controls.shoot_held || controls.slide_held;
            return Controls { pause: controls.pause, ..Default::default() };
        }
        controls
    }

    /// Shows where to touch.
    pub fn draw(&self, assets: &Assets, controls: Controls, can_shoot: bool, can_roar: bool) {
        if !self.touch {
            return;
        }
        let show = |image, active, x, y, opacity| {
            let area = Rect::new(x, y, 120.0, 120.0);
            draw_frame_tinted(image, usize::from(active), 2, area, Color::new(1.0, 1.0, 1.0, opacity));
        };
        let right = WIDTH - 140.0;
        show(&assets.touch_jump, controls.jump_held, 20.0, 185.0, 0.7);
        show(&assets.touch_slide, controls.slide_held, 20.0, HEIGHT - 195.0, 0.7);
        show(
            &assets.touch_shoot,
            controls.shoot_held,
            right,
            HEIGHT - 205.0,
            if can_shoot { 0.8 } else { 0.25 },
        );
        let pulse = 0.75 + 0.25 * (get_time() * 7.0).sin() as f32;
        show(&assets.touch_roar, can_roar, right, 165.0, if can_roar { pulse } else { 0.25 });
    }
}
