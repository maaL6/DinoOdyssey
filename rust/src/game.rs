//! A run, and the screen that follows it.

use dino_odyssey::progress::{daily_run, Outcome, MACHINES_FOR_SKIN, SKINS};
use dino_odyssey::story::{BOSS_DEFEATED, BOSS_LEFT, BOSS_NAME, STORY, ZONE_NAMES};
use dino_odyssey::world::*;
use macroquad::prelude::*;

use crate::app::{quit_requested, today, App, Screen, CAN_QUIT, KEY_COLOR, STORY_COLOR, TEXT_COLOR};
use crate::button::Button;
use crate::effects::{Effects, BLUE, GOLD, GREEN, PINK, RED, VIOLET};
use crate::input::Controls;
use crate::view::{draw_at, draw_frame, draw_in, View, FONT_SIZE, SMALL_FONT_SIZE, WIDTH};

const MESSAGE_SECONDS: f32 = 2.5;
const TITLE_SECONDS: f32 = 3.0;
/// The world stops for an instant when the player is hit.
const HIT_PAUSE_SECONDS: f32 = 0.09;
/// Jumping in the heat of the run must not leave the results by accident.
const GAME_OVER_SECONDS: f64 = 0.6;
/// After a frame this long, the player was somewhere else: in another tab, for example.
const AWAY_SECONDS: f32 = 1.0;
const LONGEST_FRAME_SECONDS: f32 = 0.25;
const SECONDS_BETWEEN_SAVES: f32 = 2.0;
/// A jump lasting this long was a full one.
const FULL_JUMP_TICKS: u32 = 46;

/// Things explained during the first runs, until the player has done them once.
#[derive(Clone, Copy)]
enum Hint {
    Jump = 0b1,
    HoldJump = 0b10,
    Shoot = 0b100,
    Key = 0b1000,
    Slide = 0b1_0000,
    Roar = 0b10_0000,
    Ride = 0b100_0000,
    Ice = 0b1000_0000,
    Warden = 0b1_0000_0000,
}

/// What a run shows besides the world itself.
#[derive(Default)]
pub struct Run {
    pub world: Option<World>,
    pub effects: Effects,
    pub outcome: Outcome,
    /// The memory recovered during this run.
    pub memory: Option<usize>,
    message: String,
    message_seconds: f32,
    title: &'static str,
    title_seconds: f32,
    hit_pause: f32,
    jumped_at: u32,
    exploded_at: u32,
    roared_at: u32,
    unsaved_seconds: f32,
}

impl Run {
    fn show_title(&mut self, title: &'static str) {
        self.title = title;
        self.title_seconds = TITLE_SECONDS;
    }

    fn show_message(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.message_seconds = MESSAGE_SECONDS;
    }
}

impl App {
    pub async fn run_game(&mut self) -> Screen {
        const PAUSE: Button = Button::small(744.0, 0.0);
        const TO_MENU: Button = Button::small(370.0, 220.0);

        self.synchronize();
        self.day = self.day.map(|_| today()); // it may have changed since the last run
        let mut world = match self.day {
            Some(day) => daily_run(day),
            None => self.progress.new_run(macroquad::miniquad::date::now().to_bits()),
        };
        self.run = Run::default();
        self.run.show_title(ZONE_NAMES[0]);
        self.audio.start_music(&self.assets.game_music);
        self.input.wait_for_release();

        let mut step = FixedStep::default();
        let mut paused = false;
        loop {
            let view = View::begin(&self.assets.font);
            let can_roar = world.energy == ROAR_ENERGY;
            let controls = self.input.read(&view);
            let away = get_frame_time() > AWAY_SECONDS;
            let mut toggle_pause = controls.pause || (away && !paused);
            if !paused && !away {
                self.advance(&mut world, &mut step, controls);
            }

            let mut next = world.dead.then_some(Screen::GameOver);
            self.draw_world(&view, &world, step.alpha());
            self.draw_hud(&view, &world);
            self.draw_messages(&view, &world);
            self.input.draw(&self.assets, controls, world.ammo > 0, can_roar);

            let pause_image = if paused { &self.assets.continue_button } else { &self.assets.pause_button };
            toggle_pause |= self.clicked(&view, &PAUSE, pause_image);
            if paused && self.clicked(&view, &TO_MENU, &self.assets.menu_button) {
                next = Some(Screen::Menu);
            }
            view.end();

            if toggle_pause {
                paused = !paused;
                self.audio.pause_music(paused);
                self.run.effects.stop_shaking();
                self.save_during(&world);
            }
            if let Some(mut screen) = quit_requested().or(next) {
                self.run.outcome = self.progress.finish_run(&world, self.day);
                self.synchronize();
                self.run.world = Some(world);
                if screen == Screen::Menu && self.ending_is_due() {
                    screen = Screen::Ending;
                }
                match screen {
                    Screen::Menu | Screen::Ending => self.audio.start_music(&self.assets.menu_music),
                    _ => self.audio.stop_music(),
                }
                return screen;
            }
            next_frame().await;
        }
    }

