//! Where the game finds its files, and where it keeps the player's progress.

/// Progress that survives closing the game.
#[derive(Clone, Copy)]
pub enum Slot {
    HighScore,
    Memories,
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use std::path::PathBuf;
    use std::{env, fs};

    use super::Slot;

    /// The folder holding images/, sound/ and font/. It is searched for around the working
    /// directory and the executable, so the game starts from a terminal or a double click alike.
    fn game_folder() -> PathBuf {
        let executable = env::current_exe().ok();
        let starts = env::current_dir().ok().into_iter().chain(executable);
        starts
            .flat_map(|start| start.ancestors().map(PathBuf::from).collect::<Vec<_>>())
            .find(|folder| folder.join("font/pixel_font.ttf").is_file())
            .unwrap_or_default()
    }

    /// The same files as the C++ version, so progress carries over.
    fn file(slot: Slot) -> PathBuf {
        game_folder().join(match slot {
            Slot::HighScore => "high_score.txt",
            Slot::Memories => "memories.txt",
        })
    }

    pub fn asset_path(relative: &str) -> String {
        game_folder().join(relative).to_string_lossy().into_owned()
    }

    pub fn load(slot: Slot) -> u32 {
        fs::read_to_string(file(slot)).ok().and_then(|text| text.trim().parse().ok()).unwrap_or(0)
    }

    pub fn save(slot: Slot, value: u32) {
        if let Err(error) = fs::write(file(slot), value.to_string()) {
            eprintln!("Can not save progress: {error}");
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::Slot;

    // Implemented in web/index.html with the local storage of the browser.
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn dino_load(slot: u32) -> u32;
        fn dino_save(slot: u32, value: u32);
    }

    /// Lets the page check that it goes with this version of the game.
    #[no_mangle]
    pub extern "C" fn dino_storage_crate_version() -> u32 {
        1
    }

    pub fn asset_path(relative: &str) -> String {
        relative.to_owned()
    }

    pub fn load(slot: Slot) -> u32 {
        // SAFETY: both functions only exchange plain numbers with the page.
        unsafe { dino_load(slot as u32) }
    }

    pub fn save(slot: Slot, value: u32) {
        // SAFETY: see `load`.
        unsafe { dino_save(slot as u32, value) }
    }
}

pub use platform::{asset_path, load, save};
