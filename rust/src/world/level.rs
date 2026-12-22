//! Prepares the ground ahead of the player, and what stands on it.
//!
//! Nothing here may depend on what the player does: the daily level is the same for everybody.

use std::ops::RangeInclusive;

use super::*;

/// How far past the right edge the ground is prepared.
const SPAWN_AHEAD: f32 = 400.0;
pub(super) const FIRST_PLATFORM_LENGTH: f32 = 1500.0;

// The distances below are in ticks, i.e. multiplied by the current speed, so that a jump
// covers the same share of a gap however fast the game runs.
// A jump lasts 56 ticks on flat ground, 47 when landing one level up, 62 one level down.
const JUMP_UP_TICKS: f32 = 47.0;
const GAP_UP: RangeInclusive<u32> = 32..=40;
const GAP_DOWN: RangeInclusive<u32> = 38..=52;
const PLATFORM_LENGTH: RangeInclusive<u32> = 360..=600;
const CLEAR_AFTER_LANDING: f32 = 60.0;
const CLEAR_BEFORE_EDGE: f32 = 80.0;
const SPACING_EASY: f32 = 95.0;
const SPACING_HARD: f32 = 72.0;
const SPACING_SPREAD: u32 = 50;
const HIGH_ROBOT_TO_POISON: f32 = 36.0;
const WIRE_TO_POISON: f32 = 44.0;
const POISON_TO_WIRE: f32 = 56.0;
/// Room to jump for a key, land, and jump again.
const SPACING_WITH_KEY: u32 = 96;

// Forks: a second way above the ground, reached by a full jump, with more to dodge and to take.
const FORKS_FROM: u32 = 45 * TICKS_PER_SECOND;
const FORK_PROBABILITY: f32 = 0.45;
const FORK_LENGTH: RangeInclusive<u32> = 540..=660;
const UPPER_WAY_FROM: f32 = 110.0;
const UPPER_WAY_TO: f32 = 140.0;
const LOWER_WAY_PROBABILITY: f32 = 0.7;

// The zones also change the ground itself.
const FEATURE_PROBABILITY: f32 = 0.45;
const BEFORE_ICE: RangeInclusive<u32> = 180..=260;
const AFTER_ICE: RangeInclusive<u32> = 220..=340;
const ICE_LENGTH: f32 = 44.0;
/// Much too wide for a jump: hot air carries the player.
const RIDE_GAP: RangeInclusive<u32> = 100..=130;
const MUSHROOM_TO_BANK: f32 = 14.0;
const BANK_LENGTH: f32 = 36.0;
/// From the mushroom to the landing, and a little more.
const BOUNCE_LENGTH: f32 = 70.0;

/// More than any of the usual pieces of ground, in ticks.
const LONGEST_GROUND: u32 = 720;
const BEFORE_FIGHT: f32 = 20.0;
const AFTER_FIGHT: f32 = 60.0;
const FIGHT_POTIONS: u32 = 7;
const TICKS_BETWEEN_POTIONS: f32 = 270.0;

/// The other patterns of a zone are those of the city.
const ZONE_PATTERN_PROBABILITY: f32 = 0.45;

const POTION_PROBABILITY: f32 = 0.35;
const SPECIAL_PROBABILITY: f32 = 0.3;
const AMBER_PROBABILITY: f32 = 0.6;
const KEY_PROBABILITY: f32 = 0.4;
/// More of the first ones: they are picked at random.
const SPECIALS: [PowerUpKind; 6] = [
    PowerUpKind::Shield,
    PowerUpKind::Clock,
    PowerUpKind::Heart,
    PowerUpKind::Shield,
    PowerUpKind::Clock,
    PowerUpKind::Shield,
];

