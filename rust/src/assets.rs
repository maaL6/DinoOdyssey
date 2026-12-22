//! Every image, sound and font of the game.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use dino_odyssey::files::*;
use macroquad::audio::{load_sound_from_bytes, Sound};
use macroquad::miniquad::date;
use macroquad::prelude::*;

use crate::storage::asset_path;

/// The layer replaced by the silhouettes of each zone.
pub const ZONE_LAYER: usize = 7;

pub struct Assets {
    pub font: Font,

    pub game_music: Sound,
    pub menu_music: Sound,
    pub click: Sound,
    pub jump: Sound,
    pub lose: Sound,
    pub shoot: Sound,
    pub buff: Sound,
    pub explosion: Sound,
    pub near_miss: Sound,
    pub zone: Sound,
    pub unlock: Sound,

    pub menu: Texture2D,
    pub menu_shade: Texture2D,
    pub labtube: Texture2D,
    pub vine: Texture2D,
    pub name: Texture2D,
    pub slider: Texture2D,
    pub knob: Texture2D,
    pub introduction: Texture2D,
    pub help_frame: Texture2D,
    /// First the closed tubes, then one image per open tube.
    pub skin_selector: Vec<Texture2D>,

    pub play_button: Texture2D,
    pub daily_button: Texture2D,
    pub help_button: Texture2D,
    pub quit_button: Texture2D,
    pub again_button: Texture2D,
    pub ok_button: Texture2D,
    pub close_button: Texture2D,
    pub setting_button: Texture2D,
    pub menu_button: Texture2D,
    pub sound_on_button: Texture2D,
    pub sound_off_button: Texture2D,
    pub effects_on_button: Texture2D,
    pub effects_off_button: Texture2D,
    pub pause_button: Texture2D,
    pub continue_button: Texture2D,
    pub back_button: Texture2D,
    pub touch_jump: Texture2D,
    pub touch_shoot: Texture2D,
    pub lock: Texture2D,

    pub background: Vec<Texture2D>,
    pub zone_backgrounds: Vec<Texture2D>,
    pub background_shade: Texture2D,
    pub ground: Texture2D,
    pub poison: Texture2D,
    pub robot: Texture2D,
    pub plant: Texture2D,
    pub crystal: Texture2D,
    pub drone: Texture2D,
    pub power_up: Texture2D,
    pub key: Texture2D,
    pub heart: Texture2D,
    pub spark: Texture2D,
    pub game_over: Texture2D,
    pub ending: Texture2D,
    pub dinos: Vec<Texture2D>,
    pub jumping_dinos: Vec<Texture2D>,
    pub bullets: Vec<Texture2D>,
}

impl Assets {
    pub async fn load() -> Result<Self, String> {
        let mut loader = Loader::download().await?;
        let font = load_ttf_font_from_bytes(loader.bytes(FONT)?)
            .map_err(|error| format!("Can not read the font: {error}"))?;

        Ok(Self {
            font,

            game_music: loader.sound("loop.ogg").await?,
            menu_music: loader.sound("menu_audio.ogg").await?,
            click: loader.sound("mouse_click.ogg").await?,
            jump: loader.sound("jump_sound.wav").await?,
            lose: loader.sound("lose_sound.wav").await?,
            shoot: loader.sound("shooting_sound.ogg").await?,
            buff: loader.sound("buff_sound.ogg").await?,
            explosion: loader.sound("explosion.ogg").await?,
            near_miss: loader.sound("near_miss.ogg").await?,
            zone: loader.sound("zone.ogg").await?,
            unlock: loader.sound("unlock.ogg").await?,

            menu: loader.image("menu/bgg").await?,
            menu_shade: loader.image("menu/trans").await?,
            labtube: loader.image("menu/labtube").await?,
            vine: loader.image("menu/leo").await?,
            name: loader.image("menu/name").await?,
            slider: loader.image("button/slider").await?,
            knob: loader.image("button/knob").await?,
            introduction: loader.image("menu/help/1").await?,
            help_frame: loader.image("menu/help/frame").await?,
            skin_selector: loader.images("skin_selector", &TUBES).await?,

            play_button: loader.image("button/play").await?,
            daily_button: loader.image("button/daily").await?,
            help_button: loader.image("button/help").await?,
            quit_button: loader.image("button/quit").await?,
            again_button: loader.image("button/again").await?,
            ok_button: loader.image("button/ok_button").await?,
            close_button: loader.image("button/close").await?,
            setting_button: loader.image("button/setting").await?,
            menu_button: loader.image("button/menu").await?,
            sound_on_button: loader.image("button/sound_on").await?,
            sound_off_button: loader.image("button/sound_off").await?,
            effects_on_button: loader.image("button/effects_on").await?,
            effects_off_button: loader.image("button/effects_off").await?,
            pause_button: loader.image("button/pause").await?,
            continue_button: loader.image("button/continue").await?,
            back_button: loader.image("button/back").await?,
            touch_jump: loader.image("button/touch_jump").await?,
            touch_shoot: loader.image("button/touch_shoot").await?,
            lock: loader.image("button/lock").await?,

            background: loader.images("elements/background", &LAYERS).await?,
            zone_backgrounds: loader.images("elements/background", &ZONE_BACKGROUNDS).await?,
            background_shade: loader.image("elements/background/trans").await?,
            ground: loader.image("elements/ground").await?,
            poison: loader.image("elements/poison").await?,
            robot: loader.image("elements/robot").await?,
            plant: loader.image("elements/plant").await?,
            crystal: loader.image("elements/crystal").await?,
            drone: loader.image("elements/drone").await?,
            power_up: loader.image("elements/buff").await?,
            key: loader.image("elements/key").await?,
            heart: loader.image("elements/heart").await?,
            spark: loader.image("elements/spark").await?,
            game_over: loader.image("elements/endgame").await?,
            ending: loader.image("elements/ending").await?,
            dinos: loader.images("elements/dino_skin", &DINOS).await?,
            jumping_dinos: loader.images("elements/dino_jump", &DINOS).await?,
            bullets: loader.images("elements/bullet_skin", &BULLETS).await?,
        })
    }
}