    /// Lets the world live for the duration of a frame.
    fn advance(&mut self, world: &mut World, step: &mut FixedStep, controls: Controls) {
        let seconds = get_frame_time().min(LONGEST_FRAME_SECONDS);
        if controls.slide {
            world.press_down();
        }
        if !controls.slide_held {
            world.release_down();
        }
        if controls.jump {
            world.press_jump();
        } else if controls.jump_held {
            world.hold_jump();
        }
        if !controls.jump_held {
            world.release_jump(); // even right after pressing it: a very short tap
        }
        if controls.shoot {
            world.press_shoot();
        }
        if controls.roar {
            world.press_roar();
        }

        // The things in the world slow down with it, but not the messages.
        let world_seconds = seconds * world.time_scale();
        let before = world.distance;
        self.run.hit_pause = (self.run.hit_pause - seconds).max(0.0);
        if self.run.hit_pause == 0.0 {
            for _ in 0..step.advance(f64::from(world_seconds)) {
                for event in world.tick() {
                    self.react(world, event);
                }
            }
        }

        let crossed = |platform: &Platform| platform.right() < world.player.x;
        if world.platforms.iter().any(|platform| platform.kind == PlatformKind::Ice && crossed(platform)) {
            self.learn(Hint::Ice);
        }

        let run = &mut self.run;
        run.effects.update(world_seconds, (world.distance - before) as f32);
        run.effects.weather(world.zone(), world_seconds);
        run.message_seconds -= seconds;
        run.title_seconds -= seconds;
        run.unsaved_seconds += seconds;
        if run.unsaved_seconds > SECONDS_BETWEEN_SAVES {
            run.unsaved_seconds = 0.0;
            self.save_during(world);
        }
    }