const POISON_SIZE: f32 = 45.0;
const POISON_HEIGHT: f32 = 35.0;
const POISON_STEP: f32 = 50.0;
const ROBOT_SIZE: f32 = 50.0;
const ROBOT_PAIR_STEP: f32 = 60.0;
/// Low robots must be jumped or shot; one can also slide under the middle ones; the high ones
/// pass over a player who stays on the ground.
const LOW_ROBOT: RangeInclusive<u32> = 0..=30;
const MIDDLE_ROBOT: RangeInclusive<u32> = 36..=46;
const HIGH_ROBOT: RangeInclusive<u32> = 60..=99;
const CRYSTAL_WIDTH: f32 = 45.0;
const CRYSTAL_HEIGHT: f32 = 50.0;
const CRYSTAL_STEP: f32 = 52.0;
pub(super) const CRYSTAL_HANGS_AT: f32 = 300.0;
/// Pixels fallen are this much times the square of the ticks.
pub(super) const CRYSTAL_FALL: f32 = 0.25;
/// A crystal is on the ground this long before it reaches the player.
pub(super) const CRYSTAL_LANDS_BEFORE: f32 = 45.0;
const POISON_TO_PLANT: f32 = 50.0;
const WIRE_WIDTH: f32 = 24.0;
/// Between the ground and the end of a wire: enough to slide, not to stand.
const WIRE_GAP: f32 = 36.0;
const WIRE_TOP: f32 = -100.0;
const POWERUP_SIZE: f32 = 50.0;
const POWERUP_HEIGHT: f32 = 36.0;
const AMBER_SIZE: f32 = 26.0;
const AMBER_STEP: f32 = 42.0;
const AMBER_HEIGHT: f32 = 44.0;
const KEY_SIZE: f32 = 50.0;
/// Level with the top of a jump, so that a key cannot be overshot.
const KEY_HEIGHT: f32 = 200.0;

/// Groups of obstacles cleared with a single move, or with two well apart.
#[derive(Clone, Copy, PartialEq)]
enum Pattern {
    Poison,
    LowRobot,
    HighRobot,
    MiddleRobot,
    Wire,
    TwoPoisons,
    HighRobotThenPoison,
    TwoLowRobots,
    ThreePoisons,
    WireThenPoison,
    PoisonThenWire,
    Plant,
    PoisonThenPlant,
    /// Throws the player over a bank of bottles.
    Mushroom,
    Crystal,
    TwoCrystals,
    LowDrone,
    HighDrone,
}

/// The patterns added by each zone after the city.
const ZONE_PATTERNS: [&[Pattern]; ZONES - 1] = [
    &[Pattern::Plant, Pattern::PoisonThenPlant, Pattern::Mushroom],
    &[Pattern::Crystal, Pattern::TwoCrystals],
    &[Pattern::LowDrone, Pattern::HighDrone],
];

/// Each pattern with the difficulty from which it can appear, in increasing order.
const PATTERNS: [(f32, Pattern); 11] = [
    (0.0, Pattern::Poison),
    (0.0, Pattern::LowRobot),
    (0.0, Pattern::HighRobot),
    (0.1, Pattern::TwoPoisons),
    (0.2, Pattern::Wire),
    (0.25, Pattern::HighRobotThenPoison),
    (0.35, Pattern::MiddleRobot),
    (0.4, Pattern::TwoLowRobots),
    (0.5, Pattern::WireThenPoison),
    (0.6, Pattern::ThreePoisons),
    (0.7, Pattern::PoisonThenWire),
];

/// How generous a stretch of ground is.
#[derive(Clone, Copy)]
struct Gifts {
    potion: f32,
    special: f32,
    amber: f32,
    keys: bool,
}

const USUAL_GIFTS: Gifts =
    Gifts { potion: POTION_PROBABILITY, special: SPECIAL_PROBABILITY, amber: AMBER_PROBABILITY, keys: true };
const UPPER_WAY_GIFTS: Gifts = Gifts { potion: 0.5, special: 1.0, amber: 1.0, keys: false };

impl World {
    pub(super) fn prepare_ground(&mut self) {
        while let Some(last) = self.platforms.iter().rev().find(|p| p.kind == PlatformKind::Ground).copied() {
            if last.right() >= WORLD_WIDTH + SPAWN_AHEAD {
                break;
            }
            self.spawn_ground_after(last);
        }
    }

