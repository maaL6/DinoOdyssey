//! Every image, sound and font of the game.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use dino_odyssey::files::*;
use dino_odyssey::world::PowerUpKind;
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
    pub slide: Sound,
    pub roar: Sound,
    pub shield_up: Sound,
    pub shield_break: Sound,
    pub slow_down: Sound,
    pub amber_taken: Sound,
    pub bounce: Sound,
    pub crack: Sound,
    pub alarm: Sound,
    pub plasma_shot: Sound,
    pub boss_hit: Sound,
    pub victory: Sound,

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
    pub touch_slide: Texture2D,
    pub touch_roar: Texture2D,
    pub roar_icon: Texture2D,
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
    pub wire: Texture2D,
    pub plasma: Texture2D,
    pub boss: Texture2D,
    pub mushroom: Texture2D,
    pub ice: Texture2D,
    pub hot_air: Texture2D,
    pub potion: Texture2D,
    pub shield: Texture2D,
    pub clock: Texture2D,
    pub life: Texture2D,
    pub amber: Texture2D,
    pub bubble: Texture2D,
    pub wave: Texture2D,
    pub key: Texture2D,
    pub heart: Texture2D,
    pub spark: Texture2D,
    pub game_over: Texture2D,
    pub ending: Texture2D,
    pub dinos: Vec<Texture2D>,
    pub jumping_dinos: Vec<Texture2D>,
    pub sliding_dinos: Vec<Texture2D>,
    pub bullets: Vec<Texture2D>,
}

impl Assets {
    pub fn power_up(&self, kind: PowerUpKind) -> &Texture2D {
        match kind {
            PowerUpKind::Potion => &self.potion,
            PowerUpKind::Shield => &self.shield,
            PowerUpKind::Clock => &self.clock,
            PowerUpKind::Heart => &self.life,
            PowerUpKind::Amber => &self.amber,
        }
    }

    pub async fn load() -> Result<Self, String> {
        let mut loader = Loader::start().await?;
        let font = load_ttf_font_from_bytes(loader.bytes(FONT)?)
            .map_err(|error| format!("Can not read the font: {error}"))?;

        Ok(Self {
            font,

            game_music: loader.sound("loop.ogg")?,
            menu_music: loader.sound("menu_audio.ogg")?,
            click: loader.sound("mouse_click.ogg")?,
            jump: loader.sound("jump_sound.wav")?,
            lose: loader.sound("lose_sound.wav")?,
            shoot: loader.sound("shooting_sound.ogg")?,
            buff: loader.sound("buff_sound.ogg")?,
            explosion: loader.sound("explosion.ogg")?,
            near_miss: loader.sound("near_miss.ogg")?,
            zone: loader.sound("zone.ogg")?,
            unlock: loader.sound("unlock.ogg")?,
            slide: loader.sound("slide.ogg")?,
            roar: loader.sound("roar.ogg")?,
            shield_up: loader.sound("shield.ogg")?,
            shield_break: loader.sound("shield_break.ogg")?,
            slow_down: loader.sound("clock.ogg")?,
            amber_taken: loader.sound("amber.ogg")?,
            bounce: loader.sound("bounce.ogg")?,
            crack: loader.sound("crack.ogg")?,
            alarm: loader.sound("alarm.ogg")?,
            plasma_shot: loader.sound("plasma.ogg")?,
            boss_hit: loader.sound("boss_hit.ogg")?,
            victory: loader.sound("victory.ogg")?,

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
            touch_slide: loader.image("button/touch_slide").await?,
            touch_roar: loader.image("button/touch_roar").await?,
            roar_icon: loader.image("button/roar").await?,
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
            wire: loader.image("elements/wire").await?,
            plasma: loader.image("elements/plasma").await?,
            boss: loader.image("elements/boss").await?,
            mushroom: loader.image("elements/mushroom").await?,
            ice: loader.image("elements/ice").await?,
            hot_air: loader.image("elements/hot_air").await?,
            potion: loader.image("elements/buff").await?,
            shield: loader.image("elements/shield").await?,
            clock: loader.image("elements/clock").await?,
            life: loader.image("elements/life").await?,
            amber: loader.image("elements/amber").await?,
            bubble: loader.image("elements/bubble").await?,
            wave: loader.image("elements/wave").await?,
            key: loader.image("elements/key").await?,
            heart: loader.image("elements/heart").await?,
            spark: loader.image("elements/spark").await?,
            game_over: loader.image("elements/endgame").await?,
            ending: loader.image("elements/ending").await?,
            dinos: loader.images("elements/dino_skin", &DINOS).await?,
            jumping_dinos: loader.images("elements/dino_jump", &DINOS).await?,
            sliding_dinos: loader.images("elements/dino_slide", &DINOS).await?,
            bullets: loader.images("elements/bullet_skin", &BULLETS).await?,
        })
    }
}