    fn react(&mut self, world: &World, event: Event) {
        let calm = self.progress.calm != 0;
        let multiplied = |points: u32| {
            if world.combo > 1 {
                format!("+{points} x{}", world.combo)
            } else {
                format!("+{points}")
            }
        };
        let effects = &mut self.run.effects;
        match event {
            Event::Jump => {
                effects.dust(&world.player, 5);
                self.audio.effect(&self.assets.jump);
                self.run.jumped_at = world.ticks();
                self.learn(Hint::Jump);
            }
            Event::Land => {
                effects.dust(&world.player, 8);
                if world.ticks() - self.run.jumped_at >= FULL_JUMP_TICKS {
                    self.learn(Hint::HoldJump);
                }
            }
            Event::Shoot => {
                self.audio.effect(&self.assets.shoot);
                self.learn(Hint::Shoot);
            }
            Event::Slide => {
                effects.dust(&world.player, 7);
                self.audio.effect(&self.assets.slide);
                self.learn(Hint::Slide);
            }
            Event::Roar => {
                effects.wave(&world.player);
                self.run.roared_at = world.ticks();
                if !calm {
                    effects.shake();
                }
                self.audio.effect(&self.assets.roar);
                self.learn(Hint::Roar);
            }
            Event::PowerUp(kind) => self.take_power_up(world, kind),
            Event::ShieldBroken => {
                effects.shards(&world.player);
                if !calm {
                    effects.flash(BLUE);
                }
                self.audio.effect(&self.assets.shield_break);
            }
            Event::Bounce => {
                effects.dust(&world.player, 8);
                effects.sparkle(&world.player, PINK);
                self.audio.effect(&self.assets.bounce);
            }
            Event::Ride => {
                self.audio.effect(&self.assets.slide);
                self.learn(Hint::Ride);
            }
            Event::IceCracked(_) => self.audio.effect(&self.assets.crack),
            Event::IceBroken(area) => {
                effects.shards(&area);
                self.audio.effect(&self.assets.crack);
                self.learn(Hint::Ice);
            }
            Event::BossArrived => {
                self.run.show_title(BOSS_NAME);
                self.audio.effect(&self.assets.alarm);
            }
            Event::BossShot(_) => self.audio.effect(&self.assets.plasma_shot),
            Event::BossHit(area) => {
                effects.sparks(&area);
                self.audio.effect(&self.assets.boss_hit);
            }
            Event::BossDefeated(area) => {
                effects.big_explosion(&area);
                effects.text(format!("+{BOSS_POINTS}"), &area, GOLD);
                if !calm {
                    effects.shake();
                }
                self.audio.effect(&self.assets.explosion);
                self.audio.effect(&self.assets.victory);
                self.run.show_message(BOSS_DEFEATED);
                self.learn(Hint::Warden);
            }
            Event::BossLeft => {
                self.run.show_message(BOSS_LEFT);
                self.learn(Hint::Warden);
            }
            Event::Key => {
                effects.sparkle(&world.player, GOLD);
                self.audio.effect(&self.assets.buff);
                self.learn(Hint::Key);
                self.take_key(world);
            }
            Event::Hurt => {
                if !calm && !world.dead {
                    effects.shake();
                    effects.flash(RED);
                    self.run.hit_pause = HIT_PAUSE_SECONDS;
                }
                self.audio.effect(&self.assets.lose);
            }
            Event::Death => self.audio.effect(&self.assets.lose),
            Event::Destroyed { area, points } => {
                effects.explosion(&area);
                // The combo does not count for what a roar sweeps away.
                let swept = self.run.roared_at == world.ticks();
                let text = if swept { format!("+{points}") } else { multiplied(points) };
                effects.text(text, &area, GOLD);
                // A roar destroys many things at once: one sound is loud enough.
                if self.run.exploded_at != world.ticks() {
                    self.run.exploded_at = world.ticks();
                    self.audio.effect(&self.assets.explosion);
                }
            }
            Event::NearMiss { area, points } => {
                effects.text(format!("Close! {}", multiplied(points)), &area, STORY_COLOR);
                self.audio.effect(&self.assets.near_miss);
            }
            Event::CrystalLanded(area) => effects.splinters(&area),
            Event::ZoneEntered(zone) => {
                self.run.show_title(ZONE_NAMES[zone]);
                self.audio.effect(&self.assets.zone);
            }
        }
    }

    fn take_power_up(&mut self, world: &World, kind: PowerUpKind) {
        let (assets, effects) = (&self.assets, &mut self.run.effects);
        let (text, color, sound) = match kind {
            PowerUpKind::Amber => {
                effects.amber(&world.player);
                self.audio.effect(&assets.amber_taken);
                return;
            }
            PowerUpKind::Potion => (format!("+{} shots", world.shots_per_potion()), GREEN, &assets.buff),
            PowerUpKind::Shield => ("Shield!".to_owned(), BLUE, &assets.shield_up),
            PowerUpKind::Clock => ("Time slows down".to_owned(), VIOLET, &assets.slow_down),
            PowerUpKind::Heart => ("Heart!".to_owned(), PINK, &assets.shield_up),
        };
        effects.sparkle(&world.player, color);
        effects.text(text, &world.player, color);
        self.audio.effect(sound);
    }