    fn spawn_ground_after(&mut self, last: Platform) {
        let going_up = last.y == GROUND_LEVEL_LOW;
        let boss_arrival = self.next_boss_after(last.right());
        let y = if going_up { GROUND_LEVEL_HIGH } else { GROUND_LEVEL_LOW };
        let feature = self.pick_feature(last.right());

        let riding = feature == Some(3);
        let gap = self.rng.range(match (riding, going_up) {
            (true, _) => RIDE_GAP,
            (false, true) => GAP_UP,
            (false, false) => GAP_DOWN,
        }) as f32;
        let x = last.right() + gap * self.speed;
        if riding {
            self.updrafts.push(Area::new(last.right(), 0.0, x - last.right(), WORLD_HEIGHT));
            self.place_amber_wave(last.right(), x);
        }

        if self.arrival_at(x) + LONGEST_GROUND > boss_arrival {
            self.spawn_arena(x, y, boss_arrival);
        } else if feature == Some(2) {
            self.spawn_ground_with_ice(x, y);
        } else if !going_up && self.is_time_for_a_fork(x) {
            self.spawn_fork(x);
        } else {
            let ground = Platform::ground(x, y, self.rng.range(PLATFORM_LENGTH) as f32 * self.speed);
            self.platforms.push(ground);
            self.fill(ground, USUAL_GIFTS);
        }
    }

    /// The zone whose way of changing the ground is used at `x`, if any.
    fn pick_feature(&mut self, x: f32) -> Option<usize> {
        let zones = self.zones_met_at(x);
        let zone = self.rng.pick(&zones);
        if self.rng.chance(FEATURE_PROBABILITY) {
            zone
        } else {
            None
        }
    }

    /// The zones that add their own surprises at `x`. From the second lap on, they are mixed.
    fn zones_met_at(&self, x: f32) -> Vec<usize> {
        let arrival = self.arrival_at(x);
        if arrival >= LAP_TICKS {
            (1..ZONES).collect()
        } else {
            let zone = ((arrival / ZONE_TICKS) as usize).min(ZONES - 1);
            Vec::from_iter((zone > 0).then_some(zone))
        }
    }

    /// The tick when the next Warden arrives, seen from `x`.
    fn next_boss_after(&self, x: f32) -> u32 {
        let first = ZONES as u32 * ZONE_TICKS;
        let laps = self.arrival_at(x).saturating_sub(first).div_ceil(LAP_TICKS);
        first + laps * LAP_TICKS
    }

    /// A long flat road for the fight, with obstacles only before it, and potions all along.
    fn spawn_arena(&mut self, x: f32, y: f32, boss_arrival: u32) {
        let speed = self.speed.max(speed_after(boss_arrival));
        let before = boss_arrival.saturating_sub(self.arrival_at(x)) as f32;
        let ground = Platform::ground(x, y, (before + BOSS_TICKS as f32 + AFTER_FIGHT) * speed);
        self.platforms.push(ground);
        self.fill(Platform { w: (before - BEFORE_FIGHT).max(0.0) * speed, ..ground }, USUAL_GIFTS);

        let at = |ticks: f32| x + (before + ticks) * speed;
        self.place_power_up(PowerUpKind::Shield, at(0.0), y);
        for index in 0..FIGHT_POTIONS {
            self.place_power_up(PowerUpKind::Potion, at(120.0 + index as f32 * TICKS_BETWEEN_POTIONS), y);
        }
    }

    fn spawn_ground_with_ice(&mut self, x: f32, y: f32) {
        let before = Platform::ground(x, y, self.rng.range(BEFORE_ICE) as f32 * self.speed);
        let ice = Platform {
            kind: PlatformKind::Ice,
            ..Platform::ground(before.right(), y, ICE_LENGTH * self.speed)
        };
        let after = Platform::ground(ice.right(), y, self.rng.range(AFTER_ICE) as f32 * self.speed);
        self.platforms.extend([before, ice, after]);
        self.fill(before, USUAL_GIFTS);
        self.fill(after, USUAL_GIFTS);
    }

