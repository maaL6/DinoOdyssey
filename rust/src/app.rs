//! The screens around the game. Each `run_...` function shows one screen until the player
//! leaves it, and returns the screen to show next.

use dino_odyssey::progress::{Progress, SKINS};
use dino_odyssey::story::{Memory, ENDING, STORY};
use dino_odyssey::world::World;
use macroquad::miniquad::date;
use macroquad::prelude::*;

use crate::assets::Assets;
use crate::audio::Audio;
use crate::button::Button;
use crate::game::{Run, SKIN_NAMES, SKIN_POWER_TEXTS};
use crate::input::Input;
use crate::scene::Scene;
use crate::storage;
use crate::view::{draw_at, draw_frame, draw_in, View, FONT_SIZE, HEIGHT, SMALL_FONT_SIZE, WIDTH};

/// A page in a browser cannot close itself.
pub const CAN_QUIT: bool = cfg!(not(target_arch = "wasm32"));

pub const TEXT_COLOR: Color = Color::new(1.0, 1.0, 1.0, 0.59);
pub const STORY_COLOR: Color = Color::new(0.75, 1.0, 0.94, 1.0);
pub const KEY_COLOR: Color = Color::new(1.0, 0.92, 0.51, 1.0);

const SLIDER_START: f32 = 60.0;
const SLIDER_END: f32 = 230.0;
const SLIDER_Y: f32 = 465.0;
const KNOB_SIZE: f32 = 40.0;
/// The volume, in percent, when the sound is turned on again.
const START_VOLUME: u32 = 50;

const LABTUBE_FRAMES: usize = 3;
const LABTUBE_FRAME_SECONDS: f64 = 0.2;
const SECONDS_PER_DAY: f64 = 24.0 * 60.0 * 60.0;

const LEAVE: Button = Button::small(2.0, 3.0);
const PREVIOUS_PAGE: Button = Button::small(693.0, 440.0).hover_first();
const NEXT_PAGE: Button = Button::small(740.0, 440.0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Help,
    SkinSelector,
    Memories,
    Playing,
    GameOver,
    Ending,
    Quit,
}

pub struct App {
    pub assets: Assets,
    pub scene: Scene,
    pub audio: Audio,
    pub input: Input,
    pub progress: Progress,
    /// The day of the daily level being played, or `None` in a normal run.
    pub day: Option<u32>,
    pub run: Run,
}