    /// Unlocks the next piece of the story. It is saved at once, so that a memory is kept
    /// however the run ends. The keys of the daily level only give points.
    fn take_key(&mut self, world: &World) {
        let memory = if self.day.is_none() { self.progress.recover_memory() } else { None };
        if let Some(index) = memory {
            self.save();
            self.run.memory = memory;
            let title = STORY[index].title;
            self.run.show_message(format!("Memory {}/{} recovered: {title}", index + 1, STORY.len()));
        } else {
            self.run.effects.text(format!("+{KEY_POINTS}"), &world.player, GOLD);
        }
    }

    fn learn(&mut self, hint: Hint) {
        if self.progress.hints & hint as u32 == 0 {
            self.progress.hints |= hint as u32;
            self.save();
        }
    }

    fn hint(&self, world: &World) -> Option<&'static str> {
        let unknown = |hint: Hint| self.progress.hints & hint as u32 == 0;
        let ahead = |x: f32| x > world.player.x && x < WIDTH;
        let wire = world.obstacles.iter().any(|o| o.kind == ObstacleKind::Wire && ahead(o.area.x));
        let ice = world.platforms.iter().any(|p| p.kind == PlatformKind::Ice && p.x < WIDTH);
        let key_in_sight = world.keys.iter().any(|key| key.x < WIDTH);
        let aimed = world.boss.as_ref().and_then(|boss| boss.aim);

