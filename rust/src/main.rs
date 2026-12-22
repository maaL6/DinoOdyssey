mod app;
mod assets;
mod audio;
mod button;
mod storage;
mod view;

use macroquad::prelude::*;

fn window() -> Conf {
    Conf {
        window_title: "Dino Odyssey".to_owned(),
        window_width: view::WIDTH as i32,
        window_height: view::HEIGHT as i32,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    clear_background(BLACK);
    draw_text("Loading...", 20.0, 40.0, 32.0, WHITE);
    next_frame().await;

    match assets::Assets::load().await {
        Ok(assets) => app::App::new(assets).run().await,
        Err(message) => show_error(&message).await,
    }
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
