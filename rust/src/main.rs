// No terminal window next to the game on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod audio;
mod button;
mod effects;
mod game;
mod input;
mod scene;
mod storage;
mod view;

use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;

fn window() -> Conf {
    Conf {
        window_title: "Dino Odyssey".to_owned(),
        window_width: view::WIDTH as i32,
        window_height: view::HEIGHT as i32,
        high_dpi: true,
        icon: Some(Icon {
            small: *include_bytes!("../packaging/icon16.rgba"),
            medium: *include_bytes!("../packaging/icon32.rgba"),
            big: *include_bytes!("../packaging/icon64.rgba"),
        }),
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    if let Err(message) = start().await {
        show_error(&message).await;
    }
}

async fn start() -> Result<(), String> {
    let assets = assets::Assets::load().await?;
    let scene = scene::Scene::new()?;
    app::App::new(assets, scene).run().await;
    Ok(())
}

/// Keeps the message on screen until the window is closed.
async fn show_error(message: &str) {
    error!("{}", message);
    loop {
        clear_background(BLACK);
        draw_text(message, 20.0, 40.0, 24.0, WHITE);
        next_frame().await;
    }
}