        // In order: what is needed at once comes before what only helps.
        let hints = [
            (Hint::Jump, true, "Press SPACE to jump", "Tap to jump"),
            (Hint::Warden, aimed == Some(Aim::Low), "Low shot: jump!", "Low shot: jump!"),
            (Hint::Warden, aimed == Some(Aim::High), "High shot: slide!", "High shot: slide!"),
            (Hint::Slide, wire, "Press DOWN to slide under the wire", "Touch the bottom left to slide"),
            (
                Hint::Ride,
                world.updrafts.iter().any(|area| area.x < WIDTH),
                "Hold SPACE to rise in the hot air",
                "Keep touching to rise in the hot air",
            ),
            (Hint::Ice, ice, "Thin ice: jump before it breaks!", "Thin ice: jump before it breaks!"),
            (Hint::Key, key_in_sight, "Jump for the golden key!", "Jump for the golden key!"),
            (Hint::Roar, world.energy == ROAR_ENERGY, "Press N to roar!", "Touch the right side to roar!"),
            (Hint::Shoot, world.ammo > 0, "Press M to shoot", "Tap on the bottom right to shoot"),
            (Hint::HoldJump, true, "Hold SPACE to jump higher", "Keep touching to jump higher"),
        ];
        let useful = hints.into_iter().find(|(hint, useful, ..)| *useful && unknown(*hint));
        useful.map(|(_, _, with_keys, with_touch)| if self.input.touch { with_touch } else { with_keys })
    }

    fn draw_world(&self, view: &View, world: &World, alpha: f32) {
        view.look_at(self.run.effects.shake_offset());
        self.scene.draw(&self.assets, world, alpha, self.progress.skin as usize);
        self.run.effects.draw(view, &self.assets);
        view.look_at(Vec2::ZERO);
    }

    fn draw_hud(&self, view: &View, world: &World) {
        let assets = &self.assets;
        let font = &assets.font;

        let heart = Rect::new(20.0, 425.0, 140.0, 60.0);
        draw_frame(&assets.heart, world.hearts as usize, MAX_HEARTS as usize + 1, heart);

        self.draw_energy(view, world);
        if let Some(boss) = &world.boss {
            let bar = Rect::new(440.0, 468.0, 340.0, 12.0);
            let left = boss.health as f32 / boss.full_health as f32;
            view.text(BOSS_NAME, bar.x, 440.0, font, SMALL_FONT_SIZE, PINK);
            draw_bar(bar, left, RED);
        }
        if world.slow_ticks > 0 {
            draw_in(&assets.clock, Rect::new(20.0, 95.0, 80.0, 80.0));
            let left = world.slow_ticks as f32 / SLOW_TICKS as f32;
            draw_bar(Rect::new(100.0, 132.0, 90.0, 8.0), left, VIOLET);
        }

        draw_at(&assets.bullets[self.progress.skin as usize], 20.0, 15.0);
        view.text(&world.ammo.to_string(), 100.0, 15.0, font, FONT_SIZE, TEXT_COLOR);
        draw_in(&assets.key, Rect::new(40.0, 45.0, 50.0, 50.0));
        let memories = format!("{}/{}", self.progress.memories, STORY.len());
        view.text(&memories, 100.0, 55.0, font, FONT_SIZE, TEXT_COLOR);

        // Grows to the left, away from the pause button.
        let right_aligned = |text: &str, y: f32, size: f32, color: Color| {
            view.text(text, 735.0 - view.text_width(text, font, size), y, font, size, color);
        };
        let score = format!("{} /{}", world.score(), self.progress.best(self.day));
        right_aligned(&score, 15.0, FONT_SIZE, TEXT_COLOR);
        if world.combo > 1 {
            let left = world.combo_ticks as f32 / COMBO_TICKS as f32;
            right_aligned(&format!("combo x{}", world.combo), 48.0, SMALL_FONT_SIZE, KEY_COLOR);
            draw_rectangle(735.0 - 110.0 * left, 73.0, 110.0 * left, 4.0, KEY_COLOR);
        } else if self.day.is_some() {
            right_aligned("daily level", 48.0, SMALL_FONT_SIZE, TEXT_COLOR);
        }
    }

    /// How soon the player can roar.
    fn draw_energy(&self, view: &View, world: &World) {
        let ready = world.energy == ROAR_ENERGY;
        let pulse = 0.7 + 0.3 * (get_time() * 7.0).sin() as f32;
        draw_frame(&self.assets.roar_icon, usize::from(ready), 2, Rect::new(160.0, 425.0, 60.0, 60.0));
        let color = if ready { Color { a: pulse, ..GOLD } } else { PINK };
        draw_bar(Rect::new(215.0, 450.0, 110.0, 10.0), world.energy as f32 / ROAR_ENERGY as f32, color);
        if ready {
            let text = if self.input.touch { "roar!" } else { "N: roar!" };
            view.text(text, 335.0, 442.0, &self.assets.font, SMALL_FONT_SIZE, color);
        }
    }

    fn draw_messages(&self, view: &View, world: &World) {
        let run = &self.run;
        let font = &self.assets.font;
        if run.message_seconds > 0.0 {
            view.text_centered(&run.message, 95.0, font, SMALL_FONT_SIZE, KEY_COLOR);
        }
        if run.title_seconds > 0.0 {
            let opacity = run.title_seconds.min(1.0);
            let color = Color { a: opacity, ..STORY_COLOR };
            view.text_centered(run.title, 130.0, font, FONT_SIZE, color);
        }
        if let Some(hint) = self.hint(world) {
            let width = view.text_width(hint, font, SMALL_FONT_SIZE) + 40.0;
            draw_rectangle((WIDTH - width) / 2.0, 172.0, width, 34.0, Color::new(0.0, 0.0, 0.0, 0.55));
            view.text_centered(hint, 178.0, font, SMALL_FONT_SIZE, WHITE);
        }
    }

    pub async fn run_game_over(&mut self) -> Screen {
        const AGAIN: Button = Button::wide(200.0, 300.0);
        const QUIT: Button = Button::wide(420.0, 300.0);
        const TO_MENU: Button = Button::small(370.0, 370.0);

        let Some(world) = self.run.world.take() else {
            return Screen::Menu;
        };
        let new_skins = self.run.outcome.unlocked_skins.clone();
        if !new_skins.is_empty() {
            self.audio.effect(&self.assets.unlock);
            self.progress.announce(&new_skins);
            self.save();
        }

        let start = get_time();
        loop {
            let view = View::begin(&self.assets.font);
            let controls = self.input.read(&view);
            self.run.effects.update(get_frame_time(), 0.0);
            self.draw_world(&view, &world, 1.0);
            draw_at(&self.assets.game_over, 0.0, 0.0);
            self.draw_results(&view, &world);

            let mut next = controls.confirm.then_some(Screen::Playing);
            if self.clicked(&view, &AGAIN, &self.assets.again_button) {
                next = Some(Screen::Playing);
            }
            if self.clicked(&view, &QUIT, &self.assets.quit_button) {
                next = Some(if CAN_QUIT { Screen::Quit } else { Screen::Menu });
            }
            if self.clicked(&view, &TO_MENU, &self.assets.menu_button) {
                next = Some(Screen::Menu);
            }
            next = next.filter(|_| get_time() - start > GAME_OVER_SECONDS);
            view.end();

            if let Some(mut screen) = quit_requested().or(next) {
                if screen != Screen::Quit && self.ending_is_due() {
                    screen = Screen::Ending;
                }
                if matches!(screen, Screen::Menu | Screen::Ending) {
                    self.audio.start_music(&self.assets.menu_music);
                }
                return screen;
            }
            next_frame().await;
        }
    }

    fn draw_results(&self, view: &View, world: &World) {
        let font = &self.assets.font;
        let small = |text: &str, y: f32, color: Color| {
            view.text_centered(text, y, font, SMALL_FONT_SIZE, color);
        };

        let score = world.score();
        if self.run.outcome.new_record {
            let record = if self.day.is_some() { "Best of the day" } else { "New record" };
            view.text_centered(&format!("{record}: {score}!"), 88.0, font, FONT_SIZE, KEY_COLOR);
        } else {
            view.text_centered(&format!("Score: {score}"), 88.0, font, FONT_SIZE, WHITE);
        }
        let details = format!(
            "Machines: {}    Close calls: {}    Best combo: x{}",
            world.machines_destroyed,
            world.near_misses,
            world.best_combo.max(1)
        );
        small(&details, 126.0, STORY_COLOR);
        let mut reached = format!("Reached: {}", ZONE_NAMES[world.zone()]);
        if world.bosses_defeated > 0 {
            reached += &format!("    Wardens defeated: {}", world.bosses_defeated);
        }
        small(&reached, 152.0, STORY_COLOR);

        if self.ending_is_due() {
            small("Every memory is back. Go on to see where they lead.", 432.0, KEY_COLOR);
        } else if let Some(memory) = self.run.memory {
            small(&format!("New memory: {}. Read it from the menu.", STORY[memory].title), 432.0, KEY_COLOR);
        }
        let new_skins: Vec<&str> = self.run.outcome.unlocked_skins.iter().map(|s| SKIN_NAMES[*s]).collect();
        let goal =
            (1..SKINS).find(|skin| !self.progress.is_unlocked(*skin)).map(|skin| self.mission_text(skin));
        if !new_skins.is_empty() {
            small(&format!("New dino: {}!", new_skins.join(" and ")), 458.0, KEY_COLOR);
        } else if let Some(goal) = goal {
            small(&format!("Next dino: {goal}"), 458.0, TEXT_COLOR);
        }
    }

    fn ending_is_due(&self) -> bool {
        self.progress.story_complete() && self.progress.ending_seen == 0
    }

    /// The mission that unlocks a skin, and how far it is.
    pub fn mission_text(&self, skin: usize) -> String {
        let mission = match skin {
            1 => format!("destroy {MACHINES_FOR_SKIN} machines"),
            2 => "reach the Frozen Vault".to_owned(),
            _ => "recover every memory".to_owned(),
        };
        let (done, goal) = self.progress.mission(skin);
        format!("{mission} ({done}/{goal})")
    }
}

fn draw_bar(area: Rect, filled: f32, color: Color) {
    let frame = Color::new(0.08, 0.04, 0.16, 0.75);
    draw_rectangle(area.x - 2.0, area.y - 2.0, area.w + 4.0, area.h + 4.0, frame);
    draw_rectangle(area.x, area.y, area.w * filled.clamp(0.0, 1.0), area.h, color);
}

pub const SKIN_NAMES: [&str; SKINS] = ["Violet", "Rose", "Azure", "Arcane"];

/// Shown in the skin selector, after the name.
pub const SKIN_POWER_TEXTS: [&str; SKINS] = [
    "starts with its voice half ready",
    "gets one more shot from each potion",
    "falls slowly while jump is held",
    "attracts the things around",
];
