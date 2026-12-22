# Dino_Odyssey

This is my first game project, developed using SDL2 and C++, then rewritten and extended in Rust. It is an endless runner game based on the Google Chrome Dinosaur game, enhanced with additional features and mechanics to expand the gameplay experience.

![Dino Odyssey](rust/packaging/cover.png)

## Overview
The game involves a player character running continuously across platforms, avoiding obstacles, and collecting power-ups. The objective is to achieve the highest score possible while the difficulty increases over time, and to bring back the lost memories of Dino.

The first version, in C++:
https://www.youtube.com/watch?v=RNzA3VogItw

[![DINO_ODYSSEY](https://img.youtube.com/vi/RNzA3VogItw/0.jpg)](https://www.youtube.com/watch?v=RNzA3VogItw)

## Authors
- **Fully developed by** [me](https://github.com/maaL6)
- **Visual assets and concept designed by** [@ic.bq_002](https://www.instagram.com/ic.bq_002/)
- The pictures added by the Rust version (zones, their obstacles, power-ups, the Warden, jump and slide poses, ending, a few buttons) are drawn by `tools/draw_assets.py`, in the style of the original ones.

### Key Features
- **Four zones**: The Ruined City, the Greenhouse, the Frozen Vault and the Reactor follow one another every 75 seconds. Each has its own background, weather and obstacles, and changes the ground itself: mushrooms that throw Dino into the air, thin ice, hot air to ride.
- **Endless Gameplay**: Procedurally generated platforms and obstacles on two ground levels. The game speeds up for five minutes, and a test checks that every level can be dodged.
- **The Warden**: A giant machine ends each lap of the four zones. Dodge its shots, and shoot back.
- **Roar**: Close calls, machines shot and amber make Dino's voice stronger. Once it is ready, a roar sweeps the whole road.
- **Two ways**: The road sometimes splits. The upper way is harder and richer, the lower one is quiet.
- **Combos**: Close calls and machines shot in a row multiply their points, up to five times.
- **Story**: Each run hides one golden key, and each key brings back a memory. The last one leads to the ending.
- **Daily level**: The same level for everybody, a new one every day, without the powers of the skins.
- **Character Skins**: Three more dinos, each with its own bullet and a small power, unlocked by missions.
- **Everywhere**: macOS, Windows, Linux, web browsers and touch screens.

## Gameplay Mechanics
- **Controls**:

| | Keyboard | Touch screen |
|---|---|---|
| Jump, higher when held | `Space`, `Up` or `W` | Anywhere else |
| Slide, or fall faster in the air | `Down` or `S` | Bottom left, or swipe down |
| Shoot | `M` or `X` | Bottom right |
| Roar, once the bar is full | `N` or `C` | Right side, above the shooting button |
| Pause | `P` or `Esc` | Pause button |

- **Obstacles**: They cost one heart, followed by a short moment of invincibility. Three hits or a fall end the run.
  - Poison bottles: a short jump is enough.
  - Robots and drones: machines can be shot. Those flying high pass over a player who stays on the ground.
  - Hanging wires: slide under them.
  - Flowers (Greenhouse): too tall for a short jump.
  - Crystals (Frozen Vault): they fall on the road ahead.
- **Ground**:
  - Mushrooms (Greenhouse) throw Dino over a long row of bottles.
  - Thin ice (Frozen Vault) breaks a moment after the first step: jump in time.
  - Hot air (Reactor) carries Dino over wide gaps: hold jump to rise, let go to sink.
- **The Warden** comes after five minutes, for 40 seconds. One of its cannons lights up before each shot: jump over the low ones, slide under the high ones. It has 12 points of health, 4 more on each lap; a bullet takes 1, a roar 4. Beating it gives 1000 points, a heart, a full voice, and a road covered with amber until the end of the time it had left.
- **Scoring**: Points accumulate with the distance. Each machine destroyed adds 50, each close call 10, multiplied by the combo, each key 100 and each piece of amber 5.
- **Power-Ups**: Green potions give three shots. Shields take the next hit. Clocks slow time down for a few seconds. Hearts, which are rare, heal one wound.
- **Skins**: Violet starts with its voice half ready, Rose gets one more shot from each potion, Azure falls slowly while jump is held, and Arcane attracts the things around it.
- **Accessibility**: The star button of the main menu turns off flashes and shaking.

## How To Open/Play
**From the sources**: install Rust from [rustup.rs](https://rustup.rs), then
```sh
cd rust
cargo run --release
```
Linux also needs `sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.

**In a browser**
```sh
cd rust
rustup target add wasm32-unknown-unknown
./build-web.sh
python3 -m http.server --directory dist
```
Then open http://localhost:8000.

**Saved progress** is in `save.txt`, in the `DinoOdyssey` folder of `~/Library/Application Support` (macOS), `%APPDATA%` (Windows) or `~/.local/share` (Linux), and in the storage of the browser for the web version. Delete it to start again, together with `high_score.txt` and `memories.txt` if you played the C++ version.

## Code Structure
Everything is in `rust/`:
- **Rules**, without any drawing, tested by `cargo test`:
  - `src/world.rs`: movement, collisions, power-ups, score and zones.
  - `src/world/level.rs`: the generation of the levels. The numbers to change the difficulty are at the top.
  - `src/world/boss.rs`: the Warden.
  - `src/progress.rs`: what is kept between runs, missions, daily level.
  - `src/story.rs`: the text of the memories and of the ending. Edit it freely.
  - `src/files.rs`: the list of files the game loads.
  - `tests/common/mod.rs`: an automatic player that jumps, hops and slides. The tests use it to check that every level leaves a human enough time to react.
- **Screens**: `src/app.rs` (menus) and `src/game.rs` (a run and its results), with `scene.rs` and `effects.rs` to draw, `input.rs`, `button.rs`, `audio.rs`, `view.rs`, `assets.rs` and `storage.rs`.
- **Tools**: `tools/pack.rs` copies the files players need, and makes the images smaller for the web. `../tools/draw_assets.py` and `../tools/make_sounds.py` make the pictures and sounds added by this version.

## Publishing
- **GitHub**: push a tag such as `v2.0.0`. The *Release* workflow builds the packages for macOS, Windows and Linux, and puts the web version on GitHub Pages (once, choose *Settings > Pages > Source: GitHub Actions*, and allow the tags `v*` in *Settings > Environments > github-pages*).
- **itch.io**: create an HTML project, upload `dino-odyssey-web.zip` from the release, tick *This file will be played in the browser*, and set the size to 800x500 with the fullscreen button. `rust/packaging/cover.png` has the size asked for the cover.
- `rust/packaging/package.sh macos` (or `windows`, `linux`) makes the package of the current system. Packages are not signed: macOS and Windows show a warning the first time.

## The Original C++ Version
The files in `src/`, `tests/` and `CMakeLists.txt` are the first version of the game, kept as it was before the zones. It shares the original images and sounds, and no longer changes. It needs SDL2, SDL2_image, SDL2_mixer and SDL2_ttf.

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

## References
This project was built with guidance and inspiration from the following resources:
- **LazyFoo**: Tutorials on SDL2 programming (http://lazyfoo.net/tutorials/SDL/).
- **LTNC VNU**: Programming resources and examples (https://sites.google.com/site/ltncvnu/).
- **Dino in Zungle**: Open-source project by thai-nm (https://github.com/thai-nm/dino-in-zungle).


---
#### Explore the code and enjoy the game.
