//! The screens of the game. Each `run_...` function shows one screen until the player leaves
//! it, and returns the screen to show next.

use dino_odyssey::story::{Memory, STORY};
use dino_odyssey::world::*;
use macroquad::prelude::*;

use crate::assets::{Assets, HELP_PAGES, SKINS};
use crate::audio::Audio;
use crate::button::Button;
use crate::storage::{self, Slot};
use crate::view::{draw_at, draw_frame, draw_in, View, FONT_SIZE, HEIGHT, SMALL_FONT_SIZE, WIDTH};

/// A page in a browser cannot close itself.
const CAN_QUIT: bool = cfg!(not(target_arch = "wasm32"));

const TEXT_COLOR: Color = Color::new(1.0, 1.0, 1.0, 0.59);
const STORY_COLOR: Color = Color::new(0.75, 1.0, 0.94, 1.0);
const KEY_COLOR: Color = Color::new(1.0, 0.92, 0.51, 1.0);

const SLIDER_START: f32 = 60.0;
const SLIDER_END: f32 = 230.0;
const SLIDER_Y: f32 = 465.0;
const KNOB_SIZE: f32 = 40.0;
const START_VOLUME: f32 = 0.5;

const LABTUBE_FRAMES: usize = 3;
const LABTUBE_FRAME_SECONDS: f64 = 0.2;
const RUNNING_FRAMES: usize = 4;
const PIXELS_PER_RUNNING_FRAME: f64 = 22.5;
/// How much faster each background layer moves than the one behind it, compared with the ground.
const LAYER_SPEED_STEP: f64 = 0.05;
const BLINK_TICKS: u32 = 6;
const HURT_FLASH_TICKS: u32 = 15;
const HURT_FLASH_ALPHA: f32 = 0.24;
const MESSAGE_SECONDS: f32 = 2.5;

const LEAVE: Button = Button::small(2.0, 3.0);
const PREVIOUS_PAGE: Button = Button::small(693.0, 440.0).hover_first();
const NEXT_PAGE: Button = Button::small(740.0, 440.0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Help,
    SkinSelector,
    Memories,
    Playing,
    GameOver,
    Quit,
}

pub struct App {
    assets: Assets,
    audio: Audio,
    world: World,
    high_score: u32,
    /// Pieces of the story recovered so far, over all runs.
    memories: usize,
    /// Those recovered during the current run.
    new_memories: usize,
    selected_skin: Option<usize>,
}

impl App {
    pub fn new(assets: Assets) -> Self {
        Self {
            assets,
            audio: Audio::new(START_VOLUME),
            world: World::new(0),
            high_score: 0,
            memories: (storage::load(Slot::Memories) as usize).min(STORY.len()),
            new_memories: 0,
            selected_skin: None,
        }
    }

    pub async fn run(mut self) {
        prevent_quit(); // so that the score of a run is saved when the window is closed
        self.audio.start_music(&self.assets.menu_music);

        let mut screen = Screen::Menu;
        while screen != Screen::Quit {
            screen = match screen {
                Screen::Menu => self.run_menu().await,
                Screen::Help => self.run_help().await,
                Screen::SkinSelector => self.run_skin_selector().await,
                Screen::Memories => self.run_memories().await,
                Screen::Playing => self.run_game().await,
                Screen::GameOver => self.run_game_over().await,
                Screen::Quit => Screen::Quit,
            };
            // Without this, the click that left a screen would also press a button of the next.
            next_frame().await;
        }
    }