impl App {
    pub fn new(assets: Assets, scene: Scene) -> Self {
        let progress = Progress::from_text(&storage::load());
        Self {
            assets,
            scene,
            audio: Audio::new(progress.volume as f32 / 100.0),
            input: Input::default(),
            progress,
            day: None,
            run: Run::default(),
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
                Screen::Ending => self.run_ending().await,
                Screen::Quit => Screen::Quit,
            };
            // Without this, the click that left a screen would also press a button of the next.
            next_frame().await;
        }
    }

    pub fn save(&self) {
        save_with(self.progress.clone());
    }

    /// Saves the progress as if the run ended now, in case it never ends properly: a browser
    /// does not tell when the page is closed.
    pub fn save_during(&self, world: &World) {
        let mut progress = self.progress.clone();
        progress.finish_run(world, self.day);
        save_with(progress);
    }

    /// Learns what another window saved. Only between two runs: during one, the save already
    /// counts a part of it.
    pub fn synchronize(&mut self) {
        self.progress.merge(&Progress::from_text(&storage::load()));
        self.save();
    }

    async fn run_menu(&mut self) -> Screen {
        const PLAY: Button = Button::wide(420.0, 215.0);
        const DAILY: Button = Button::wide(420.0, 275.0);
        const HELP: Button = Button::wide(420.0, 335.0);
        const CLOSE: Button = Button::small(740.0, 0.0);
        const SETTINGS: Button = Button::small(740.0, 45.0);
        const MEMORIES: Button = Button::small(740.0, 90.0);
        const SOUND: Button = Button::small(0.0, 435.0);
        const EFFECTS: Button = Button::small(245.0, 435.0);

        self.synchronize();
        let mut dragging_slider = false;
        loop {
            let view = View::begin(&self.assets.font);
            let today = today(); // may change while the menu is open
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
                self.day = None;
                next = Some(Screen::Playing);
            }
            if self.clicked(&view, &DAILY, &self.assets.daily_button) {
                self.day = Some(today);
                next = Some(Screen::Playing);
            }
            if self.clicked(&view, &HELP, &self.assets.help_button) {
                next = Some(Screen::Help);
            }

            let font = &self.assets.font;
            for (day, y) in [(None, 247.0), (Some(today), 307.0)] {
                let best = self.progress.best(day);
                if best > 0 {
                    view.text(&format!("best {best}"), 582.0, y, font, SMALL_FONT_SIZE, STORY_COLOR);
                }
            }

            let muted = self.progress.volume == 0;
            let sound_image =
                if muted { &self.assets.sound_off_button } else { &self.assets.sound_on_button };
            if self.clicked(&view, &SOUND, sound_image) {
                self.set_volume(if muted { START_VOLUME } else { 0 });
                self.save();
            }
            let calm = self.progress.calm != 0;
            let effects_image =
                if calm { &self.assets.effects_off_button } else { &self.assets.effects_on_button };
            if self.clicked(&view, &EFFECTS, effects_image) {
                self.progress.calm = u32::from(!calm);
                self.save();
            }
            if EFFECTS.is_hovered(&view) {
                let state = if calm { "off" } else { "on" };
                let text = format!("Flashes and shaking: {state}");
                view.text(&text, 300.0, 455.0, &self.assets.font, SMALL_FONT_SIZE, STORY_COLOR);
            }
            self.show_volume_slider(&view, &mut dragging_slider);

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    fn set_volume(&mut self, percent: u32) {
        self.progress.volume = percent;
        self.audio.set_volume(percent as f32 / 100.0);
    }

    fn show_volume_slider(&mut self, view: &View, dragging: &mut bool) {
        let bar = Rect::new(SLIDER_START, SLIDER_Y - 10.0, SLIDER_END - SLIDER_START, 20.0);
        let mouse = view.mouse();
        if is_mouse_button_pressed(MouseButton::Left) && bar.contains(mouse) {
            *dragging = true;
        }
        if *dragging {
            let position = ((mouse.x - SLIDER_START) / bar.w).clamp(0.0, 1.0);
            self.set_volume((position * 100.0).round() as u32);
            if !is_mouse_button_down(MouseButton::Left) {
                *dragging = false;
                self.save();
            }
        }

        let knob_x = SLIDER_START + self.audio.volume() * bar.w;
        draw_in(&self.assets.slider, Rect::new(bar.x, SLIDER_Y - 5.0, bar.w, 13.0));
        let half = KNOB_SIZE / 2.0;
        draw_in(&self.assets.knob, Rect::new(knob_x - half, SLIDER_Y - half + 2.0, KNOB_SIZE, KNOB_SIZE));
    }

    async fn run_help(&mut self) -> Screen {
        const PAGES: usize = 8;
        let mut page = 0;
        loop {
            let view = View::begin(&self.assets.font);
            self.input.read(&view, false); // to know whether to speak of keys or of touching
            if page == 0 {
                draw_at(&self.assets.introduction, 0.0, 0.0);
            } else {
                draw_at(&self.assets.help_frame, 0.0, 0.0);
                self.draw_instructions(&view, page);
            }
            let next = self.show_page_buttons(&view, &mut page, PAGES);

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    /// Three lines per page, each with its picture.
    fn draw_instructions(&self, view: &View, page: usize) {
        let assets = &self.assets;
        let touch = self.input.touch;
        let (jump, shoot) = if touch { ("Tap", "Bottom right") } else { ("SPACE", "M") };
        let (slide, roar) = if touch { ("Bottom left, or swipe down", "Right side") } else { ("DOWN", "N") };
        let lines: [(&Texture2D, usize, [String; 2]); 3] = match page {
            1 => [
                (&assets.jumping_dinos[0], 2, [format!("{jump}: jump."), "Hold it to jump higher.".into()]),
                (
                    &assets.sliding_dinos[0],
                    1,
                    [format!("{slide}: slide."), "In the air, fall faster.".into()],
                ),
                (&assets.potion, 1, ["Green potions give three shots.".into(), format!("{shoot}: shoot.")]),
            ],
            2 => [
                (&assets.wire, 2, ["Slide under the wires.".into(), "Jumping does not help.".into()]),
                (&assets.robot, 1, ["Only machines can be shot.".into(), "Dodge everything else.".into()]),
                (
                    &assets.heart,
                    4,
                    ["Three hits end the run.".into(), "So does falling off the road.".into()],
                ),
            ],
            3 => [
                (
                    &assets.roar_icon,
                    2,
                    ["Shots, amber and close calls".into(), "make your voice stronger.".into()],
                ),
                (
                    &assets.wave,
                    1,
                    [format!("{roar}: roar, once it is ready."), "It clears the whole road.".into()],
                ),
                (
                    &assets.effects_on_button,
                    2,
                    ["Close calls and shots in a row".into(), "multiply their points.".into()],
                ),
            ],
            4 => [
                (&assets.shield, 1, ["A shield takes the next hit".into(), "for you.".into()]),
                (&assets.clock, 1, ["A clock slows time down".into(), "for a few seconds.".into()]),
                (&assets.life, 1, ["A heart heals one wound.".into(), "They are rare.".into()]),
            ],
            5 => [
                (&assets.plant, 2, ["Greenhouse: these flowers".into(), "need a long jump.".into()]),
                (&assets.crystal, 1, ["Frozen Vault: look up,".into(), "crystals fall on the road.".into()]),
                (
                    &assets.drone,
                    2,
                    ["Reactor: drones are fast.".into(), "Shoot them or let them pass.".into()],
                ),
            ],
            6 => [
                (&assets.mushroom, 2, ["Mushrooms throw you".into(), "over what follows.".into()]),
                (&assets.ice, 2, ["Thin ice breaks under you:".into(), "jump as soon as it cracks.".into()]),
                (
                    &assets.hot_air,
                    1,
                    ["Hot air carries you: hold jump".into(), "to rise, let go to sink.".into()],
                ),
            ],
            _ => [
                (&assets.key, 1, ["Each run hides one golden key,".into(), "and each key a memory.".into()]),
                (&assets.amber, 1, ["Amber shows the way up:".into(), "harder, but richer.".into()]),
                (&assets.boss, 3, ["The Warden ends each lap.".into(), "Dodge, then shoot back.".into()]),
            ],
        };
        for (index, (picture, frames, text)) in lines.iter().enumerate() {
            let y = 165.0 + 92.0 * index as f32;
            let frame = if *frames == 4 { 3 } else { 0 };
            // Only the end of what is very tall.
            let width = picture.width() / *frames as f32;
            let height = picture.height().min(width * 1.4);
            let source = Rect::new(width * frame as f32, picture.height() - height, width, height);
            let size = vec2(width, height) * (110.0 / width).min(88.0 / height);
            let params =
                DrawTextureParams { source: Some(source), dest_size: Some(size), ..Default::default() };
            draw_texture_ex(picture, 150.0 - size.x / 2.0, y + 40.0 - size.y / 2.0, WHITE, params);
            view.text(&text[0], 230.0, y + 14.0, &assets.font, SMALL_FONT_SIZE, STORY_COLOR);
            view.text(&text[1], 230.0, y + 42.0, &assets.font, SMALL_FONT_SIZE, STORY_COLOR);
        }
    }

    async fn run_memories(&mut self) -> Screen {
        const LOST: Memory = Memory {
            title: "? ? ?",
            lines: &["This memory is still missing.", "", "Jump for the golden keys", "to bring it back."],
        };

        // The ending is one more page, once it has been seen.
        let pages = STORY.len() + usize::from(self.progress.ending_seen != 0);
        let recovered = self.progress.memories as usize;
        let mut page = recovered.saturating_sub(1); // open on the latest one
        loop {
            let view = View::begin(&self.assets.font);
            let font = &self.assets.font;
            if let Some(memory) = STORY.get(page) {
                let (memory, title_color) =
                    if page < recovered { (memory, KEY_COLOR) } else { (&LOST, TEXT_COLOR) };
                draw_in(&self.assets.key, Rect::new(350.0, 20.0, 100.0, 100.0));
                view.text_centered(memory.title, 130.0, font, FONT_SIZE, title_color);
                for (line, y) in memory.lines.iter().zip((190..).step_by(32)) {
                    view.text_centered(line, y as f32, font, SMALL_FONT_SIZE, STORY_COLOR);
                }
                let position = format!("{} / {}", page + 1, STORY.len());
                view.text_centered(&position, 460.0, font, SMALL_FONT_SIZE, TEXT_COLOR);
            } else {
                self.draw_ending(&view, f32::INFINITY);
            }
            let next = self.show_page_buttons(&view, &mut page, pages);

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    async fn run_ending(&mut self) -> Screen {
        self.progress.ending_seen = 1;
        self.save();
        self.audio.effect(&self.assets.unlock);
        let start = get_time();
        loop {
            let view = View::begin(&self.assets.font);
            self.draw_ending(&view, (get_time() - start) as f32);
            let left = self.clicked(&view, &NEXT_PAGE, &self.assets.continue_button);
            view.end();
            if let Some(screen) = quit_requested().or(left.then_some(Screen::Menu)) {
                return screen;
            }
            next_frame().await;
        }
    }

    /// The picture appears first, then its lines one after the other.
    fn draw_ending(&self, view: &View, seconds: f32) {
        draw_at(&self.assets.ending, 0.0, 0.0);
        let night = (1.0 - seconds / 1.5).clamp(0.0, 1.0);
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.0, night));
        for (index, line) in ENDING.iter().enumerate() {
            let opacity = (seconds - 1.5 - 1.6 * index as f32).clamp(0.0, 1.0);
            let y = 411.0 + 21.0 * index as f32;
            let color = Color { a: opacity, ..STORY_COLOR };
            view.text_centered(line, y, &self.assets.font, SMALL_FONT_SIZE, color);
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
        const TUBE_WIDTH: f32 = 125.0;

        loop {
            let view = View::begin(&self.assets.font);
            let mouse = view.mouse();
            let hovered = TUBES.iter().position(|&x| Rect::new(x, 0.0, TUBE_WIDTH, 360.0).contains(mouse));
            let available = hovered.filter(|skin| self.progress.is_unlocked(*skin));
            if let (Some(skin), true) = (available, is_mouse_button_pressed(MouseButton::Left)) {
                self.audio.effect(&self.assets.click);
                self.progress.skin = skin as u32;
                self.save();
            }

            let open_tube = available.unwrap_or(self.progress.skin as usize) + 1;
            draw_at(&self.assets.skin_selector[open_tube], 0.0, 0.0);
            for (_, x) in TUBES.iter().enumerate().filter(|(skin, _)| !self.progress.is_unlocked(*skin)) {
                // Darker towards the bottom, to leave the title readable.
                for row in 0..120 {
                    let shadow = Color::new(0.05, 0.02, 0.1, (row as f32 * 0.01).min(0.55));
                    draw_rectangle(*x, 122.0 + 2.0 * row as f32, TUBE_WIDTH, 2.0, shadow);
                }
                draw_at(&self.assets.lock, x + TUBE_WIDTH / 2.0 - 30.0, 225.0);
            }
            let shown = hovered.unwrap_or(self.progress.skin as usize);
            let (text, color) = if self.progress.is_unlocked(shown) {
                (
                    format!("{} {} (not in the daily level)", SKIN_NAMES[shown], SKIN_POWER_TEXTS[shown]),
                    STORY_COLOR,
                )
            } else {
                (format!("To open it: {}", self.mission_text(shown)), KEY_COLOR)
            };
            draw_rectangle(100.0, 452.0, 600.0, 34.0, Color::new(0.0, 0.0, 0.0, 0.6));
            view.text_centered(&text, 458.0, &self.assets.font, SMALL_FONT_SIZE, color);

            let mut next = None;
            if self.clicked(&view, &LEAVE, &self.assets.close_button) {
                next = Some(Screen::Menu);
            }
            if self.clicked(&view, &OK, &self.assets.ok_button) {
                self.day = None;
                next = Some(Screen::Playing);
            }

            view.end();
            if let Some(screen) = quit_requested().or(next) {
                return screen;
            }
            next_frame().await;
        }
    }

    /// Shows a button, and plays a sound when it is clicked.
    pub fn clicked(&self, view: &View, button: &Button, image: &Texture2D) -> bool {
        let clicked = button.show(view, image);
        if clicked {
            self.audio.effect(&self.assets.click);
        }
        clicked
    }
}

/// Everybody changes level at the same time, wherever they live.
pub fn today() -> u32 {
    (date::now() / SECONDS_PER_DAY) as u32
}

/// Keeps what another window may have saved in the meantime.
fn save_with(mut progress: Progress) {
    progress.merge(&Progress::from_text(&storage::load()));
    storage::save(&progress.to_text());
}

pub fn quit_requested() -> Option<Screen> {
    is_quit_requested().then_some(Screen::Quit)
}
