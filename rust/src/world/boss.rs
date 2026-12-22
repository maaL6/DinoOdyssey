//! The Warden, a huge machine that ends each lap.

use super::*;

/// How long it takes to come, and to leave.
const ARRIVAL_TICKS: u32 = 90;
const DEPARTURE_TICKS: u32 = 60;
const HOVERS_AT: f32 = 600.0;
const FAR_AWAY: f32 = 900.0;
const SIZE: f32 = 150.0;
/// Low enough for the shots of a player on the ground.
const ABOVE_GROUND: f32 = 40.0;
const BOBBING: f32 = 10.0;

const FIRST_SHOT: u32 = 130;
const TICKS_BETWEEN_SHOTS: RangeInclusive<u32> = 64..=100;
const AIMING_TICKS: u32 = 36;
const PLASMA_SIZE: f32 = 38.0;
/// Between the ground and a high shot: enough to slide, not to stand.
const HIGH_SHOT: f32 = 34.0;

const REWARD_STEP: f32 = 56.0;

/// Where a shot goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// To jump over.
    Low,
    /// To slide under.
    High,
}

#[derive(Clone, Debug)]
pub struct Boss {
    pub area: Area,
    pub health: u32,
    pub full_health: u32,
    /// Where the next shot will go, once it is known.
    pub aim: Option<Aim>,
    /// How long since it arrived.
    pub ticks: u32,
    ground: f32,
    next_shot: u32,
    /// Its own, because the fight depends on the player and the rest of the level must not.
    rng: Rng,
}

impl Boss {
    /// Where the next shot will appear, once it is known.
    pub fn next_shot(&self) -> Option<Area> {
        self.aim.map(|aim| self.shot(aim))
    }

    fn shot(&self, aim: Aim) -> Area {
        let above_ground = if aim == Aim::Low { 0.0 } else { HIGH_SHOT };
        let y = self.ground - PLASMA_SIZE - above_ground;
        Area::new(self.area.x - PLASMA_SIZE / 2.0, y, PLASMA_SIZE, PLASMA_SIZE)
    }
}

impl World {
    /// The Warden comes when the last zone has lasted as long as the others.
    pub(super) fn update_boss(&mut self, events: &mut Vec<Event>) {
        let in_lap = self.ticks % LAP_TICKS;
        if in_lap == ZONES as u32 * ZONE_TICKS {
            self.boss = Some(self.new_boss());
            events.push(Event::BossArrived);
        }
        let Some(boss) = &mut self.boss else { return };
        if in_lap == 0 {
            self.boss = None;
            events.push(Event::BossLeft);
            return;
        }

        boss.ticks += 1;
        let time_left = BOSS_TICKS.saturating_sub(boss.ticks);
        let arrived = (boss.ticks as f32 / ARRIVAL_TICKS as f32).min(1.0);
        let present = arrived.min(time_left as f32 / DEPARTURE_TICKS as f32).min(1.0);
        let eased = present * (2.0 - present);
        boss.area.x = FAR_AWAY + (HOVERS_AT - FAR_AWAY) * eased;
        boss.area.y = boss.ground - ABOVE_GROUND - SIZE + (boss.ticks as f32 * 0.05).sin() * BOBBING;

        if time_left < DEPARTURE_TICKS {
            boss.aim = None;
            return;
        }
        if boss.ticks + AIMING_TICKS == boss.next_shot {
            boss.aim = Some(if boss.rng.chance(0.5) { Aim::Low } else { Aim::High });
        }
        if boss.ticks == boss.next_shot {
            boss.next_shot += boss.rng.range(TICKS_BETWEEN_SHOTS);
            if let Some(aim) = boss.aim.take() {
                let area = boss.shot(aim);
                let plasma =
                    Obstacle { own_speed: PLASMA_SPEED, ..Obstacle::new(ObstacleKind::Plasma, area) };
                self.obstacles.push(plasma);
                events.push(Event::BossShot(aim));
            }
        }
    }

    fn new_boss(&mut self) -> Boss {
        // The road of the fight is by far the longest. The player may still be over the gap before it.
        let road = self.platforms.iter().max_by(|a, b| a.w.total_cmp(&b.w));
        let ground = road.map_or(GROUND_LEVEL_LOW, |road| road.y);
        let health = FIRST_BOSS_HEALTH + BOSS_HEALTH_PER_LAP * (self.ticks / LAP_TICKS);
        Boss {
            area: Area::new(FAR_AWAY, ground - ABOVE_GROUND - SIZE, SIZE, SIZE),
            health,
            full_health: health,
            aim: None,
            ticks: 0,
            ground,
            next_shot: FIRST_SHOT,
            rng: Rng(self.seed ^ u64::from(self.ticks)),
        }
    }

    pub(super) fn shoot_boss(&mut self, events: &mut Vec<Event>) {
        let Some(boss) = &self.boss else { return };
        let target = boss.area;
        let before = self.bullets.len();
        self.bullets.retain(|bullet| !bullet.area.overlaps(&target));
        for _ in 0..before - self.bullets.len() {
            self.gain_energy(BOSS_HIT_ENERGY);
            self.score_success(BOSS_HIT_POINTS);
            self.hurt_boss(1, events);
        }
    }

    /// The sooner the victory, the longer the reward: it goes on until the end of the road.
    fn cover_road_with_amber(&mut self, from: f32, ground: f32) {
        let end =
            self.platforms.iter().find(|p| p.x <= from && p.right() > from).map_or(from, Platform::right);
        let mut x = from;
        while x < end {
            // Waves, with some parts to jump for.
            let height = 95.0 - 60.0 * ((x - from) * 0.0075).cos();
            self.place_amber(x, ground - height);
            x += REWARD_STEP;
        }
    }

    pub(super) fn hurt_boss(&mut self, damage: u32, events: &mut Vec<Event>) {
        let Some(boss) = &mut self.boss else { return };
        boss.health = boss.health.saturating_sub(damage);
        let (area, ground) = (boss.area, boss.ground);
        if boss.health > 0 {
            events.push(Event::BossHit(area));
            return;
        }

        self.boss = None;
        self.bosses_defeated += 1;
        self.points += f64::from(BOSS_POINTS);
        self.hearts = (self.hearts + 1).min(MAX_HEARTS);
        self.energy = ROAR_ENERGY;
        self.obstacles.retain(|obstacle| obstacle.kind != ObstacleKind::Plasma);
        self.cover_road_with_amber(area.x, ground);
        events.push(Event::BossDefeated(area));
    }
}