    fn is_time_for_a_fork(&mut self, x: f32) -> bool {
        self.arrival_at(x) >= FORKS_FROM && self.rng.chance(FORK_PROBABILITY)
    }

    /// The ground goes on below, almost empty, while the way above has more of everything.
    fn spawn_fork(&mut self, x: f32) {
        let speed = self.speed;
        let length = self.rng.range(FORK_LENGTH) as f32;
        let ground = Platform::ground(x, GROUND_LEVEL_LOW, length * speed);
        let upper = Platform {
            kind: PlatformKind::Upper,
            ..Platform::ground(
                x + UPPER_WAY_FROM * speed,
                GROUND_LEVEL_HIGH,
                (length - UPPER_WAY_FROM - UPPER_WAY_TO) * speed,
            )
        };
        self.platforms.extend([ground, upper]);
        let spots = self.fill(upper, UPPER_WAY_GIFTS);

        // Amber shows the way up.
        self.place_amber_jump(
            upper.x - (JUMP_UP_TICKS - 12.0) * speed,
            GROUND_LEVEL_LOW,
            JUMP_VELOCITY,
            6..=42,
        );

        // Short jumps and slides are enough below: a full jump leads to the way above. What is
        // above must leave room for the short ones.
        let end = upper.right() - CLEAR_AFTER_LANDING * speed;
        for middle in spots.into_iter().filter(|middle| *middle < end) {
            if self.rng.chance(LOWER_WAY_PROBABILITY) {
                if self.rng.chance(0.5) {
                    let top = GROUND_LEVEL_HIGH + PLATFORM_THICKNESS + 1.0;
                    self.place_wire(middle - WIRE_WIDTH / 2.0, GROUND_LEVEL_LOW, top);
                } else {
                    self.place_poison(middle - POISON_SIZE / 2.0, GROUND_LEVEL_LOW);
                }
            }
        }
    }

    /// Adds obstacles and gifts. Returns the places in the middle of two obstacles.
    fn fill(&mut self, platform: Platform, gifts: Gifts) -> Vec<f32> {
        let min_spacing = (SPACING_EASY + (SPACING_HARD - SPACING_EASY) * self.difficulty()) as u32;
        let end = platform.right() - CLEAR_BEFORE_EDGE * self.speed;
        let mut x = platform.x + CLEAR_AFTER_LANDING * self.speed;
        let mut free_spots = Vec::new();
        let mut key_spots = Vec::new();

        while x < end {
            x = self.place_pattern(x, platform.y, end);
            let spacing = self.rng.range(min_spacing..=min_spacing + SPACING_SPREAD);
            let middle = x + spacing as f32 * self.speed / 2.0;
            x += spacing as f32 * self.speed;
            free_spots.push(middle.min(platform.right() - POWERUP_SIZE / 2.0));
            // Never after the last obstacle: the jump for the key could end in the gap.
            if spacing >= SPACING_WITH_KEY && x < end {
                key_spots.push(middle);
            }
        }

        let spots = free_spots.clone();
        let special = self.rng.pick(&SPECIALS);
        for (kind, probability) in [(Some(PowerUpKind::Potion), gifts.potion), (special, gifts.special)] {
            if self.rng.chance(probability) {
                if let (Some(kind), Some(middle)) = (kind, self.take_spot(&mut free_spots)) {
                    self.place_power_up(kind, middle, platform.y);
                }
            }
        }
        for middle in free_spots {
            if self.rng.chance(gifts.amber) {
                self.place_amber_row(middle, platform);
            }
        }

        let with_key = gifts.keys
            && match self.key_supply {
                KeySupply::Endless => self.rng.chance(KEY_PROBABILITY),
                KeySupply::OneFrom(tick) => self.ticks >= tick && self.keys.is_empty(),
                KeySupply::Finished => false,
            };
        if with_key {
            if let Some(middle) = self.rng.pick(&key_spots) {
                let x = middle - KEY_SIZE / 2.0;
                self.keys.push(Area::new(x, platform.y - KEY_HEIGHT, KEY_SIZE, KEY_SIZE));
            }
        }
        spots
    }