type Work<'a, T> = Pin<Box<dyn Future<Output = Result<T, macroquad::Error>> + 'a>>;

/// Shows how much of the work is done.
struct LoadingBar {
    done: usize,
    total: usize,
    last_frame: f64,
}

impl LoadingBar {
    async fn show(&mut self) {
        const BAR: Rect = Rect::new(-150.0, 0.0, 300.0, 14.0);
        const PINK: Color = Color::new(1.0, 0.17, 0.5, 1.0);

        let bar = BAR.offset(vec2(screen_width() / 2.0, screen_height() / 2.0));
        clear_background(BLACK);
        draw_text("Loading...", bar.x, bar.y - 14.0, 32.0, WHITE);
        draw_rectangle(bar.x, bar.y, bar.w * self.done as f32 / self.total as f32, bar.h, PINK);
        draw_rectangle_lines(bar.x - 4.0, bar.y - 4.0, bar.w + 8.0, bar.h + 8.0, 3.0, PINK);
        next_frame().await;
        self.last_frame = date::now();
    }

    /// One more thing is done. Lets the window breathe from time to time.
    async fn advance(&mut self) {
        self.done += 1;
        if date::now() - self.last_frame > 0.1 {
            self.show().await;
        }
    }

    /// Does everything at the same time, which matters a lot in a browser.
    async fn wait_for<T>(
        &mut self,
        mut waiting: Vec<(String, Work<'_, T>)>,
    ) -> Result<HashMap<String, T>, String> {
        let mut results = HashMap::new();
        while !waiting.is_empty() {
            let mut still_waiting = Vec::new();
            for (file, mut work) in waiting {
                match work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                    Poll::Ready(Ok(result)) => {
                        results.insert(file, result);
                        self.done += 1;
                    }
                    Poll::Ready(Err(error)) => return Err(format!("Can not load {file}: {error}")),
                    Poll::Pending => still_waiting.push((file, work)),
                }
            }
            waiting = still_waiting;
            self.show().await;
        }
        Ok(results)
    }
}

struct Loader {
    files: HashMap<String, Vec<u8>>,
    sounds: HashMap<String, Sound>,
    bar: LoadingBar,
}

impl Loader {
    /// Downloads all files and decodes the sounds.
    async fn start() -> Result<Self, String> {
        let names = all_files();
        // Every file is downloaded, then decoded.
        let mut bar = LoadingBar { done: 0, total: 2 * names.len(), last_frame: date::now() };
        let download = |file: String| -> (String, Work<Vec<u8>>) {
            let path = asset_path(&file);
            (file, Box::pin(async move { load_file(&path).await }))
        };
        let files = bar.wait_for(names.into_iter().map(download).collect()).await?;

        let mut decoding: Vec<(String, Work<Sound>)> = Vec::new();
        for file in SOUNDS.iter().map(|name| sound_path(name)) {
            if let Some(bytes) = files.get(&file) {
                decoding.push((file, Box::pin(load_sound_from_bytes(bytes))));
            }
        }
        let sounds = bar.wait_for(decoding).await?;
        Ok(Self { files, sounds, bar })
    }

    fn bytes(&self, file: &str) -> Result<&[u8], String> {
        self.files.get(file).map(Vec::as_slice).ok_or_else(|| format!("{file} is not in the list of files"))
    }

    fn sound(&self, name: &str) -> Result<Sound, String> {
        self.sounds
            .get(&sound_path(name))
            .cloned()
            .ok_or_else(|| format!("{name} is not in the list of sounds"))
    }

    async fn image(&mut self, name: &str) -> Result<Texture2D, String> {
        let path = image_path(name);
        let image = Image::from_file_with_format(self.bytes(&path)?, Some(ImageFormat::Png))
            .map_err(|error| format!("Can not read {path}: {error}"))?;
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Linear);
        self.bar.advance().await;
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
