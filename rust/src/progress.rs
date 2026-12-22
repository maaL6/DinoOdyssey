//! What the player keeps from one run to the next.

use crate::story::STORY;
use crate::world::{Power, World, TICKS_PER_SECOND};

pub const SKINS: usize = 4;
/// Not used in the daily level, which is the same for everybody.
pub const SKIN_POWERS: [Power; SKINS] = [Power::LoudVoice, Power::ExtraShot, Power::Glide, Power::Magnet];
pub const MACHINES_FOR_SKIN: u32 = 25;
/// The Frozen Vault.
pub const ZONE_FOR_SKIN: u32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub high_score: u32,
    /// Pieces of the story recovered so far.
    pub memories: u32,
    pub ending_seen: u32,
    /// Machines destroyed over all runs.
    pub machines: u32,
    /// The furthest zone reached, counting on after the last one.
    pub furthest_zone: u32,
    pub skin: u32,
    /// The skins whose unlocking was already announced, one bit each.
    pub announced_skins: u32,
    /// Percentage.
    pub volume: u32,
    /// 1 for a game without flashes and shaking.
    pub calm: u32,
    /// The hints already understood, one bit each.
    pub hints: u32,
    /// The last daily level played, in days since 1970, and its best score.
    pub daily_day: u32,
    pub daily_best: u32,
}

/// What a finished run changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub new_record: bool,
    /// Those the player was not told about yet: see `Progress::announce`.
    pub unlocked_skins: Vec<usize>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            high_score: 0,
            memories: 0,
            ending_seen: 0,
            machines: 0,
            furthest_zone: 0,
            skin: 0,
            announced_skins: 0b1,
            volume: 50,
            calm: 0,
            hints: 0,
            daily_day: 0,
            daily_best: 0,
        }
    }
}

impl Progress {
    fn fields(&mut self) -> [(&'static str, &mut u32); 12] {
        [
            ("high_score", &mut self.high_score),
            ("memories", &mut self.memories),
            ("ending_seen", &mut self.ending_seen),
            ("machines", &mut self.machines),
            ("furthest_zone", &mut self.furthest_zone),
            ("skin", &mut self.skin),
            ("announced_skins", &mut self.announced_skins),
            ("volume", &mut self.volume),
            ("calm", &mut self.calm),
            ("hints", &mut self.hints),
            ("daily_day", &mut self.daily_day),
            ("daily_best", &mut self.daily_best),
        ]
    }

    /// Reads lines like `high_score=120`, and ignores those it does not understand.
    pub fn from_text(text: &str) -> Self {
        let mut progress = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let field = progress.fields().into_iter().find(|(known, _)| *known == name.trim());
            if let (Some((_, field)), Ok(value)) = (field, value.trim().parse()) {
                *field = value;
            }
        }
        progress.memories = progress.memories.min(STORY.len() as u32);
        progress.volume = progress.volume.min(100);
        if !progress.is_unlocked(progress.skin as usize) {
            progress.skin = 0;
        }
        progress
    }

    pub fn to_text(&self) -> String {
        self.clone().fields().iter().map(|(name, value)| format!("{name}={value}\n")).collect()
    }

    pub fn story_complete(&self) -> bool {
        self.memories as usize >= STORY.len()
    }

    /// How much of the mission of a skin is done, and how much there is to do.
    pub fn mission(&self, skin: usize) -> (u32, u32) {
        let (done, goal) = match skin {
            0 => (0, 0),
            1 => (self.machines, MACHINES_FOR_SKIN),
            2 => (self.furthest_zone, ZONE_FOR_SKIN),
            _ => (self.memories, STORY.len() as u32),
        };
        (done.min(goal), goal)
    }

    pub fn is_unlocked(&self, skin: usize) -> bool {
        let (done, goal) = self.mission(skin);
        skin < SKINS && done >= goal
    }

    /// The world of a normal run: it offers the next memory, a little later each time.
    pub fn new_run(&self, seed: u64) -> World {
        let world = if self.story_complete() {
            World::new(seed)
        } else {
            World::with_memory_key(seed, (15 + 20 * self.memories) * TICKS_PER_SECOND)
        };
        world.with_power(SKIN_POWERS[self.skin as usize % SKINS])
    }

    /// Recovers the next memory and returns its index, or `None` when there are none left.
    pub fn recover_memory(&mut self) -> Option<usize> {
        if self.story_complete() {
            return None;
        }
        self.memories += 1;
        Some(self.memories as usize - 1)
    }

    /// Records a run that ended, on the daily level of `day` or on a normal one.
    pub fn finish_run(&mut self, world: &World, day: Option<u32>) -> Outcome {
        let new_record = world.score() > self.best(day);
        if new_record {
            match day {
                Some(day) => (self.daily_day, self.daily_best) = (day, world.score()),
                None => self.high_score = world.score(),
            }
        }

        self.machines = self.machines.saturating_add(world.machines_destroyed);
        self.furthest_zone = self.furthest_zone.max(world.zones_entered());

        let is_new = |skin: &usize| self.is_unlocked(*skin) && self.announced_skins & (1 << skin) == 0;
        Outcome { new_record, unlocked_skins: (0..SKINS).filter(is_new).collect() }
    }

    /// Adds what was saved since this progress was loaded, for example by another window.
    /// Nothing gained is ever lost; the settings stay those of this progress.
    pub fn merge(&mut self, saved: &Progress) {
        self.high_score = self.high_score.max(saved.high_score);
        self.memories = self.memories.max(saved.memories);
        self.ending_seen = self.ending_seen.max(saved.ending_seen);
        self.machines = self.machines.max(saved.machines);
        self.furthest_zone = self.furthest_zone.max(saved.furthest_zone);
        self.announced_skins |= saved.announced_skins;
        self.hints |= saved.hints;
        (self.daily_day, self.daily_best) =
            (self.daily_day, self.daily_best).max((saved.daily_day, saved.daily_best));
    }

    /// Remembers that the player was told about these new skins.
    pub fn announce(&mut self, skins: &[usize]) {
        for skin in skins {
            self.announced_skins |= 1 << skin;
        }
    }

    /// The best score to beat, on the daily level of `day` or on normal ones.
    pub fn best(&self, day: Option<u32>) -> u32 {
        match day {
            Some(day) if day == self.daily_day => self.daily_best,
            Some(_) => 0,
            None => self.high_score,
        }
    }
}

/// The level that everybody gets on a given day. Its keys only give points: the ones of the
/// story depend on the player.
pub fn daily_run(day: u32) -> World {
    World::new(u64::from(day))
}
