use macroquad::audio::{play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

/// Plays the sound effects and one piece of music at a time, at a common volume.
pub struct Audio {
    volume: f32,
    music: Option<Sound>,
    music_paused: bool,
}

impl Audio {
    pub fn new(volume: f32) -> Self {
        Self { volume, music: None, music_paused: false }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        self.update_music_volume();
    }

    pub fn effect(&self, sound: &Sound) {
        play_sound(sound, PlaySoundParams { looped: false, volume: self.volume });
    }

    pub fn start_music(&mut self, music: &Sound) {
        self.stop_music();
        play_sound(music, PlaySoundParams { looped: true, volume: self.volume });
        self.music = Some(music.clone());
    }

    pub fn stop_music(&mut self) {
        if let Some(music) = self.music.take() {
            stop_sound(&music);
        }
        self.music_paused = false;
    }

    /// The library cannot pause a sound, so paused music goes on silently.
    pub fn pause_music(&mut self, paused: bool) {
        self.music_paused = paused;
        self.update_music_volume();
    }

    fn update_music_volume(&self) {
        if let Some(music) = &self.music {
            set_sound_volume(music, if self.music_paused { 0.0 } else { self.volume });
        }
    }
}
