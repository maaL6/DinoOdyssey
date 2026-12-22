//! Where the game finds its files, and where it keeps the progress of the player.

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use std::path::PathBuf;
    use std::{env, fs};

    /// The folder holding images/, sound/ and font/. It is searched for around the working
    /// directory and the executable, so the game starts from a terminal or a double click alike.
    fn game_folder() -> PathBuf {
        let executable = env::current_exe().ok();
        let starts = env::current_dir().ok().into_iter().chain(executable);
        starts
            .flat_map(|start| start.ancestors().map(PathBuf::from).collect::<Vec<_>>())
            .flat_map(|folder| [folder.join("Resources"), folder]) // the first one is for macOS
            .find(|folder| folder.join("font/pixel_font.ttf").is_file())
            .unwrap_or_default()
    }

    pub fn asset_path(relative: &str) -> String {
        game_folder().join(relative).to_string_lossy().into_owned()
    }

    /// The folder where programs keep their data, or the folder of the game if there is none.
    fn save_file() -> PathBuf {
        let variable = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
        let folder = if cfg!(target_os = "windows") {
            variable("APPDATA")
        } else if cfg!(target_os = "macos") {
            variable("HOME").map(|home| home.join("Library/Application Support"))
        } else {
            variable("XDG_DATA_HOME").or_else(|| variable("HOME").map(|home| home.join(".local/share")))
        };
        folder.map_or_else(game_folder, |folder| folder.join("DinoOdyssey")).join("save.txt")
    }

    pub fn load() -> String {
        fs::read_to_string(save_file()).unwrap_or_else(|_| from_older_version())
    }

    /// The C++ version keeps two numbers in the folder of the game.
    fn from_older_version() -> String {
        let read = |name| fs::read_to_string(game_folder().join(name)).unwrap_or_default();
        format!("high_score={}\nmemories={}\n", read("high_score.txt").trim(), read("memories.txt").trim())
    }

    pub fn save(text: &str) {
        let file = save_file();
        // Replaces the file at once, so that it is complete even if the computer stops.
        let new_file = file.with_extension("tmp");
        let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
        let written =
            folder.and_then(|()| fs::write(&new_file, text)).and_then(|()| fs::rename(&new_file, &file));
        if let Err(error) = written {
            eprintln!("Can not save progress in {}: {error}", file.display());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    // Implemented in web/index.html with the local storage of the browser.
    #[link(wasm_import_module = "env")]
    extern "C" {
        /// Prepares the saved text and returns its size in bytes.
        fn dino_load_size() -> usize;
        /// Copies the prepared text to a buffer of that size.
        fn dino_load(buffer: *mut u8);
        fn dino_save(text: *const u8, size: usize);
    }

    /// Lets the page check that it goes with this version of the game.
    #[no_mangle]
    pub extern "C" fn dino_storage_crate_version() -> u32 {
        2
    }

    pub fn asset_path(relative: &str) -> String {
        relative.to_owned()
    }

    pub fn load() -> String {
        // SAFETY: the page writes exactly the number of bytes it announced.
        let bytes = unsafe {
            let mut bytes = vec![0; dino_load_size()];
            dino_load(bytes.as_mut_ptr());
            bytes
        };
        String::from_utf8(bytes).unwrap_or_default()
    }

    pub fn save(text: &str) {
        // SAFETY: the page only reads the text, during the call.
        unsafe { dino_save(text.as_ptr(), text.len()) }
    }
}

pub use platform::{asset_path, load, save};
