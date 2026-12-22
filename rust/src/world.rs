//! All the rules of the game: movement, collisions, score, difficulty and level generation.
//!
//! Time is counted in ticks. The world always advances `TICKS_PER_SECOND` times per second,
//! whatever the refresh rate of the display.

use std::ops::RangeInclusive;

pub const TICKS_PER_SECOND: u32 = 60;

pub const WORLD_WIDTH: f32 = 800.0;
pub const WORLD_HEIGHT: f32 = 500.0;
pub const GROUND_LEVEL_HIGH: f32 = 300.0;
pub const GROUND_LEVEL_LOW: f32 = 400.0;
pub const PLATFORM_THICKNESS: f32 = 5.0;

pub const JUMP_VELOCITY: f32 = -14.0;
pub const GRAVITY: f32 = 0.5;
/// The jump slows down to this velocity when the key is released early.
pub const SHORT_JUMP_VELOCITY: f32 = -8.0;
/// A jump still counts this long after leaving an edge.
pub const COYOTE_TICKS: u32 = 6;
/// A jump pressed this long before landing still counts.
pub const JUMP_BUFFER_TICKS: u32 = 6;

pub const START_SPEED: f32 = 5.0;
/// The speed rises quickly up to this one, then slowly up to `MAX_SPEED`.
pub const FAST_SPEED: f32 = 9.0;
pub const TICKS_TO_FAST_SPEED: u32 = 120 * TICKS_PER_SECOND;
pub const MAX_SPEED: f32 = 11.0;
pub const TICKS_TO_MAX_SPEED: u32 = 300 * TICKS_PER_SECOND;

/// The zones follow one another, then start again.
pub const ZONES: usize = 4;
pub const ZONE_TICKS: u32 = 75 * TICKS_PER_SECOND;

pub const MAX_HEARTS: u32 = 3;
pub const INVINCIBLE_TICKS: u32 = 90;

pub const MAX_AMMO: u32 = 10;
pub const AMMO_PER_POWERUP: u32 = 3;
pub const BULLET_SPEED: f32 = 5.0;
pub const BULLET_RANGE: f32 = 200.0;

/// At `START_SPEED`; running faster also scores faster.
pub const TICKS_PER_POINT: u32 = 7;
pub const ROBOT_POINTS: u32 = 50;
pub const NEAR_MISS_POINTS: u32 = 10;
/// How close to an obstacle a jump must pass to be a near miss.
pub const NEAR_MISS_DISTANCE: f32 = 20.0;
/// Successes less than this apart multiply their points, up to `MAX_COMBO` times.
pub const COMBO_TICKS: u32 = 4 * TICKS_PER_SECOND;
pub const MAX_COMBO: u32 = 5;
pub const KEY_POINTS: u32 = 100;

/// Too tall for a short jump.
pub const PLANT_WIDTH: f32 = 44.0;
pub const PLANT_HEIGHT: f32 = 78.0;
/// Added to the speed of the ground.
pub const DRONE_SPEED: f32 = 2.0;

