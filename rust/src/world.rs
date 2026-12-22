//! All the rules of the game: movement, collisions, score, difficulty and level generation.
//!
//! Time is counted in ticks. The world always advances `TICKS_PER_SECOND` times per second,
//! whatever the refresh rate of the display.

use std::ops::RangeInclusive;

mod boss;
mod level;

pub use boss::{Aim, Boss};
use level::{CRYSTAL_FALL, CRYSTAL_HANGS_AT, CRYSTAL_LANDS_BEFORE, FIRST_PLATFORM_LENGTH};

pub const TICKS_PER_SECOND: u32 = 60;

pub const WORLD_WIDTH: f32 = 800.0;
pub const WORLD_HEIGHT: f32 = 500.0;
pub const GROUND_LEVEL_HIGH: f32 = 300.0;
pub const GROUND_LEVEL_LOW: f32 = 400.0;
pub const PLATFORM_THICKNESS: f32 = 5.0;

pub const JUMP_VELOCITY: f32 = -14.0;
pub const GRAVITY: f32 = 0.5;
pub const GLIDING_GRAVITY: f32 = 0.28;
/// The jump slows down to this velocity when the key is released early.
pub const SHORT_JUMP_VELOCITY: f32 = -8.0;
/// A jump still counts this long after leaving an edge.
pub const COYOTE_TICKS: u32 = 6;
/// A jump pressed this long before landing still counts.
pub const JUMP_BUFFER_TICKS: u32 = 6;

pub const STANDING_HEIGHT: f32 = 50.0;
pub const SLIDING_HEIGHT: f32 = 26.0;
/// Even a very short press slides for this long.
pub const SHORTEST_SLIDE_TICKS: u32 = 20;
/// Pressing down in the air falls at least this fast.
pub const DIVE_VELOCITY: f32 = 14.0;

pub const MUSHROOM_WIDTH: f32 = 54.0;
pub const MUSHROOM_HEIGHT: f32 = 30.0;
/// A mushroom throws the player higher than a jump.
pub const BOUNCE_VELOCITY: f32 = -15.5;
/// Cracked ice holds the player for this long.
pub const ICE_HOLDS_TICKS: u32 = 24;
/// In hot air, the player rises while the jump key is held, and sinks slowly otherwise.
pub const RISING_VELOCITY: f32 = -5.0;
pub const SINKING_VELOCITY: f32 = 2.2;
const HOT_AIR_PUSH: f32 = 0.6;
const CEILING: f32 = 20.0;

pub const START_SPEED: f32 = 5.0;
/// The speed rises quickly up to this one, then slowly up to `MAX_SPEED`.
pub const FAST_SPEED: f32 = 9.0;
pub const TICKS_TO_FAST_SPEED: u32 = 120 * TICKS_PER_SECOND;
pub const MAX_SPEED: f32 = 11.0;
pub const TICKS_TO_MAX_SPEED: u32 = 300 * TICKS_PER_SECOND;

/// The zones follow one another, then start again.
pub const ZONES: usize = 4;
pub const ZONE_TICKS: u32 = 75 * TICKS_PER_SECOND;
/// The Warden waits at the end of the last zone.
pub const BOSS_TICKS: u32 = 40 * TICKS_PER_SECOND;
pub const LAP_TICKS: u32 = ZONES as u32 * ZONE_TICKS + BOSS_TICKS;

pub const FIRST_BOSS_HEALTH: u32 = 20;
pub const BOSS_HEALTH_PER_LAP: u32 = 4;
pub const BOSS_HIT_POINTS: u32 = 20;
pub const BOSS_HIT_ENERGY: u32 = 4;
pub const BOSS_POINTS: u32 = 1000;
pub const ROAR_DAMAGE: u32 = 4;
/// Added to the speed of the ground.
pub const PLASMA_SPEED: f32 = 2.0;

pub const MAX_HEARTS: u32 = 3;
pub const INVINCIBLE_TICKS: u32 = 90;

