# Dino_Odyssey

This is my first game project, developed using SDL2 and C++, then rewritten in [Rust](#rust-version). It is an endless runner game based on the Google Chrome Dinosaur game, enhanced with additional features and mechanics to expand the gameplay experience.

## Overview
The game involves a player character running continuously across platforms, avoiding obstacles, and collecting power-ups. The objective is to achieve the highest score possible while the difficulty increases over time. It incorporates elements such as multiple ground levels, shooting mechanics, and customizable skins.
https://www.youtube.com/watch?v=RNzA3VogItw

[![DINO_ODYSSEY](https://img.youtube.com/vi/RNzA3VogItw/0.jpg)](https://www.youtube.com/watch?v=RNzA3VogItw)

## Authors
- **Fully developed by** [me](https://github.com/maaL6)
- **Visual assets and concept designed by** [@ic.bq_002](https://www.instagram.com/ic.bq_002/)

### Key Features
- **Endless Gameplay**: Continuous running with procedurally generated platforms and obstacles.
- **Power-Ups**: Collectible "Buffs" enable shooting to destroy obstacles.
- **Story**: Golden keys float above the road. Each one brings back a lost memory of Dino, and the menu button in the main menu shows the memories recovered so far.
- **Dual Ground Levels**: Platforms switch between two heights for varied navigation.
- **Progressive Difficulty**: The game speeds up during the first two minutes, and harder groups of obstacles join in.
- **Parallax Scrolling**: Multi-layered backgrounds for a depth effect.
- **Character Skins**: Multiple selectable skins, each with its own bullet, available via a skin selector.

## Gameplay Mechanics
- **Controls**:
  - `Space`: Jump to avoid obstacles or gaps.
  - `M`: Shoot bullets when power-ups are active.
  - `P`, `Esc` or the pause button: Pause and continue. While paused, the menu button goes back to the main menu.
- **Obstacles**:
  - Poison bottles and robots cost one heart on collision, followed by a short moment of invincibility.
  - Robots can be shot, poison can only be jumped. Robots flying high pass over a player who stays on the ground.
  - Falling off platforms results in game over.
- **Scoring**: Points accumulate with the distance, each robot destroyed adds 50 and each key 100; high scores are saved to `high_score.txt`.
- **Health**: Player starts with 3 hearts; depletion ends the game.
- **Power-Ups**: Collecting buffs grants bullets to clear obstacles.
- **Keys**: Taken with a jump. The recovered memories are saved to `memories.txt`; delete the file to start the story again.

## Code Structure
- **Rules** (`src/World`): Everything that decides what happens in the game: movement, jumping, collisions, score, difficulty and level generation. It does not use SDL, and it always runs at 60 ticks per second, so the game plays the same on every display. Tested by `tests/world_test.cpp`.
- **Screens** (`src/App`): The window, and one function per screen (menu, help, skin selector, memories, game, game over). Each one returns the screen to show next.
- **Resources** (`src/Assets`, `src/LTexture`): Load the images, sounds and font, and free them.
- **Story** (`src/Story.cpp`): The text of the memories. Edit, add or remove entries there (up to 7 lines each); nothing else needs to change.
- **Helpers** (`src/Button`, `src/Game_Utils`, `src/Game_Base`): Clickable buttons, high score file, shared constants.

- **Assets**:
  - **Images**: Backgrounds, buttons, skins, obstacles, power-ups (`images/` directory).
  - **Sounds**: Music and sound effects (jump, shoot, lose) in `sound/`.
  - **Fonts**: Pixel font for score display (`font/pixel_font.ttf`).

## How To Open/Play
The game needs SDL2, SDL2_image, SDL2_mixer and SDL2_ttf.

**macOS**
```sh
brew install cmake sdl2 sdl2_image sdl2_mixer sdl2_ttf
cmake -B build && cmake --build build
./build/DinoOdyssey
```

**Linux** (Debian, Ubuntu)
```sh
sudo apt install build-essential cmake libsdl2-dev libsdl2-image-dev libsdl2-mixer-dev libsdl2-ttf-dev
cmake -B build && cmake --build build
./build/DinoOdyssey
```

**Windows (Code::Blocks)**
1. Download the MinGW development packages of the four SDL2 libraries, and merge their `x86_64-w64-mingw32` folders into one at the root of this repo.
2. Open `src/DinoOdyssey.cbp` and build.
3. Copy the `.dll` files from `x86_64-w64-mingw32/bin` next to the `.exe`.

**Tests** for the rules of the game, which do not need SDL to run: `./build/world_test`

An older version for Windows can be downloaded from [Google Drive](https://drive.google.com/file/d/1qtKCvi1Qj0xWXW7wgQJk9Zg3ObisgMVH/view?usp=drive_link).

## Rust Version
The `rust/` folder holds the same game written in Rust with [macroquad](https://macroquad.rs). It shares the images, sounds, font and saved progress of the C++ version, and adds a resizable window and a version for web browsers.

**Play** (install Rust from [rustup.rs](https://rustup.rs) first)
```sh
cd rust
cargo run --release
```
Linux also needs `sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.

**Tests**: `cargo test`

**Web browsers**
```sh
rustup target add wasm32-unknown-unknown
./build-web.sh
python3 -m http.server --directory dist
```
Then open http://localhost:8000. The `dist` folder can be uploaded as it is to any static host. Progress is kept in the browser.

**Code**
- `src/world.rs`: the rules, without any drawing, tested by `tests/world.rs`.
- `src/story.rs`: the text of the memories (up to 8 lines each).
- `src/app.rs`: the screens. `view.rs`, `button.rs` and `audio.rs` help them draw, click and play sounds.
- `src/assets.rs`: loads the images, sounds and font.
- `src/storage.rs`: finds the game files and saves the progress.

The two versions do not share code: a change to the rules or to the story has to be made in both.

## References
This project was built with guidance and inspiration from the following resources:
- **LazyFoo**: Tutorials on SDL2 programming (http://lazyfoo.net/tutorials/SDL/).
- **LTNC VNU**: Programming resources and examples (https://sites.google.com/site/ltncvnu/).
- **Dino in Zungle**: Open-source project by thai-nm (https://github.com/thai-nm/dino-in-zungle).


---
#### Explore the code and enjoy the game.
