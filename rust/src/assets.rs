//! Every image, sound and font of the game.

use macroquad::audio::{load_sound, Sound};
use macroquad::prelude::*;

use crate::storage::asset_path;

pub const SKINS: usize = 4;
pub const HELP_PAGES: usize = 4;
pub const BACKGROUND_LAYERS: usize = 9;

pub struct Assets {
    pub font: Font,

    pub game_music: Sound,
    pub menu_music: Sound,
    pub click: Sound,
    pub jump: Sound,
    pub lose: Sound,
    pub shoot: Sound,
    pub buff: Sound,

    pub menu: Texture2D,
    pub menu_shade: Texture2D,
    pub labtube: Texture2D,
    pub vine: Texture2D,
    pub name: Texture2D,
    pub slider: Texture2D,
    pub knob: Texture2D,
    pub help: Vec<Texture2D>,
    /// First the closed tubes, then one image per open tube.
    pub skin_selector: Vec<Texture2D>,

    pub play_button: Texture2D,
    pub help_button: Texture2D,
    pub quit_button: Texture2D,
    pub again_button: Texture2D,
    pub ok_button: Texture2D,
    pub close_button: Texture2D,
    pub setting_button: Texture2D,
    pub menu_button: Texture2D,
    pub sound_on_button: Texture2D,
    pub sound_off_button: Texture2D,
    pub pause_button: Texture2D,
    pub continue_button: Texture2D,
    pub back_button: Texture2D,

    pub background: Vec<Texture2D>,
    pub background_shade: Texture2D,
    pub ground: Texture2D,
    pub poison: Texture2D,
    pub robot: Texture2D,
    pub power_up: Texture2D,
    pub key: Texture2D,
    pub heart: Texture2D,
    pub game_over: Texture2D,
    pub dinos: Vec<Texture2D>,
    pub bullets: Vec<Texture2D>,
}

impl Assets {
    pub async fn load() -> Result<Self, String> {
        const DINOS: [&str; SKINS] = ["default_dino", "pink_dino", "blue_dino", "arcane_dino"];
        const BULLETS: [&str; SKINS] = ["dino tim", "dino hong", "dino xanh bien", "green_dino_bullet"];

        let skin_selector = ["all_closed", "1_open", "2_open", "3_open", "4_open"];

        Ok(Self {
            font: load_ttf_font(&asset_path("font/pixel_font.ttf"))
                .await
                .map_err(|error| format!("Can not load the font: {error}"))?,

            game_music: sound("loop.ogg").await?,
            menu_music: sound("menu_audio.ogg").await?,
            click: sound("mouse_click.wav").await?,
            jump: sound("jump_sound.wav").await?,
            lose: sound("lose_sound.wav").await?,
            shoot: sound("shooting_sound.ogg").await?,
            buff: sound("buff_sound.ogg").await?,

            menu: image("menu/bgg").await?,
            menu_shade: image("menu/trans").await?,
            labtube: image("menu/labtube").await?,
            vine: image("menu/leo").await?,
            name: image("menu/name").await?,
            slider: image("button/slider").await?,
            knob: image("button/knob").await?,
            help: images((1..=HELP_PAGES).map(|page| format!("menu/help/{page}"))).await?,
            skin_selector: images(skin_selector.map(|name| format!("skin_selector/{name}"))).await?,

            play_button: image("button/play").await?,
            help_button: image("button/help").await?,
            quit_button: image("button/quit").await?,
            again_button: image("button/again").await?,
            ok_button: image("button/ok_button").await?,
            close_button: image("button/close").await?,
            setting_button: image("button/setting").await?,
            menu_button: image("button/menu").await?,
            sound_on_button: image("button/sound_on").await?,
            sound_off_button: image("button/sound_off").await?,
            pause_button: image("button/pause").await?,
            continue_button: image("button/continue").await?,
            back_button: image("button/back").await?,

            background: images((1..=BACKGROUND_LAYERS).map(|layer| format!("elements/background/{layer}")))
                .await?,
            background_shade: image("elements/background/trans").await?,
            ground: image("elements/ground").await?,
            poison: image("elements/poison").await?,
            robot: image("elements/robot").await?,
            power_up: image("elements/buff").await?,
            key: image("elements/key").await?,
            heart: image("elements/heart").await?,
            game_over: image("elements/endgame").await?,
            dinos: images(DINOS.map(|name| format!("elements/dino_skin/{name}"))).await?,
            bullets: images(BULLETS.map(|name| format!("elements/bullet_skin/{name}"))).await?,
        })
    }
}

async fn sound(name: &str) -> Result<Sound, String> {
    let path = asset_path(&format!("sound/{name}"));
    load_sound(&path).await.map_err(|error| format!("Can not load {path}: {error}"))
}

async fn image(name: &str) -> Result<Texture2D, String> {
    let path = asset_path(&format!("images/{name}.png"));
    let texture = load_texture(&path).await.map_err(|error| format!("Can not load {path}: {error}"))?;
    texture.set_filter(FilterMode::Linear);
    Ok(texture)
}

async fn images(names: impl IntoIterator<Item = String>) -> Result<Vec<Texture2D>, String> {
    let mut textures = Vec::new();
    for name in names {
        textures.push(image(&name).await?);
    }
    Ok(textures)
}