    fn take_spot(&mut self, spots: &mut Vec<f32>) -> Option<f32> {
        if spots.is_empty() {
            return None;
        }
        let index = self.rng.range(0..=spots.len() as u32 - 1) as usize;
        Some(spots.remove(index))
    }

    pub(super) fn place_power_up(&mut self, kind: PowerUpKind, middle: f32, ground: f32) {
        let area =
            Area::new(middle - POWERUP_SIZE / 2.0, ground - POWERUP_HEIGHT, POWERUP_SIZE, POWERUP_SIZE);
        self.power_ups.push(PowerUp { kind, area });
    }

    pub(super) fn place_amber(&mut self, center_x: f32, center_y: f32) {
        let half = AMBER_SIZE / 2.0;
        let area = Area::new(center_x - half, center_y - half, AMBER_SIZE, AMBER_SIZE);
        self.power_ups.push(PowerUp { kind: PowerUpKind::Amber, area });
    }

    fn place_amber_row(&mut self, middle: f32, platform: Platform) {
        let count = self.rng.range(3..=5);
        for index in 0..count {
            let x = middle + (index as f32 - (count - 1) as f32 / 2.0) * AMBER_STEP;
            if x > platform.x && x < platform.right() {
                self.place_amber(x, platform.y - AMBER_HEIGHT);
            }
        }
    }

    /// Follows the path of a player who leaves the ground at `x` with this velocity.
    fn place_amber_jump(&mut self, x: f32, ground: f32, velocity: f32, ticks: RangeInclusive<u32>) {
        let step = (AMBER_STEP * 1.4 / self.speed).max(5.0) as usize;
        for tick in ticks.step_by(step) {
            let t = tick as f32;
            let height = -(velocity * t + GRAVITY * t * t / 2.0);
            self.place_amber(x + t * self.speed, ground - STANDING_HEIGHT / 2.0 - height);
        }
    }

    fn place_amber_wave(&mut self, from: f32, to: f32) {
        let step = 11.0 * self.speed;
        let count = ((to - from) / step) as u32;
        for index in 2..count {
            let height = (index as f32 * 0.75).sin() * 55.0;
            self.place_amber(from + index as f32 * step, 215.0 + height);
        }
    }