    async fn run_menu(&mut self) -> Screen {
        const PLAY: Button = Button::wide(420.0, 230.0);
        const HELP: Button = Button::wide(420.0, 300.0);
        const CLOSE: Button = Button::small(740.0, 0.0);
        const SETTINGS: Button = Button::small(740.0, 45.0);
        const MEMORIES: Button = Button::small(740.0, 90.0);
        const SOUND: Button = Button::small(0.0, 435.0);

        let mut dragging_slider = false;
        loop {
            let view = View::begin(&self.assets.font);
            let mut next = None;

            let frame = (get_time() / LABTUBE_FRAME_SECONDS) as usize % LABTUBE_FRAMES;
            draw_at(&self.assets.menu, 0.0, 0.0);
            draw_at(&self.assets.menu_shade, 0.0, 0.0);
            draw_frame(&self.assets.labtube, frame, LABTUBE_FRAMES, Rect::new(0.0, 0.0, WIDTH, HEIGHT));
            draw_at(&self.assets.vine, 0.0, 0.0);
            draw_at(&self.assets.name, 0.0, 0.0);

            if CAN_QUIT && self.clicked(&view, &CLOSE, &self.assets.close_button) {
                next = Some(Screen::Quit);
            }
            if self.clicked(&view, &SETTINGS, &self.assets.setting_button) {
                next = Some(Screen::SkinSelector);
            }
            if self.clicked(&view, &MEMORIES, &self.assets.menu_button) {
                next = Some(Screen::Memories);
            }
            if self.clicked(&view, &PLAY, &self.assets.play_button) {
                next = Some(Screen::Playing);
            }
            if self.clicked(&view, &HELP, &self.assets.help_button) {
                next = Some(Screen::Help);
            }

            let muted = self.audio.volume() == 0.0;
            let sound_image =
                if muted { &self.assets.sound_off_button } else { &self.assets.sound_on_button };
            if self.clicked(&view, &SOUND, sound_image) {
                self.audio.set_volume(if muted { START_VOLUME } else { 0.0 });
            }
            self.show_volume_slider(&view, &mut dragging_slider);

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    fn show_volume_slider(&mut self, view: &View, dragging: &mut bool) {
        let bar = Rect::new(SLIDER_START, SLIDER_Y - 10.0, SLIDER_END - SLIDER_START, 20.0);
        let mouse = view.mouse();
        if is_mouse_button_pressed(MouseButton::Left) && bar.contains(mouse) {
            *dragging = true;
        }
        *dragging &= is_mouse_button_down(MouseButton::Left);
        if *dragging {
            self.audio.set_volume(((mouse.x - SLIDER_START) / bar.w).clamp(0.0, 1.0));
        }

        let knob_x = SLIDER_START + self.audio.volume() * bar.w;
        draw_in(&self.assets.slider, Rect::new(bar.x, SLIDER_Y - 5.0, bar.w, 13.0));
        let half = KNOB_SIZE / 2.0;
        draw_in(&self.assets.knob, Rect::new(knob_x - half, SLIDER_Y - half + 2.0, KNOB_SIZE, KNOB_SIZE));
    }

    async fn run_help(&mut self) -> Screen {
        let mut page = 0;
        loop {
            let view = View::begin(&self.assets.font);
            draw_at(&self.assets.help[page], 0.0, 0.0);
            let next = self.show_page_buttons(&view, &mut page, HELP_PAGES);

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    async fn run_memories(&mut self) -> Screen {
        const LOST: Memory = Memory {
            title: "? ? ?",
            lines: &["This memory is still missing.", "", "Jump for the golden keys", "to bring it back."],
        };

        let mut page = self.memories.saturating_sub(1); // open on the latest one
        loop {
            let view = View::begin(&self.assets.font);
            let font = &self.assets.font;
            let (memory, title_color) =
                if page < self.memories { (&STORY[page], KEY_COLOR) } else { (&LOST, TEXT_COLOR) };

            draw_in(&self.assets.key, Rect::new(350.0, 20.0, 100.0, 100.0));
            view.text_centered(memory.title, 130.0, font, FONT_SIZE, title_color);
            for (line, y) in memory.lines.iter().zip((190..).step_by(32)) {
                view.text_centered(line, y as f32, font, SMALL_FONT_SIZE, STORY_COLOR);
            }
            let position = format!("{} / {}", page + 1, STORY.len());
            view.text_centered(&position, 460.0, font, SMALL_FONT_SIZE, TEXT_COLOR);
            let next = self.show_page_buttons(&view, &mut page, STORY.len());

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    /// The buttons to turn pages, and the one going back to the menu.
    fn show_page_buttons(&self, view: &View, page: &mut usize, pages: usize) -> Option<Screen> {
        if self.clicked(view, &NEXT_PAGE, &self.assets.continue_button) {
            *page = (*page + 1).min(pages - 1);
        }
        if self.clicked(view, &PREVIOUS_PAGE, &self.assets.back_button) {
            *page = page.saturating_sub(1);
        }
        self.clicked(view, &LEAVE, &self.assets.close_button).then_some(Screen::Menu)
    }

    async fn run_skin_selector(&mut self) -> Screen {
        const OK: Button = Button::wide(310.0, 370.0);
        const TUBES: [f32; SKINS] = [60.0, 244.0, 429.0, 616.0];

        loop {
            let view = View::begin(&self.assets.font);
            let mouse = view.mouse();
            let hovered = TUBES.iter().position(|&x| Rect::new(x, 0.0, 125.0, 360.0).contains(mouse));
            if hovered.is_some() && is_mouse_button_pressed(MouseButton::Left) {
                self.audio.effect(&self.assets.click);
                self.selected_skin = hovered;
            }

            let open_tube = hovered.or(self.selected_skin).map_or(0, |skin| skin + 1);
            draw_at(&self.assets.skin_selector[open_tube], 0.0, 0.0);
            let mut next = None;
            if self.clicked(&view, &LEAVE, &self.assets.close_button) {
                next = Some(Screen::Menu);
            }
            if self.clicked(&view, &OK, &self.assets.ok_button) {
                next = Some(Screen::Playing);
            }

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    async fn run_game(&mut self) -> Screen {
        const PAUSE: Button = Button::small(744.0, 0.0);
        const TO_MENU: Button = Button::small(370.0, 220.0);

        self.world = World::new(macroquad::miniquad::date::now().to_bits());
        self.high_score = storage::load(Slot::HighScore);
        self.new_memories = 0;
        self.audio.start_music(&self.assets.game_music);

        let mut step = FixedStep::default();
        let mut paused = false;
        let mut message = String::new();
        let mut message_seconds = 0.0;

        loop {
            let mut toggle_pause = is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape);
            if !paused {
                // Holding the key keeps jumping. A very short tap is only seen as pressed.
                if is_key_down(KeyCode::Space) || is_key_pressed(KeyCode::Space) {
                    self.world.press_jump();
                }
                if is_key_pressed(KeyCode::M) {
                    self.world.press_shoot();
                }

                let mut events = Vec::new();
                for _ in 0..step.advance(f64::from(get_frame_time())) {
                    events.extend(self.world.tick());
                }
                self.play_world_sounds(&events);

                message_seconds -= get_frame_time();
                if events.contains(&Event::Key) {
                    message = self.recover_memory();
                    message_seconds = MESSAGE_SECONDS;
                }
            }

            let view = View::begin(&self.assets.font);
            let mut next = self.world.dead.then_some(Screen::GameOver);
            self.draw_world(step.alpha());
            self.draw_hud(&view);
            if message_seconds > 0.0 {
                view.text_centered(&message, 75.0, &self.assets.font, SMALL_FONT_SIZE, KEY_COLOR);
            }
            let pause_image = if paused { &self.assets.continue_button } else { &self.assets.pause_button };
            toggle_pause |= self.clicked(&view, &PAUSE, pause_image);
            if paused && self.clicked(&view, &TO_MENU, &self.assets.menu_button) {
                next = Some(Screen::Menu);
            }
            view.end();

            if toggle_pause {
                paused = !paused;
                self.audio.pause_music(paused);
            }
            if let Some(screen) = quit_requested().or(next) {
                if self.world.score() > self.high_score {
                    storage::save(Slot::HighScore, self.world.score());
                }
                match screen {
                    Screen::Menu => self.audio.start_music(&self.assets.menu_music),
                    _ => self.audio.stop_music(),
                }
                return screen;
            }
            next_frame().await;
        }
    }

    async fn run_game_over(&mut self) -> Screen {
        const AGAIN: Button = Button::wide(200.0, 300.0);
        const QUIT: Button = Button::wide(420.0, 300.0);
        const TO_MENU: Button = Button::small(370.0, 370.0);

        loop {
            let view = View::begin(&self.assets.font);
            self.draw_world(1.0);
            self.draw_hud(&view);
            draw_at(&self.assets.game_over, 0.0, 0.0);

            let mut next = None;
            if self.clicked(&view, &AGAIN, &self.assets.again_button) {
                next = Some(Screen::Playing);
            }
            if self.clicked(&view, &QUIT, &self.assets.quit_button) {
                next = Some(if CAN_QUIT { Screen::Quit } else { Screen::Menu });
            }
            if self.clicked(&view, &TO_MENU, &self.assets.menu_button) {
                next = Some(Screen::Menu);
            }
            if self.new_memories > 0 {
                let text = format!("New memories: {}. Read them from the menu.", self.new_memories);
                view.text_centered(&text, 440.0, &self.assets.font, SMALL_FONT_SIZE, KEY_COLOR);
            }

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                if screen == Screen::Menu {
                    self.audio.start_music(&self.assets.menu_music);
                }
                return screen;
            }
            next_frame().await;
        }
    }

    /// Shows a button, and plays a sound when it is clicked.
    fn clicked(&self, view: &View, button: &Button, image: &Texture2D) -> bool {
        let clicked = button.show(view, image);
        if clicked {
            self.audio.effect(&self.assets.click);
        }
        clicked
    }

    fn play_world_sounds(&self, events: &[Event]) {
        for event in events {
            let sound = match event {
                Event::Jump => &self.assets.jump,
                Event::Shoot => &self.assets.shoot,
                Event::PowerUp | Event::Key => &self.assets.buff,
                Event::Hurt | Event::Death => &self.assets.lose,
                _ => continue,
            };
            self.audio.effect(sound);
        }
    }

    /// Unlocks the next piece of the story and returns the message to show. It is saved at
    /// once, so that a memory is kept however the run ends.
    fn recover_memory(&mut self) -> String {
        let Some(memory) = STORY.get(self.memories) else {
            return format!("+{KEY_POINTS}");
        };
        self.memories += 1;
        self.new_memories += 1;
        storage::save(Slot::Memories, self.memories as u32);
        format!("Memory {}/{} recovered: {}", self.memories, STORY.len(), memory.title)
    }

    /// Draws the world between its previous tick (alpha 0) and its current one (alpha 1), so
    /// that movement stays smooth on displays faster than the world.
    fn draw_world(&self, alpha: f32) {
        let world = &self.world;
        let assets = &self.assets;
        let behind = (1.0 - alpha) * world.speed;

        for (index, layer) in assets.background.iter().enumerate() {
            let speed = index as f64 * LAYER_SPEED_STEP;
            let scrolled = (world.distance - f64::from(behind)).max(0.0) * speed;
            let offset = (scrolled % f64::from(layer.width())).floor() as f32;
            draw_at(layer, -offset, 0.0);
            draw_at(layer, layer.width() - offset, 0.0);
        }
        draw_at(&assets.background_shade, 0.0, 0.0);

        for platform in &world.platforms {
            let source = Rect::new(0.0, 0.0, platform.w.min(assets.ground.width()), assets.ground.height());
            let params = DrawTextureParams {
                source: Some(source),
                dest_size: Some(vec2(platform.w, 10.0)),
                ..Default::default()
            };
            draw_texture_ex(&assets.ground, platform.x + behind, platform.y, WHITE, params);
        }

        for obstacle in &world.obstacles {
            // The sprites are larger than the areas that hurt.
            let (image, left, top) = match obstacle.kind {
                ObstacleKind::Poison => (&assets.poison, 15.0, 10.0),
                _ => (&assets.robot, 10.0, 20.0),
            };
            draw_in(image, Rect::new(obstacle.area.x + behind - left, obstacle.area.y - top, 70.0, 70.0));
        }
        for item in &world.power_ups {
            draw_in(&assets.power_up, Rect::new(item.x + behind, item.y, item.w, item.h));
        }
        for key in &world.keys {
            draw_in(&assets.key, Rect::new(key.x + behind - 10.0, key.y - 10.0, key.w + 20.0, key.h + 20.0));
        }

        let skin = self.selected_skin.unwrap_or(0);
        for bullet in &world.bullets {
            draw_at(&assets.bullets[skin], bullet.area.x - (1.0 - alpha) * BULLET_SPEED, bullet.area.y);
        }

        let blinked_off = !world.dead && world.invincible_ticks / BLINK_TICKS % 2 == 1;
        if !blinked_off {
            let y = world.previous_player_y + (world.player.y - world.previous_player_y) * alpha;
            let frame = (world.distance / PIXELS_PER_RUNNING_FRAME) as usize % RUNNING_FRAMES;
            let area = Rect::new(world.player.x - 31.0, y - 23.0, 100.0, 100.0);
            draw_frame(&assets.dinos[skin], frame, RUNNING_FRAMES, area);
        }

        let flash = world.invincible_ticks.saturating_sub(INVINCIBLE_TICKS - HURT_FLASH_TICKS);
        if flash > 0 && !world.dead {
            let alpha = HURT_FLASH_ALPHA * flash as f32 / HURT_FLASH_TICKS as f32;
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(1.0, 0.16, 0.35, alpha));
        }
    }

    fn draw_hud(&self, view: &View) {
        let assets = &self.assets;
        let font = &assets.font;

        let heart = Rect::new(20.0, 425.0, 140.0, 60.0);
        draw_frame(&assets.heart, self.world.hearts as usize, MAX_HEARTS as usize + 1, heart);

        draw_at(&assets.bullets[self.selected_skin.unwrap_or(0)], 20.0, 15.0);
        view.text(&self.world.ammo.to_string(), 100.0, 15.0, font, FONT_SIZE, TEXT_COLOR);
        draw_in(&assets.key, Rect::new(40.0, 45.0, 50.0, 50.0));
        let memories = format!("{}/{}", self.memories, STORY.len());
        view.text(&memories, 100.0, 55.0, font, FONT_SIZE, TEXT_COLOR);

        // Grows to the left, away from the pause button.
        let score = format!("{} /{}", self.world.score(), self.high_score);
        let x = 735.0 - view.text_width(&score, font, FONT_SIZE);
        view.text(&score, x, 15.0, font, FONT_SIZE, TEXT_COLOR);
    }
}

fn quit_requested() -> Option<Screen> {
    is_quit_requested().then_some(Screen::Quit)
}
