//! All the rules of the game: movement, collisions, score, difficulty and level generation.
//!
//! Time is counted in ticks. The world always advances `TICKS_PER_SECOND` times per second,
//! whatever the refresh rate of the display.

use std::ops::{BitOrAssign, RangeInclusive};

pub const TICKS_PER_SECOND: u32 = 60;

pub const WORLD_WIDTH: f32 = 800.0;
pub const WORLD_HEIGHT: f32 = 500.0;
pub const GROUND_LEVEL_HIGH: f32 = 300.0;
pub const GROUND_LEVEL_LOW: f32 = 400.0;
pub const PLATFORM_THICKNESS: f32 = 5.0;
pub const MAX_PLATFORM_LENGTH: f32 = 3200.0;

pub const JUMP_VELOCITY: f32 = -14.0;
pub const GRAVITY: f32 = 0.5;
/// A jump still counts this long after leaving an edge.
pub const COYOTE_TICKS: u32 = 6;
/// A jump pressed this long before landing still counts.
pub const JUMP_BUFFER_TICKS: u32 = 6;

pub const START_SPEED: f32 = 5.0;
pub const MAX_SPEED: f32 = 9.0;
pub const TICKS_TO_MAX_SPEED: u32 = 120 * TICKS_PER_SECOND;

pub const MAX_HEARTS: u32 = 3;
pub const INVINCIBLE_TICKS: u32 = 90;

pub const MAX_AMMO: u32 = 10;
pub const AMMO_PER_POWERUP: u32 = 3;
pub const BULLET_SPEED: f32 = 5.0;
pub const BULLET_RANGE: f32 = 200.0;

/// At `START_SPEED`; running faster also scores faster.
pub const TICKS_PER_POINT: u32 = 7;
pub const ROBOT_POINTS: u32 = 50;
pub const KEY_POINTS: u32 = 100;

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
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub kind: ObstacleKind,
    pub area: Area,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub area: Area,
    pub travelled: f32,
}

/// What happened during a tick, so that the caller can play sounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Events {
    pub jump: bool,
    pub shoot: bool,
    pub pickup: bool,
    pub key: bool,
    pub hurt: bool,
    pub death: bool,
}