    /// Adds a random group of obstacles and returns its right edge.
    fn place_pattern(&mut self, x: f32, ground: f32, end: f32) -> f32 {
        let mut pattern = self.pick_pattern(x);
        if pattern == Pattern::Mushroom && x + BOUNCE_LENGTH * self.speed > end {
            pattern = Pattern::Plant; // no room to land
        }
        match pattern {
            Pattern::Poison => self.place_poison(x, ground),
            Pattern::LowRobot => self.place_robot(x, ground, LOW_ROBOT),
            Pattern::HighRobot => self.place_robot(x, ground, HIGH_ROBOT),
            Pattern::MiddleRobot => self.place_robot(x, ground, MIDDLE_ROBOT),
            Pattern::Wire => self.place_wire(x, ground, WIRE_TOP),
            Pattern::TwoPoisons => self.place_poisons(x, ground, 2),
            Pattern::ThreePoisons => self.place_poisons(x, ground, 3),
            Pattern::HighRobotThenPoison => {
                let right = self.place_robot(x, ground, HIGH_ROBOT);
                self.place_poison(right + HIGH_ROBOT_TO_POISON * self.speed, ground)
            }
            Pattern::TwoLowRobots => {
                self.place_robot(x, ground, LOW_ROBOT);
                self.place_robot(x + ROBOT_PAIR_STEP, ground, LOW_ROBOT)
            }
            Pattern::WireThenPoison => {
                let right = self.place_wire(x, ground, WIRE_TOP);
                self.place_poison(right + WIRE_TO_POISON * self.speed, ground)
            }
            Pattern::PoisonThenWire => {
                let right = self.place_poison(x, ground);
                self.place_wire(right + POISON_TO_WIRE * self.speed, ground, WIRE_TOP)
            }
            Pattern::Plant => self.place_plant(x, ground),
            Pattern::PoisonThenPlant => {
                self.place_poison(x, ground);
                self.place_plant(x + POISON_TO_PLANT, ground)
            }
            Pattern::Mushroom => {
                let area = Area::new(x, ground - MUSHROOM_HEIGHT, MUSHROOM_WIDTH, MUSHROOM_HEIGHT);
                self.mushrooms.push(area);
                let bottles = (BANK_LENGTH * self.speed / POISON_STEP) as u32;
                self.place_poisons(x + MUSHROOM_TO_BANK * self.speed, ground, bottles);
                self.place_amber_jump(x, ground, BOUNCE_VELOCITY, 10..=52);
                x + BOUNCE_LENGTH * self.speed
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
        let zones = self.zones_met_at(x);
        if self.rng.chance(ZONE_PATTERN_PROBABILITY) {
            if let Some(pattern) =
                self.rng.pick(&zones).and_then(|zone| self.rng.pick(ZONE_PATTERNS[zone - 1]))
            {
                return pattern;
            }
        }

        let difficulty = self.difficulty();
        let unlocked = PATTERNS.iter().filter(|(from, _)| difficulty >= *from).count();
        PATTERNS[self.rng.range(0..=unlocked as u32 - 1) as usize].1
    }

    /// The tick when the player will be at `x`.
    fn arrival_at(&self, x: f32) -> u32 {
        self.ticks + self.ticks_to_player(x) as u32
    }

    fn ticks_to_player(&self, x: f32) -> f32 {
        let distance = x - self.player.right();
        // The game speeds up on the way: what matters is the average speed.
        let arrival = self.ticks + (distance / self.speed) as u32;
        let average = (self.speed + self.speed.max(speed_after(arrival))) / 2.0;
        distance / average
    }

    fn place(&mut self, kind: ObstacleKind, area: Area) -> f32 {
        self.obstacles.push(Obstacle::new(kind, area));
        area.right()
    }

    fn place_plant(&mut self, x: f32, ground: f32) -> f32 {
        self.place(ObstacleKind::Plant, Area::new(x, ground - PLANT_HEIGHT, PLANT_WIDTH, PLANT_HEIGHT))
    }

    fn place_crystal(&mut self, x: f32, ground: f32) -> f32 {
        let area = Area::new(x, ground - CRYSTAL_HEIGHT, CRYSTAL_WIDTH, CRYSTAL_HEIGHT);
        self.place(ObstacleKind::Crystal, area)
    }

    /// Hangs from `top`, and ends just above the ground.
    fn place_wire(&mut self, x: f32, ground: f32, top: f32) -> f32 {
        self.place(ObstacleKind::Wire, Area::new(x, top, WIRE_WIDTH, ground - WIRE_GAP - top))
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
        self.place(ObstacleKind::Poison, Area::new(x, ground - POISON_HEIGHT, POISON_SIZE, POISON_SIZE))
    }

    fn place_poisons(&mut self, x: f32, ground: f32, count: u32) -> f32 {
        (0..count).fold(x, |_, index| self.place_poison(x + index as f32 * POISON_STEP, ground))
    }

    fn place_robot(&mut self, x: f32, ground: f32, altitude: RangeInclusive<u32>) -> f32 {
        let altitude = self.rng.range(altitude) as f32;
        self.place(ObstacleKind::Robot, Area::new(x, ground - ROBOT_SIZE - altitude, ROBOT_SIZE, ROBOT_SIZE))
    }
}