/// A rectangle, with `y` growing downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    /// Touching edges count as an overlap.
    pub fn overlaps(&self, other: &Area) -> bool {
        self.x <= other.right()
            && other.x <= self.right()
            && self.y <= other.bottom()
            && other.y <= self.bottom()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Platform {
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

impl Platform {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObstacleKind {
    Poison,
    Robot,
    /// Greenhouse: tall, needs a long jump.
    Plant,
    /// Frozen vault: hangs in the air, then falls in front of the player.
    Crystal,
    /// Reactor: a machine that flies towards the player.
    Drone,
}

impl ObstacleKind {
    /// Machines can be shot, the rest can only be dodged.
    pub fn is_machine(self) -> bool {
        matches!(self, Self::Robot | Self::Drone)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub kind: ObstacleKind,
    pub area: Area,
    /// Pixels per tick towards the player, on top of the speed of the ground.
    pub own_speed: f32,
    /// Where a hanging obstacle ends its fall.
    landing_y: f32,
    /// Smallest vertical distance to a player jumping over or under it.
    closest: f32,
    passed: bool,
}

impl Obstacle {
    pub fn new(kind: ObstacleKind, area: Area) -> Self {
        Self { kind, area, own_speed: 0.0, landing_y: area.y, closest: f32::INFINITY, passed: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub area: Area,
    pub travelled: f32,
}

/// What happened during a tick, so that the caller can play sounds and show effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Jump,
    Land,
    Shoot,
    PowerUp,
    Key,
    Hurt,
    Death,
    /// A machine was shot.
    Destroyed {
        area: Area,
        points: u32,
    },
    /// An obstacle was dodged by very little.
    NearMiss {
        area: Area,
        points: u32,
    },
    /// A crystal hit the ground.
    CrystalLanded(Area),
    ZoneEntered(usize),
}

/// How far past the right edge the ground is prepared.
const SPAWN_AHEAD: f32 = 400.0;
const FIRST_PLATFORM_LENGTH: f32 = 1500.0;

// The distances below are in ticks, i.e. multiplied by the current speed, so that a jump
// covers the same share of a gap however fast the game runs.
// A jump lasts 56 ticks on flat ground, 47 when landing one level up, 62 one level down.
const GAP_UP: RangeInclusive<u32> = 32..=40;
const GAP_DOWN: RangeInclusive<u32> = 38..=52;
const PLATFORM_LENGTH: RangeInclusive<u32> = 360..=600;
const CLEAR_AFTER_LANDING: f32 = 60.0;
const CLEAR_BEFORE_EDGE: f32 = 80.0;
const SPACING_EASY: f32 = 95.0;
const SPACING_HARD: f32 = 72.0;
const SPACING_SPREAD: u32 = 50;
const HIGH_ROBOT_TO_POISON: f32 = 36.0;
/// Room to jump for a key, land, and jump again.
const SPACING_WITH_KEY: u32 = 96;

/// The other patterns of a zone are those of the city.
const ZONE_PATTERN_PROBABILITY: f32 = 0.45;

const POWERUP_PROBABILITY: f32 = 0.5;
const KEY_PROBABILITY: f32 = 0.4;

const POISON_SIZE: f32 = 45.0;
const POISON_HEIGHT: f32 = 35.0;
const POISON_STEP: f32 = 50.0;
const ROBOT_SIZE: f32 = 50.0;
const ROBOT_PAIR_STEP: f32 = 60.0;
/// Low robots must be jumped or shot; high ones pass over a player who stays down.
const LOW_ROBOT: RangeInclusive<u32> = 0..=30;
const HIGH_ROBOT: RangeInclusive<u32> = 60..=99;
const CRYSTAL_WIDTH: f32 = 45.0;
const CRYSTAL_HEIGHT: f32 = 50.0;
const CRYSTAL_STEP: f32 = 52.0;
const CRYSTAL_HANGS_AT: f32 = 300.0;
/// Pixels fallen are this much times the square of the ticks.
const CRYSTAL_FALL: f32 = 0.25;
/// A crystal is on the ground this long before it reaches the player.
const CRYSTAL_LANDS_BEFORE: f32 = 45.0;
const POISON_TO_PLANT: f32 = 50.0;
const POWERUP_SIZE: f32 = 50.0;
const POWERUP_HEIGHT: f32 = 36.0;
const KEY_SIZE: f32 = 50.0;
/// Level with the top of a jump, so that a key cannot be overshot.
const KEY_HEIGHT: f32 = 200.0;
const BULLET_SIZE: f32 = 50.0;

const MAX_FRAME_SECONDS: f64 = 0.25;

/// Groups of obstacles cleared with a single jump.
#[derive(Clone, Copy)]
enum Pattern {
    Poison,
    LowRobot,
    HighRobot,
    TwoPoisons,
    HighRobotThenPoison,
    TwoLowRobots,
    ThreePoisons,
    Plant,
    PoisonThenPlant,
    Crystal,
    TwoCrystals,
    LowDrone,
    HighDrone,
}

/// The patterns added by each zone after the city.
const ZONE_PATTERNS: [[Pattern; 2]; ZONES - 1] = [
    [Pattern::Plant, Pattern::PoisonThenPlant],
    [Pattern::Crystal, Pattern::TwoCrystals],
    [Pattern::LowDrone, Pattern::HighDrone],
];

/// Each pattern with the difficulty from which it can appear, in increasing order.
const PATTERNS: [(f32, Pattern); 7] = [
    (0.0, Pattern::Poison),
    (0.0, Pattern::LowRobot),
    (0.0, Pattern::HighRobot),
    (0.1, Pattern::TwoPoisons),
    (0.25, Pattern::HighRobotThenPoison),
    (0.4, Pattern::TwoLowRobots),
    (0.6, Pattern::ThreePoisons),
];

/// SplitMix64: small, fast, and gives the same levels for the same seed on every platform.
#[derive(Clone, Debug)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, range: RangeInclusive<u32>) -> u32 {
        let size = u64::from(range.end() - range.start()) + 1;
        range.start() + (self.next() % size) as u32
    }

    fn chance(&mut self, probability: f32) -> bool {
        // The top 24 bits fit exactly in an f32.
        ((self.next() >> 40) as f32) < probability * (1u32 << 24) as f32
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
        let last = items.len().checked_sub(1)?;
        Some(items[self.range(0..=last as u32) as usize])
    }
}

#[derive(Clone, Copy, Debug)]
enum KeySupply {
    /// Any number of keys, worth points.
    Endless,
    /// A single key to take, offered from this tick on until the player gets it.
    OneFrom(u32),
    Finished,
}

#[derive(Clone, Debug)]
pub struct World {
    pub platforms: Vec<Platform>,
    pub obstacles: Vec<Obstacle>,
    pub power_ups: Vec<Area>,
    /// Story keys, only reachable with a jump.
    pub keys: Vec<Area>,
    pub bullets: Vec<Bullet>,

    pub player: Area,
    /// Where the player was one tick ago, to draw positions in between.
    pub previous_player_y: f32,
    pub velocity_y: f32,
    pub on_ground: bool,
    pub dead: bool,
    pub hearts: u32,
    pub ammo: u32,
    pub invincible_ticks: u32,

    /// Pixels per tick, shared by everything standing on the ground.
    pub speed: f32,
    /// Total pixels scrolled.
    pub distance: f64,
    pub points: f64,
    /// Successes in a row, which multiply their points.
    pub combo: u32,
    pub combo_ticks: u32,
    pub best_combo: u32,
    pub near_misses: u32,
    pub machines_destroyed: u32,

    rng: Rng,
    key_supply: KeySupply,
    ticks: u32,
    jump_held: bool,
    ticks_since_ground: u32,
    jump_buffer: u32,
    shoot_pressed: bool,
}

/// Turns variable frame times into a whole number of world ticks.
#[derive(Clone, Debug, Default)]
pub struct FixedStep {
    /// Time not simulated yet, in ticks.
    pending: f64,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let player = Area::new(158.0, GROUND_LEVEL_LOW - 50.0, 35.0, 50.0);
        Self {
            platforms: vec![Platform { x: 0.0, y: GROUND_LEVEL_LOW, w: FIRST_PLATFORM_LENGTH }],
            obstacles: Vec::new(),
            power_ups: Vec::new(),
            keys: Vec::new(),
            bullets: Vec::new(),
            player,
            previous_player_y: player.y,
            velocity_y: 0.0,
            on_ground: true,
            dead: false,
            hearts: MAX_HEARTS,
            ammo: 0,
            invincible_ticks: 0,
            speed: START_SPEED,
            distance: 0.0,
            points: 0.0,
            combo: 0,
            combo_ticks: 0,
            best_combo: 0,
            near_misses: 0,
            machines_destroyed: 0,
            rng: Rng(seed),
            key_supply: KeySupply::Endless,
            ticks: 0,
            jump_held: false,
            ticks_since_ground: 0,
            jump_buffer: 0,
            shoot_pressed: false,
        }
    }

    /// A run with a single key to take, which appears from the tick `from` on.
    pub fn with_memory_key(seed: u64, from: u32) -> Self {
        Self { key_supply: KeySupply::OneFrom(from), ..Self::new(seed) }
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    /// The zone the player is in, from 0 to `ZONES - 1`.
    pub fn zone(&self) -> usize {
        (self.ticks / ZONE_TICKS) as usize % ZONES
    }

    pub fn score(&self) -> u32 {
        self.points as u32
    }

    /// 0 at `START_SPEED`, 1 from `FAST_SPEED` on.
    pub fn difficulty(&self) -> f32 {
        ((self.speed - START_SPEED) / (FAST_SPEED - START_SPEED)).min(1.0)
    }

    pub fn press_jump(&mut self) {
        self.jump_buffer = JUMP_BUFFER_TICKS;
        self.jump_held = true;
    }

    /// To call while the key stays down: jumps again after each landing.
    pub fn hold_jump(&mut self) {
        if self.on_ground {
            self.press_jump();
        }
    }

    /// Letting go of the key early makes the jump shorter.
    pub fn release_jump(&mut self) {
        self.jump_held = false;
    }

    pub fn press_shoot(&mut self) {
        self.shoot_pressed = true;
    }

    pub fn tick(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        if self.dead {
            return events;
        }

        self.ticks += 1;
        self.points += f64::from(self.speed / START_SPEED) / f64::from(TICKS_PER_POINT);
        self.invincible_ticks = self.invincible_ticks.saturating_sub(1);

        self.combo_ticks = self.combo_ticks.saturating_sub(1);
        if self.combo_ticks == 0 {
            self.combo = 0;
        }
        if self.ticks.is_multiple_of(ZONE_TICKS) {
            events.push(Event::ZoneEntered(self.zone()));
        }

        self.scroll();
        self.drop_crystals(&mut events);
        self.start_jump(&mut events);
        self.move_player(&mut events);
        self.shoot(&mut events);
        self.hit_machines(&mut events);
        self.hit_obstacles(&mut events);
        self.reward_near_misses(&mut events);
        self.collect_power_ups(&mut events);
        self.collect_keys(&mut events);

        if self.player.y > WORLD_HEIGHT {
            self.hearts = 0;
        }
        if self.hearts == 0 {
            self.dead = true;
            events.push(Event::Death);
        }

        self.speed = self.speed.max(speed_after(self.ticks));
        events
    }

    fn scroll(&mut self) {
        let speed = self.speed;
        self.distance += f64::from(speed);

        for platform in &mut self.platforms {
            platform.x -= speed;
        }
        for obstacle in &mut self.obstacles {
            obstacle.area.x -= speed + obstacle.own_speed;
        }
        for area in self.power_ups.iter_mut().chain(&mut self.keys) {
            area.x -= speed;
        }
        for bullet in &mut self.bullets {
            bullet.area.x += BULLET_SPEED;
            bullet.travelled += BULLET_SPEED;
        }

        self.platforms.retain(|platform| platform.right() >= 0.0);
        self.obstacles.retain(|obstacle| obstacle.area.right() >= 0.0);
        self.power_ups.retain(|area| area.right() >= 0.0);
        self.keys.retain(|area| area.right() >= 0.0);
        self.bullets.retain(|bullet| bullet.travelled <= BULLET_RANGE);

        while let Some(&last) = self.platforms.last() {
            if last.right() >= WORLD_WIDTH + SPAWN_AHEAD {
                break;
            }
            self.spawn_platform_after(last);
        }
    }

    /// Crystals hang in the air, and fall just in time to be seen before they must be dodged.
    fn drop_crystals(&mut self, events: &mut Vec<Event>) {
        let fall_ticks = (CRYSTAL_HANGS_AT / CRYSTAL_FALL).sqrt();
        for crystal in self.obstacles.iter_mut().filter(|o| o.kind == ObstacleKind::Crystal) {
            let ticks_away = (crystal.area.x - self.player.right()) / self.speed;
            let ticks_falling = (CRYSTAL_LANDS_BEFORE + fall_ticks - ticks_away).max(0.0);
            let above_ground = CRYSTAL_HANGS_AT - CRYSTAL_FALL * ticks_falling * ticks_falling;

            let was_falling = crystal.area.y < crystal.landing_y;
            crystal.area.y = crystal.landing_y - above_ground.max(0.0);
            if was_falling && above_ground <= 0.0 {
                events.push(Event::CrystalLanded(crystal.area));
            }
        }
    }

    fn start_jump(&mut self, events: &mut Vec<Event>) {
        if self.jump_buffer == 0 {
            return;
        }
        self.jump_buffer -= 1;
        if self.velocity_y < 0.0 || self.ticks_since_ground > COYOTE_TICKS {
            return;
        }
        self.velocity_y = JUMP_VELOCITY;
        self.ticks_since_ground = COYOTE_TICKS + 1;
        self.jump_buffer = 0;
        events.push(Event::Jump);
    }

    fn move_player(&mut self, events: &mut Vec<Event>) {
        if !self.jump_held {
            self.velocity_y = self.velocity_y.max(SHORT_JUMP_VELOCITY);
        }
        self.previous_player_y = self.player.y;
        self.player.y += self.velocity_y + GRAVITY / 2.0;
        self.velocity_y += GRAVITY;

        self.on_ground = false;
        if self.velocity_y >= 0.0 {
            for platform in &self.platforms {
                let surface = Area::new(platform.x, platform.y, platform.w, PLATFORM_THICKNESS);
                if self.player.overlaps(&surface) {
                    self.player.y = platform.y - self.player.h;
                    self.velocity_y = 0.0;
                    self.on_ground = true;
                }
            }
        }
        if self.on_ground && self.ticks_since_ground > 0 {
            events.push(Event::Land);
        }
        self.ticks_since_ground = if self.on_ground { 0 } else { self.ticks_since_ground + 1 };
    }

    fn shoot(&mut self, events: &mut Vec<Event>) {
        let pressed = std::mem::take(&mut self.shoot_pressed);
        if !pressed || self.ammo == 0 {
            return;
        }
        self.ammo -= 1;
        self.bullets.push(Bullet {
            area: Area::new(self.player.x - 11.0, self.player.y - 8.0, BULLET_SIZE, BULLET_SIZE),
            travelled: 0.0,
        });
        events.push(Event::Shoot);
    }

    fn hit_machines(&mut self, events: &mut Vec<Event>) {
        let mut destroyed = Vec::new();
        let obstacles = &mut self.obstacles;
        self.bullets.retain(|bullet| {
            let hit = obstacles.iter().position(|o| o.kind.is_machine() && o.area.overlaps(&bullet.area));
            destroyed.extend(hit.map(|index| obstacles.remove(index).area));
            hit.is_none()
        });
        for area in destroyed {
            self.machines_destroyed += 1;
            let points = self.score_success(ROBOT_POINTS);
            events.push(Event::Destroyed { area, points });
        }
    }

    /// Adds the points of a success, multiplied by the number of successes in a row.
    fn score_success(&mut self, points: u32) -> u32 {
        self.combo = (self.combo + 1).min(MAX_COMBO);
        self.combo_ticks = COMBO_TICKS;
        self.best_combo = self.best_combo.max(self.combo);
        let points = points * self.combo;
        self.points += f64::from(points);
        points
    }

    /// Obstacles that a jumping player has just passed at a very small distance.
    fn reward_near_misses(&mut self, events: &mut Vec<Event>) {
        let player = self.player;
        let dodging = !self.on_ground && self.invincible_ticks == 0;
        let mut missed = Vec::new();
        for obstacle in self.obstacles.iter_mut().filter(|o| !o.passed) {
            let area = obstacle.area;
            if area.right() < player.x {
                obstacle.passed = true;
                if obstacle.closest <= NEAR_MISS_DISTANCE {
                    missed.push(area);
                }
            } else if area.x <= player.right() {
                if dodging {
                    let distance = (area.y - player.bottom()).max(player.y - area.bottom());
                    obstacle.closest = obstacle.closest.min(distance);
                } else {
                    obstacle.passed = true;
                }
            }
        }
        for area in missed {
            self.near_misses += 1;
            let points = self.score_success(NEAR_MISS_POINTS);
            events.push(Event::NearMiss { area, points });
        }
    }

    fn hit_obstacles(&mut self, events: &mut Vec<Event>) {
        if self.invincible_ticks > 0 {
            return;
        }
        let hit = self.obstacles.iter().position(|o| o.area.overlaps(&self.player));
        if let Some(index) = hit {
            self.obstacles.remove(index);
            self.hearts = self.hearts.saturating_sub(1);
            self.invincible_ticks = INVINCIBLE_TICKS;
            self.combo = 0;
            self.combo_ticks = 0;
            events.push(Event::Hurt);
        }
    }

    fn collect_power_ups(&mut self, events: &mut Vec<Event>) {
        let taken = take_touched(&mut self.power_ups, &self.player);
        if taken > 0 {
            self.ammo = (self.ammo + taken * AMMO_PER_POWERUP).min(MAX_AMMO);
            events.push(Event::PowerUp);
        }
    }

    fn collect_keys(&mut self, events: &mut Vec<Event>) {
        let taken = take_touched(&mut self.keys, &self.player);
        if taken > 0 {
            self.points += f64::from(taken * KEY_POINTS);
            if let KeySupply::OneFrom(_) = self.key_supply {
                self.key_supply = KeySupply::Finished;
                self.keys.clear();
            }
            events.push(Event::Key);
        }
    }

    fn spawn_platform_after(&mut self, last: Platform) {
        let going_up = last.y == GROUND_LEVEL_LOW;
        let gap = self.rng.range(if going_up { GAP_UP } else { GAP_DOWN }) as f32;
        let length = self.rng.range(PLATFORM_LENGTH) as f32;
        let platform = Platform {
            x: last.right() + gap * self.speed,
            y: if going_up { GROUND_LEVEL_HIGH } else { GROUND_LEVEL_LOW },
            w: length * self.speed,
        };
        self.platforms.push(platform);
        self.fill(platform);
    }

    fn fill(&mut self, platform: Platform) {
        let min_spacing = (SPACING_EASY + (SPACING_HARD - SPACING_EASY) * self.difficulty()) as u32;
        let end = platform.right() - CLEAR_BEFORE_EDGE * self.speed;
        let mut x = platform.x + CLEAR_AFTER_LANDING * self.speed;
        let mut free_spots = Vec::new();
        let mut key_spots = Vec::new();

        while x < end {
            x = self.place_pattern(x, platform.y);
            let spacing = self.rng.range(min_spacing..=min_spacing + SPACING_SPREAD);
            let middle = x + spacing as f32 * self.speed / 2.0;
            x += spacing as f32 * self.speed;
            free_spots.push(middle - POWERUP_SIZE / 2.0);
            // Never after the last obstacle: the jump for the key could end in the gap.
            if spacing >= SPACING_WITH_KEY && x < end {
                key_spots.push(middle - KEY_SIZE / 2.0);
            }
        }

        if self.rng.chance(POWERUP_PROBABILITY) {
            if let Some(spot) = self.rng.pick(&free_spots) {
                let x = spot.min(platform.right() - POWERUP_SIZE);
                self.power_ups.push(Area::new(x, platform.y - POWERUP_HEIGHT, POWERUP_SIZE, POWERUP_SIZE));
            }
        }
        let with_key = match self.key_supply {
            KeySupply::Endless => self.rng.chance(KEY_PROBABILITY),
            KeySupply::OneFrom(tick) => self.ticks >= tick && self.keys.is_empty(),
            KeySupply::Finished => false,
        };
        if with_key {
            if let Some(x) = self.rng.pick(&key_spots) {
                self.keys.push(Area::new(x, platform.y - KEY_HEIGHT, KEY_SIZE, KEY_SIZE));
            }
        }
    }

    /// Adds a random group of obstacles and returns its right edge.
    fn place_pattern(&mut self, x: f32, ground: f32) -> f32 {
        let pattern = self.pick_pattern(x);
        match pattern {
            Pattern::Poison => self.place_poison(x, ground),
            Pattern::LowRobot => self.place_robot(x, ground, LOW_ROBOT),
            Pattern::HighRobot => self.place_robot(x, ground, HIGH_ROBOT),
            Pattern::TwoPoisons => {
                self.place_poison(x, ground);
                self.place_poison(x + POISON_STEP, ground)
            }
            Pattern::HighRobotThenPoison => {
                let right = self.place_robot(x, ground, HIGH_ROBOT);
                self.place_poison(right + HIGH_ROBOT_TO_POISON * self.speed, ground)
            }
            Pattern::TwoLowRobots => {
                self.place_robot(x, ground, LOW_ROBOT);
                self.place_robot(x + ROBOT_PAIR_STEP, ground, LOW_ROBOT)
            }
            Pattern::ThreePoisons => {
                self.place_poison(x, ground);
                self.place_poison(x + POISON_STEP, ground);
                self.place_poison(x + 2.0 * POISON_STEP, ground)
            }
            Pattern::Plant => self.place_plant(x, ground),
            Pattern::PoisonThenPlant => {
                self.place_poison(x, ground);
                self.place_plant(x + POISON_TO_PLANT, ground)
            }
            Pattern::Crystal => self.place_crystal(x, ground),
            Pattern::TwoCrystals => {
                self.place_crystal(x, ground);
                self.place_crystal(x + CRYSTAL_STEP, ground)
            }
            Pattern::LowDrone => self.place_drone(x, ground, LOW_ROBOT),
            Pattern::HighDrone => self.place_drone(x, ground, HIGH_ROBOT),
        }
    }

    fn pick_pattern(&mut self, x: f32) -> Pattern {
        let arrival = self.ticks + self.ticks_to_player(x) as u32;
        // From the second lap on, the obstacles of all zones are mixed.
        let zones = if arrival >= ZONES as u32 * ZONE_TICKS {
            &ZONE_PATTERNS[..]
        } else {
            let zone = (arrival / ZONE_TICKS) as usize;
            &ZONE_PATTERNS[zone.saturating_sub(1)..zone]
        };
        if self.rng.chance(ZONE_PATTERN_PROBABILITY) {
            if let Some(pattern) = self.rng.pick(zones).and_then(|patterns| self.rng.pick(&patterns)) {
                return pattern;
            }
        }

        let difficulty = self.difficulty();
        let unlocked = PATTERNS.iter().filter(|(from, _)| difficulty >= *from).count();
        PATTERNS[self.rng.range(0..=unlocked as u32 - 1) as usize].1
    }

    fn ticks_to_player(&self, x: f32) -> f32 {
        let distance = x - self.player.right();
        // The game speeds up on the way: what matters is the average speed.
        let arrival = self.ticks + (distance / self.speed) as u32;
        let average = (self.speed + self.speed.max(speed_after(arrival))) / 2.0;
        distance / average
    }

    fn place_plant(&mut self, x: f32, ground: f32) -> f32 {
        let area = Area::new(x, ground - PLANT_HEIGHT, PLANT_WIDTH, PLANT_HEIGHT);
        self.obstacles.push(Obstacle::new(ObstacleKind::Plant, area));
        area.right()
    }

    fn place_crystal(&mut self, x: f32, ground: f32) -> f32 {
        let area = Area::new(x, ground - CRYSTAL_HEIGHT, CRYSTAL_WIDTH, CRYSTAL_HEIGHT);
        self.obstacles.push(Obstacle::new(ObstacleKind::Crystal, area));
        area.right()
    }

    /// A drone starts further away, to be at its place in the pattern when it meets the player.
    fn place_drone(&mut self, x: f32, ground: f32, altitude: RangeInclusive<u32>) -> f32 {
        let right = self.place_robot(x, ground, altitude);
        let lead = DRONE_SPEED * self.ticks_to_player(x);
        if let Some(drone) = self.obstacles.last_mut() {
            drone.kind = ObstacleKind::Drone;
            drone.own_speed = DRONE_SPEED;
            drone.area.x += lead;
        }
        right
    }

    fn place_poison(&mut self, x: f32, ground: f32) -> f32 {
        let area = Area::new(x, ground - POISON_HEIGHT, POISON_SIZE, POISON_SIZE);
        self.obstacles.push(Obstacle::new(ObstacleKind::Poison, area));
        area.right()
    }

    fn place_robot(&mut self, x: f32, ground: f32, altitude: RangeInclusive<u32>) -> f32 {
        let altitude = self.rng.range(altitude) as f32;
        let area = Area::new(x, ground - ROBOT_SIZE - altitude, ROBOT_SIZE, ROBOT_SIZE);
        self.obstacles.push(Obstacle::new(ObstacleKind::Robot, area));
        area.right()
    }
}

fn speed_after(ticks: u32) -> f32 {
    let ramp = |from: u32, to: u32| (ticks.saturating_sub(from) as f32 / (to - from) as f32).min(1.0);
    START_SPEED
        + (FAST_SPEED - START_SPEED) * ramp(0, TICKS_TO_FAST_SPEED)
        + (MAX_SPEED - FAST_SPEED) * ramp(TICKS_TO_FAST_SPEED, TICKS_TO_MAX_SPEED)
}

/// Removes the items the player touches and returns how many there were.
fn take_touched(items: &mut Vec<Area>, player: &Area) -> u32 {
    let before = items.len();
    items.retain(|item| !item.overlaps(player));
    (before - items.len()) as u32
}

impl FixedStep {
    pub fn advance(&mut self, seconds: f64) -> u32 {
        self.pending += seconds.min(MAX_FRAME_SECONDS) * f64::from(TICKS_PER_SECOND);
        let ticks = self.pending.floor();
        self.pending -= ticks;
        ticks as u32
    }

    /// How far the next tick is, from 0 (the last one just ran) to 1.
    pub fn alpha(&self) -> f32 {
        self.pending as f32
    }
}