impl BitOrAssign for Events {
    fn bitor_assign(&mut self, other: Self) {
        self.jump |= other.jump;
        self.shoot |= other.shoot;
        self.pickup |= other.pickup;
        self.key |= other.key;
        self.hurt |= other.hurt;
        self.death |= other.death;
    }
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
}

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

    rng: Rng,
    ticks: u32,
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
            rng: Rng(seed),
            ticks: 0,
            ticks_since_ground: 0,
            jump_buffer: 0,
            shoot_pressed: false,
        }
    }

    pub fn score(&self) -> u32 {
        self.points as u32
    }

    /// 0 at `START_SPEED`, 1 at `MAX_SPEED`.
    pub fn difficulty(&self) -> f32 {
        (self.speed - START_SPEED) / (MAX_SPEED - START_SPEED)
    }

    pub fn press_jump(&mut self) {
        self.jump_buffer = JUMP_BUFFER_TICKS;
    }

    pub fn press_shoot(&mut self) {
        self.shoot_pressed = true;
    }

    pub fn tick(&mut self) -> Events {
        let mut events = Events::default();
        if self.dead {
            return events;
        }

        self.ticks += 1;
        self.points += f64::from(self.speed / START_SPEED) / f64::from(TICKS_PER_POINT);
        self.invincible_ticks = self.invincible_ticks.saturating_sub(1);

        self.scroll();
        events.jump = self.start_jump();
        self.move_player();
        events.shoot = self.shoot();
        self.hit_robots();
        events.hurt = self.hit_obstacles();
        events.pickup = self.collect_power_ups();
        events.key = self.collect_keys();

        if self.player.y > WORLD_HEIGHT {
            self.hearts = 0;
        }
        if self.hearts == 0 {
            self.dead = true;
            events.death = true;
        }

        let ramp = (self.ticks as f32 / TICKS_TO_MAX_SPEED as f32).min(1.0);
        self.speed = self.speed.max(START_SPEED + (MAX_SPEED - START_SPEED) * ramp);
        events
    }

    fn scroll(&mut self) {
        let speed = self.speed;
        self.distance += f64::from(speed);

        for platform in &mut self.platforms {
            platform.x -= speed;
        }
        let obstacles = self.obstacles.iter_mut().map(|obstacle| &mut obstacle.area);
        for area in obstacles.chain(&mut self.power_ups).chain(&mut self.keys) {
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

    fn start_jump(&mut self) -> bool {
        if self.jump_buffer == 0 {
            return false;
        }
        self.jump_buffer -= 1;
        if self.velocity_y < 0.0 || self.ticks_since_ground > COYOTE_TICKS {
            return false;
        }
        self.velocity_y = JUMP_VELOCITY;
        self.ticks_since_ground = COYOTE_TICKS + 1;
        self.jump_buffer = 0;
        true
    }

    fn move_player(&mut self) {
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
        self.ticks_since_ground = if self.on_ground { 0 } else { self.ticks_since_ground + 1 };
    }

    fn shoot(&mut self) -> bool {
        let pressed = std::mem::take(&mut self.shoot_pressed);
        if !pressed || self.ammo == 0 {
            return false;
        }
        self.ammo -= 1;
        self.bullets.push(Bullet {
            area: Area::new(self.player.x - 11.0, self.player.y - 8.0, BULLET_SIZE, BULLET_SIZE),
            travelled: 0.0,
        });
        true
    }

    fn hit_robots(&mut self) {
        let Self { bullets, obstacles, points, .. } = self;
        bullets.retain(|bullet| {
            let hit =
                obstacles.iter().position(|o| o.kind == ObstacleKind::Robot && o.area.overlaps(&bullet.area));
            if let Some(index) = hit {
                obstacles.remove(index);
                *points += f64::from(ROBOT_POINTS);
            }
            hit.is_none()
        });
    }

    fn hit_obstacles(&mut self) -> bool {
        if self.invincible_ticks > 0 {
            return false;
        }
        let hit = self.obstacles.iter().position(|o| o.area.overlaps(&self.player));
        let Some(index) = hit else {
            return false;
        };
        self.obstacles.remove(index);
        self.hearts = self.hearts.saturating_sub(1);
        self.invincible_ticks = INVINCIBLE_TICKS;
        true
    }

    fn collect_power_ups(&mut self) -> bool {
        let taken = take_touched(&mut self.power_ups, &self.player);
        self.ammo = (self.ammo + taken * AMMO_PER_POWERUP).min(MAX_AMMO);
        taken > 0
    }

    fn collect_keys(&mut self) -> bool {
        let taken = take_touched(&mut self.keys, &self.player);
        self.points += f64::from(taken * KEY_POINTS);
        taken > 0
    }

    fn spawn_platform_after(&mut self, last: Platform) {
        let going_up = last.y == GROUND_LEVEL_LOW;
        let gap = self.rng.range(if going_up { GAP_UP } else { GAP_DOWN }) as f32;
        let length = self.rng.range(PLATFORM_LENGTH) as f32;
        let platform = Platform {
            x: last.right() + gap * self.speed,
            y: if going_up { GROUND_LEVEL_HIGH } else { GROUND_LEVEL_LOW },
            w: (length * self.speed).min(MAX_PLATFORM_LENGTH),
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
        if self.rng.chance(KEY_PROBABILITY) {
            if let Some(x) = self.rng.pick(&key_spots) {
                self.keys.push(Area::new(x, platform.y - KEY_HEIGHT, KEY_SIZE, KEY_SIZE));
            }
        }
    }

    /// Adds a random group of obstacles and returns its right edge.
    fn place_pattern(&mut self, x: f32, ground: f32) -> f32 {
        let difficulty = self.difficulty();
        let unlocked = PATTERNS.iter().filter(|(from, _)| difficulty >= *from).count();
        let (_, pattern) = PATTERNS[self.rng.range(0..=unlocked as u32 - 1) as usize];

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
        }
    }

    fn place_poison(&mut self, x: f32, ground: f32) -> f32 {
        let area = Area::new(x, ground - POISON_HEIGHT, POISON_SIZE, POISON_SIZE);
        self.obstacles.push(Obstacle { kind: ObstacleKind::Poison, area });
        area.right()
    }

    fn place_robot(&mut self, x: f32, ground: f32, altitude: RangeInclusive<u32>) -> f32 {
        let altitude = self.rng.range(altitude) as f32;
        let area = Area::new(x, ground - ROBOT_SIZE - altitude, ROBOT_SIZE, ROBOT_SIZE);
        self.obstacles.push(Obstacle { kind: ObstacleKind::Robot, area });
        area.right()
    }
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