pub const MAX_AMMO: u32 = 10;
pub const AMMO_PER_POTION: u32 = 3;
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
pub const AMBER_POINTS: u32 = 5;
/// A heart gives points to a player who is not missing any.
pub const HEART_POINTS: u32 = 50;

/// How much energy a roar takes, and what gives some.
pub const ROAR_ENERGY: u32 = 100;
pub const NEAR_MISS_ENERGY: u32 = 12;
pub const MACHINE_ENERGY: u32 = 20;
pub const KEY_ENERGY: u32 = 20;
pub const AMBER_ENERGY: u32 = 2;
/// For each obstacle that is not a machine.
pub const ROAR_POINTS: u32 = 10;

/// A clock slows everything down, for this many ticks of the world.
pub const SLOW_TICKS: u32 = 3 * TICKS_PER_SECOND;
pub const SLOW_TIME_SCALE: f32 = 0.6;
/// How far `Power::Magnet` takes power-ups from.
pub const MAGNET_REACH: f32 = 70.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformKind {
    Ground,
    /// The way above, in a fork: one can jump up through it.
    Upper,
    /// Breaks under the player.
    Ice,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Platform {
    pub kind: PlatformKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    /// How long ago the player stepped on this ice, or 0.
    pub cracking: u32,
}

impl Platform {
    pub fn ground(x: f32, y: f32, w: f32) -> Self {
        Self { kind: PlatformKind::Ground, x, y, w, cracking: 0 }
    }

    pub fn is_broken(&self) -> bool {
        self.cracking > ICE_HOLDS_TICKS
    }

    pub fn area(&self) -> Area {
        Area::new(self.x, self.y, self.w, PLATFORM_THICKNESS)
    }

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
    /// Shot by the Warden.
    Plasma,
    /// Hangs from above, down to the head of a player who does not slide.
    Wire,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerUpKind {
    /// Gives a few shots.
    Potion,
    /// Takes the next hit.
    Shield,
    /// Slows everything down for a while.
    Clock,
    /// Gives a lost heart back.
    Heart,
    /// Small, and found in rows: a few points and a little energy.
    Amber,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerUp {
    pub kind: PowerUpKind,
    pub area: Area,
}

/// What a skin can do that the others cannot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Power {
    #[default]
    None,
    /// Starts with half of the energy of a roar.
    LoudVoice,
    /// One more shot per potion.
    ExtraShot,
    /// Falls slowly while the jump key is held.
    Glide,
    /// Takes power-ups from a distance.
    Magnet,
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
    Slide,
    Shoot,
    Roar,
    PowerUp(PowerUpKind),
    Key,
    Hurt,
    /// A shield took the hit.
    ShieldBroken,
    Death,
    /// A machine was shot, or anything was swept away by a roar.
    Destroyed {
        area: Area,
        points: u32,
    },
    /// An obstacle was dodged by very little.
    NearMiss {
        area: Area,
        points: u32,
    },
    /// A mushroom threw the player into the air.
    Bounce,
    /// The player rises in hot air.
    Ride,
    IceCracked(Area),
    IceBroken(Area),
    /// A crystal hit the ground.
    CrystalLanded(Area),
    BossArrived,
    BossShot(Aim),
    BossHit(Area),
    BossDefeated(Area),
    BossLeft,
    ZoneEntered(usize),
}

const BULLET_SIZE: f32 = 50.0;

const MAX_FRAME_SECONDS: f64 = 0.25;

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
    pub power_ups: Vec<PowerUp>,
    pub mushrooms: Vec<Area>,
    /// Hot air over gaps too wide for a jump.
    pub updrafts: Vec<Area>,
    /// Story keys, only reachable with a jump.
    pub keys: Vec<Area>,
    pub bullets: Vec<Bullet>,

    pub player: Area,
    /// Where the player was one tick ago, to draw positions in between.
    pub previous_feet: f32,
    pub velocity_y: f32,
    pub on_ground: bool,
    pub dead: bool,
    pub hearts: u32,
    pub ammo: u32,
    pub sliding: bool,
    pub shield: bool,
    /// How long time will still be slow.
    pub slow_ticks: u32,
    /// Up to `ROAR_ENERGY`.
    pub energy: u32,
    pub power: Power,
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

    pub boss: Option<Boss>,
    pub bosses_defeated: u32,

    seed: u64,
    rng: Rng,
    key_supply: KeySupply,
    ticks: u32,
    jump_held: bool,
    ticks_since_ground: u32,
    jump_buffer: u32,
    shoot_pressed: bool,
    roar_pressed: bool,
    down_pressed: bool,
    down_held: bool,
    /// How long the player slides on after a short press.
    slide_ticks: u32,
    /// Thrown by a mushroom: letting go of the jump key does not matter.
    bouncing: bool,
    riding: bool,
}

/// Turns variable frame times into a whole number of world ticks.
#[derive(Clone, Debug, Default)]
pub struct FixedStep {
    /// Time not simulated yet, in ticks.
    pending: f64,
}

impl World {
    pub fn new(seed: u64) -> Self {
        let player = Area::new(158.0, GROUND_LEVEL_LOW - STANDING_HEIGHT, 35.0, STANDING_HEIGHT);
        Self {
            platforms: vec![Platform::ground(0.0, GROUND_LEVEL_LOW, FIRST_PLATFORM_LENGTH)],
            mushrooms: Vec::new(),
            updrafts: Vec::new(),
            obstacles: Vec::new(),
            power_ups: Vec::new(),
            keys: Vec::new(),
            bullets: Vec::new(),
            player,
            previous_feet: player.bottom(),
            velocity_y: 0.0,
            on_ground: true,
            dead: false,
            hearts: MAX_HEARTS,
            ammo: 0,
            sliding: false,
            shield: false,
            slow_ticks: 0,
            energy: 0,
            power: Power::None,
            invincible_ticks: 0,
            speed: START_SPEED,
            distance: 0.0,
            points: 0.0,
            combo: 0,
            combo_ticks: 0,
            best_combo: 0,
            near_misses: 0,
            machines_destroyed: 0,
            boss: None,
            bosses_defeated: 0,
            seed,
            rng: Rng(seed),
            key_supply: KeySupply::Endless,
            ticks: 0,
            jump_held: false,
            ticks_since_ground: 0,
            jump_buffer: 0,
            shoot_pressed: false,
            roar_pressed: false,
            down_pressed: false,
            down_held: false,
            slide_ticks: 0,
            bouncing: false,
            riding: false,
        }
    }

    /// A run with a single key to take, which appears from the tick `from` on.
    pub fn with_memory_key(seed: u64, from: u32) -> Self {
        Self { key_supply: KeySupply::OneFrom(from), ..Self::new(seed) }
    }

    pub fn with_power(self, power: Power) -> Self {
        let energy = if power == Power::LoudVoice { ROAR_ENERGY / 2 } else { 0 };
        Self { power, energy, ..self }
    }

    /// Whether hot air carries the player.
    pub fn is_in_hot_air(&self) -> bool {
        let middle = self.player.x + self.player.w / 2.0;
        self.updrafts.iter().any(|area| area.x <= middle && middle <= area.right())
    }

    pub fn shots_per_potion(&self) -> u32 {
        AMMO_PER_POTION + u32::from(self.power == Power::ExtraShot)
    }

    /// How fast time goes.
    pub fn time_scale(&self) -> f32 {
        if self.slow_ticks > 0 {
            SLOW_TIME_SCALE
        } else {
            1.0
        }
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    /// The zone the player is in, from 0 to `ZONES - 1`.
    pub fn zone(&self) -> usize {
        ((self.ticks % LAP_TICKS / ZONE_TICKS) as usize).min(ZONES - 1)
    }

    /// How many zones were entered since the first one, over all laps.
    pub fn zones_entered(&self) -> u32 {
        self.ticks / LAP_TICKS * ZONES as u32 + self.zone() as u32
    }

    /// How long the player has been in this zone.
    pub fn ticks_in_zone(&self) -> u32 {
        self.ticks % LAP_TICKS - self.zone() as u32 * ZONE_TICKS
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

    /// To call while the key stays down: jumps again after each landing, unless the player
    /// asks to slide.
    pub fn hold_jump(&mut self) {
        self.jump_held = true;
        if self.on_ground && !self.down_held {
            self.press_jump();
        }
    }

    /// Letting go of the key early makes the jump shorter.
    pub fn release_jump(&mut self) {
        self.jump_held = false;
    }

    /// Slides on the ground, and falls faster in the air.
    pub fn press_down(&mut self) {
        self.down_pressed = true;
        self.down_held = true;
    }

    pub fn release_down(&mut self) {
        self.down_held = false;
    }

    /// Sweeps away everything on the screen, once there is enough energy.
    pub fn press_roar(&mut self) {
        self.roar_pressed = true;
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
        self.slow_ticks = self.slow_ticks.saturating_sub(1);

        self.combo_ticks = self.combo_ticks.saturating_sub(1);
        if self.combo_ticks == 0 {
            self.combo = 0;
        }
        if self.ticks_in_zone() == 0 {
            events.push(Event::ZoneEntered(self.zone()));
        }

        self.scroll();
        self.break_ice(&mut events);
        self.drop_crystals(&mut events);
        self.update_boss(&mut events);
        self.start_jump(&mut events);
        self.slide_or_dive(&mut events);
        self.move_player(&mut events);
        self.roar(&mut events);
        self.shoot(&mut events);
        self.hit_machines(&mut events);
        self.shoot_boss(&mut events);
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
        let areas = self.power_ups.iter_mut().map(|item| &mut item.area);
        for area in areas.chain(&mut self.keys).chain(&mut self.mushrooms).chain(&mut self.updrafts) {
            area.x -= speed;
        }
        for bullet in &mut self.bullets {
            bullet.area.x += BULLET_SPEED;
            bullet.travelled += BULLET_SPEED;
        }

        self.platforms.retain(|platform| platform.right() >= 0.0);
        self.obstacles.retain(|obstacle| obstacle.area.right() >= 0.0);
        self.power_ups.retain(|item| item.area.right() >= 0.0);
        for areas in [&mut self.keys, &mut self.mushrooms, &mut self.updrafts] {
            areas.retain(|area| area.right() >= 0.0);
        }
        let range = if self.boss.is_some() { WORLD_WIDTH } else { BULLET_RANGE };
        self.bullets.retain(|bullet| bullet.travelled <= range);

        self.prepare_ground();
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
        self.slide_ticks = 0;
        self.stand_up();
        events.push(Event::Jump);
    }

    fn slide_or_dive(&mut self, events: &mut Vec<Event>) {
        let pressed = std::mem::take(&mut self.down_pressed);
        self.slide_ticks = self.slide_ticks.saturating_sub(1);

        // A jump has just started when the velocity is not zero.
        if !self.on_ground || self.velocity_y != 0.0 {
            if pressed {
                self.velocity_y = self.velocity_y.max(DIVE_VELOCITY);
            }
            self.stand_up();
            return;
        }
        if pressed {
            self.slide_ticks = SHORTEST_SLIDE_TICKS;
        }
        if self.down_held || self.slide_ticks > 0 {
            if !self.sliding {
                self.sliding = true;
                self.set_height(SLIDING_HEIGHT);
                events.push(Event::Slide);
            }
        } else if self.sliding && self.has_room_to_stand() {
            self.stand_up();
        }
    }

    fn stand_up(&mut self) {
        self.sliding = false;
        self.set_height(STANDING_HEIGHT);
    }

    /// The feet stay where they are.
    fn set_height(&mut self, height: f32) {
        self.player.y = self.player.bottom() - height;
        self.player.h = height;
    }

    fn has_room_to_stand(&self) -> bool {
        let standing = Area { y: self.player.bottom() - STANDING_HEIGHT, h: STANDING_HEIGHT, ..self.player };
        // The obstacles will have moved once the player is up.
        let next = |area: Area, speed: f32| Area { x: area.x - speed, ..area };
        self.obstacles.iter().all(|o| {
            !o.area.overlaps(&standing) && !next(o.area, self.speed + o.own_speed).overlaps(&standing)
        })
    }

    fn move_player(&mut self, events: &mut Vec<Event>) {
        self.bouncing &= self.velocity_y < 0.0;
        if !self.jump_held && !self.bouncing {
            self.velocity_y = self.velocity_y.max(SHORT_JUMP_VELOCITY);
        }
        // The head can touch a mushroom of the way above: only the feet count.
        let feet = self.player.bottom();
        let on_mushroom = |area: &Area| area.overlaps(&self.player) && feet <= area.bottom() + 1.0;
        if self.velocity_y >= 0.0 && self.mushrooms.iter().any(on_mushroom) {
            self.velocity_y = BOUNCE_VELOCITY;
            self.bouncing = true;
            self.slide_ticks = 0;
            self.stand_up();
            events.push(Event::Bounce);
        }
        self.float_in_hot_air(events);
        self.previous_feet = self.player.bottom();
        let gliding = self.power == Power::Glide && self.jump_held && self.velocity_y > 0.0;
        let gravity = if gliding { GLIDING_GRAVITY } else { GRAVITY };
        self.player.y += self.velocity_y + gravity / 2.0;
        self.velocity_y += gravity;

        self.on_ground = false;
        if self.velocity_y >= 0.0 {
            for platform in self.platforms.iter_mut().filter(|platform| !platform.is_broken()) {
                // Catching the edge of the ground is enough, but not that of the way above.
                let out_of_reach =
                    platform.kind == PlatformKind::Upper && self.previous_feet > platform.y + 1.0;
                if out_of_reach || !self.player.overlaps(&platform.area()) {
                    continue;
                }
                self.player.y = platform.y - self.player.h;
                self.velocity_y = 0.0;
                self.on_ground = true;
                if platform.kind == PlatformKind::Ice && platform.cracking == 0 {
                    platform.cracking = 1;
                    events.push(Event::IceCracked(platform.area()));
                }
            }
        }
        if self.on_ground && self.ticks_since_ground > 0 {
            events.push(Event::Land);
        }
        self.ticks_since_ground = if self.on_ground { 0 } else { self.ticks_since_ground + 1 };
    }

    fn float_in_hot_air(&mut self, events: &mut Vec<Event>) {
        let rising = self.is_in_hot_air() && self.jump_held;
        if rising && !self.riding {
            events.push(Event::Ride);
        }
        self.riding = rising;
        if !self.is_in_hot_air() {
            return;
        }
        let target = if rising { RISING_VELOCITY } else { SINKING_VELOCITY };
        // Also makes up for the gravity, which is added later.
        self.velocity_y += (target - self.velocity_y).clamp(-HOT_AIR_PUSH, HOT_AIR_PUSH) - GRAVITY;
        if self.player.y <= CEILING {
            self.velocity_y = self.velocity_y.max(0.0);
        }
    }

    /// Ice breaks a moment after the first step on it.
    fn break_ice(&mut self, events: &mut Vec<Event>) {
        for ice in self.platforms.iter_mut().filter(|platform| platform.cracking > 0) {
            let was_whole = !ice.is_broken();
            ice.cracking += 1;
            if was_whole && ice.is_broken() {
                events.push(Event::IceBroken(ice.area()));
            }
        }
    }

    fn roar(&mut self, events: &mut Vec<Event>) {
        let pressed = std::mem::take(&mut self.roar_pressed);
        if !pressed || self.energy < ROAR_ENERGY {
            return;
        }
        self.energy = 0;
        events.push(Event::Roar);
        let mut swept = Vec::new();
        self.obstacles.retain(|obstacle| {
            let on_screen = obstacle.area.x <= WORLD_WIDTH;
            swept.extend(on_screen.then_some(*obstacle));
            !on_screen
        });
        for Obstacle { kind, area, .. } in swept {
            self.machines_destroyed += u32::from(kind.is_machine());
            let points = if kind.is_machine() { ROBOT_POINTS } else { ROAR_POINTS };
            self.points += f64::from(points);
            events.push(Event::Destroyed { area, points });
        }
        self.hurt_boss(ROAR_DAMAGE, events);
    }

    fn gain_energy(&mut self, energy: u32) {
        self.energy = (self.energy + energy).min(ROAR_ENERGY);
    }

    fn shoot(&mut self, events: &mut Vec<Event>) {
        let pressed = std::mem::take(&mut self.shoot_pressed);
        if !pressed || self.ammo == 0 {
            return;
        }
        self.ammo -= 1;
        // At the same height during a slide, or it would pass under the machines.
        let top = self.player.bottom() - STANDING_HEIGHT;
        self.bullets.push(Bullet {
            area: Area::new(self.player.x - 11.0, top - 8.0, BULLET_SIZE, BULLET_SIZE),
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
            self.gain_energy(MACHINE_ENERGY);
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
        // A jump never passes near a wire, except those that hang below the way above.
        for obstacle in self.obstacles.iter_mut().filter(|o| !o.passed && o.kind != ObstacleKind::Wire) {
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
            self.gain_energy(NEAR_MISS_ENERGY);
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
            self.invincible_ticks = INVINCIBLE_TICKS;
            if std::mem::take(&mut self.shield) {
                events.push(Event::ShieldBroken);
                return;
            }
            self.hearts = self.hearts.saturating_sub(1);
            self.combo = 0;
            self.combo_ticks = 0;
            events.push(Event::Hurt);
        }
    }

    fn collect_power_ups(&mut self, events: &mut Vec<Event>) {
        let reach = if self.power == Power::Magnet { MAGNET_REACH } else { 0.0 };
        let player = self.player;
        let hands =
            Area::new(player.x - reach, player.y - reach, player.w + 2.0 * reach, player.h + 2.0 * reach);
        let mut taken = Vec::new();
        self.power_ups.retain(|item| {
            let touched = item.area.overlaps(&hands);
            taken.extend(touched.then_some(item.kind));
            !touched
        });
        for kind in taken {
            match kind {
                PowerUpKind::Potion => self.ammo = (self.ammo + self.shots_per_potion()).min(MAX_AMMO),
                PowerUpKind::Shield => self.shield = true,
                PowerUpKind::Clock => self.slow_ticks = SLOW_TICKS,
                PowerUpKind::Heart if self.hearts < MAX_HEARTS => self.hearts += 1,
                PowerUpKind::Heart => self.points += f64::from(HEART_POINTS),
                PowerUpKind::Amber => {
                    self.points += f64::from(AMBER_POINTS);
                    self.gain_energy(AMBER_ENERGY);
                }
            }
            events.push(Event::PowerUp(kind));
        }
    }

    fn collect_keys(&mut self, events: &mut Vec<Event>) {
        let taken = take_touched(&mut self.keys, &self.player);
        if taken > 0 {
            self.points += f64::from(taken * KEY_POINTS);
            self.gain_energy(taken * KEY_ENERGY);
            if let KeySupply::OneFrom(_) = self.key_supply {
                self.key_supply = KeySupply::Finished;
                self.keys.clear();
            }
            events.push(Event::Key);
        }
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
