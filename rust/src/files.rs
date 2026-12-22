//! The names of the files the game loads. Paths are relative to the root of the project.

use crate::progress::SKINS;
use crate::world::ZONES;

pub const LAYERS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
pub const DINOS: [&str; SKINS] = ["default_dino", "pink_dino", "blue_dino", "arcane_dino"];
pub const BULLETS: [&str; SKINS] = ["dino tim", "dino hong", "dino xanh bien", "green_dino_bullet"];
pub const TUBES: [&str; SKINS + 1] = ["all_closed", "1_open", "2_open", "3_open", "4_open"];
/// The city, the first zone, has the original layer instead.
pub const ZONE_BACKGROUNDS: [&str; ZONES - 1] = ["greenhouse", "frozen", "reactor"];

pub const SOUNDS: [&str; 23] = [
    "loop.ogg",
    "menu_audio.ogg",
    "mouse_click.ogg",
    "jump_sound.wav",
    "lose_sound.wav",
    "shooting_sound.ogg",
    "buff_sound.ogg",
    "explosion.ogg",
    "near_miss.ogg",
    "zone.ogg",
    "unlock.ogg",
    "slide.ogg",
    "roar.ogg",
    "shield.ogg",
    "shield_break.ogg",
    "clock.ogg",
    "amber.ogg",
    "bounce.ogg",
    "crack.ogg",
    "alarm.ogg",
    "plasma.ogg",
    "boss_hit.ogg",
    "victory.ogg",
];

const IMAGES: [&str; 56] = [
    "menu/bgg",
    "menu/trans",
    "menu/labtube",
    "menu/leo",
    "menu/name",
    "menu/help/1",
    "menu/help/frame",
    "button/slider",
    "button/knob",
    "button/play",
    "button/daily",
    "button/help",
    "button/quit",
    "button/again",
    "button/ok_button",
    "button/close",
    "button/setting",
    "button/menu",
    "button/sound_on",
    "button/sound_off",
    "button/effects_on",
    "button/effects_off",
    "button/pause",
    "button/continue",
    "button/back",
    "button/touch_jump",
    "button/touch_shoot",
    "button/touch_slide",
    "button/touch_roar",
    "button/roar",
    "button/lock",
    "elements/background/trans",
    "elements/ground",
    "elements/poison",
    "elements/robot",
    "elements/plant",
    "elements/crystal",
    "elements/drone",
    "elements/wire",
    "elements/plasma",
    "elements/boss",
    "elements/mushroom",
    "elements/ice",
    "elements/hot_air",
    "elements/shield",
    "elements/clock",
    "elements/life",
    "elements/amber",
    "elements/bubble",
    "elements/wave",
    "elements/buff",
    "elements/key",
    "elements/heart",
    "elements/spark",
    "elements/endgame",
    "elements/ending",
];

/// Images that come in series: the folder, then the names.
const SERIES: [(&str, &[&str]); 7] = [
    ("elements/background", &LAYERS),
    ("elements/background", &ZONE_BACKGROUNDS),
    ("skin_selector", &TUBES),
    ("elements/dino_skin", &DINOS),
    ("elements/dino_jump", &DINOS),
    ("elements/dino_slide", &DINOS),
    ("elements/bullet_skin", &BULLETS),
];

pub const FONT: &str = "font/pixel_font.ttf";

pub fn sound_path(name: &str) -> String {
    format!("sound/{name}")
}

pub fn image_path(name: &str) -> String {
    format!("images/{name}.png")
}

/// Every file the game needs. The packages for players contain exactly these.
pub fn all_files() -> Vec<String> {
    let single = IMAGES.iter().map(|name| image_path(name));
    let series = SERIES
        .iter()
        .flat_map(|(folder, names)| names.iter().map(move |name| image_path(&format!("{folder}/{name}"))));
    let sounds = SOUNDS.iter().map(|name| sound_path(name));
    std::iter::once(FONT.to_owned()).chain(sounds).chain(single).chain(series).collect()
}