type Download = Pin<Box<dyn Future<Output = Result<Vec<u8>, macroquad::Error>>>>;

/// The contents of the files, and how much of the work is done.
struct Loader {
    files: HashMap<String, Vec<u8>>,
    total: usize,
    last_frame: f64,
}

impl Loader {
    /// Downloads all files at the same time, which matters a lot in a browser.
    async fn download() -> Result<Self, String> {
        let mut waiting: Vec<(String, Download)> = Vec::new();
        for file in all_files() {
            let path = asset_path(&file);
            waiting.push((file, Box::pin(async move { load_file(&path).await })));
        }

        let mut loader = Self { files: HashMap::new(), total: waiting.len(), last_frame: date::now() };
        while !waiting.is_empty() {
            let mut still_waiting = Vec::new();
            for (file, mut download) in waiting {
                match download.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                    Poll::Ready(Ok(bytes)) => drop(loader.files.insert(file, bytes)),
                    Poll::Ready(Err(error)) => return Err(format!("Can not load {file}: {error}")),
                    Poll::Pending => still_waiting.push((file, download)),
                }
            }
            waiting = still_waiting;
            loader.show_progress().await;
        }
        Ok(loader)
    }

    /// Downloading is the first half of the bar, and decoding the second one.
    async fn show_progress(&mut self) {
        const BAR: Rect = Rect::new(-150.0, 0.0, 300.0, 14.0);
        const PINK: Color = Color::new(1.0, 0.17, 0.5, 1.0);

        let downloaded = self.files.len() as f32 / self.total as f32;
        let bar = BAR.offset(vec2(screen_width() / 2.0, screen_height() / 2.0));
        clear_background(BLACK);
        draw_text("Loading...", bar.x, bar.y - 14.0, 32.0, WHITE);
        draw_rectangle(bar.x, bar.y, bar.w * downloaded, bar.h, PINK);
        draw_rectangle_lines(bar.x - 4.0, bar.y - 4.0, bar.w + 8.0, bar.h + 8.0, 3.0, PINK);
        next_frame().await;
        self.last_frame = date::now();
    }

    /// Lets the window breathe while decoding.
    async fn breathe(&mut self) {
        if date::now() - self.last_frame > 0.1 {
            next_frame().await;
            self.last_frame = date::now();
        }
    }

    fn bytes(&self, file: &str) -> Result<&[u8], String> {
        self.files.get(file).map(Vec::as_slice).ok_or_else(|| format!("{file} is not in the list of files"))
    }

    async fn sound(&mut self, name: &str) -> Result<Sound, String> {
        self.breathe().await;
        let path = sound_path(name);
        let sound = load_sound_from_bytes(self.bytes(&path)?).await;
        sound.map_err(|error| format!("Can not read {path}: {error}"))
    }

    async fn image(&mut self, name: &str) -> Result<Texture2D, String> {
        self.breathe().await;
        let path = image_path(name);
        let image = Image::from_file_with_format(self.bytes(&path)?, Some(ImageFormat::Png))
            .map_err(|error| format!("Can not read {path}: {error}"))?;
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Linear);
        Ok(texture)
    }

    async fn images(&mut self, folder: &str, names: &[&str]) -> Result<Vec<Texture2D>, String> {
        let mut textures = Vec::new();
        for name in names {
            textures.push(self.image(&format!("{folder}/{name}")).await?);
        }
        Ok(textures)
    }
}
