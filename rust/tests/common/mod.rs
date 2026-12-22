//! What several tests need.
#![allow(dead_code)] // each test file only uses a part of it

use dino_odyssey::world::*;

pub const MINUTE: u32 = 60 * TICKS_PER_SECOND;

/// One endless empty platform, so a test controls everything on it.
pub fn flat_world() -> World {
    let mut world = World::new(1);
    world.platforms = vec![Platform::ground(0.0, GROUND_LEVEL_LOW, 1e6)];
    world.obstacles.clear();
    world.power_ups.clear();
    world.keys.clear();
    world.tick();
    world
}

pub fn poison_at(x: f32) -> Obstacle {
    Obstacle::new(ObstacleKind::Poison, Area::new(x, GROUND_LEVEL_LOW - 35.0, 45.0, 45.0))
}

pub fn robot_at(x: f32) -> Obstacle {
    Obstacle::new(ObstacleKind::Robot, Area::new(x, GROUND_LEVEL_LOW - 50.0, 50.0, 50.0))
}

/// A shield must not hide a hit that could not be avoided.
pub fn hurts(events: &[Event]) -> bool {
    [Event::Hurt, Event::ShieldBroken, Event::Death].iter().any(|hit| events.contains(hit))
}

pub fn jumps(events: &[Event]) -> bool {
    events.contains(&Event::Jump)
}

/// Runs without dying, so long sessions can be inspected.
pub fn keep_alive(world: &mut World) {
    world.hearts = MAX_HEARTS;
    world.dead = false;
    if world.player.bottom() > GROUND_LEVEL_LOW {
        world.player.y = GROUND_LEVEL_LOW - world.player.h;
        world.velocity_y = 0.0;
    }
}

pub fn safe_for(world: &mut World, ticks: u32) -> bool {
    (0..ticks).all(|_| !hurts(&world.tick()))
}

pub fn power_up(kind: PowerUpKind, area: Area) -> PowerUp {
    PowerUp { kind, area }
}

pub fn potion(area: Area) -> PowerUp {
    power_up(PowerUpKind::Potion, area)
}

/// A tick of a player who does nothing, except staying in the middle of hot air.
pub fn drive(world: &mut World) -> Vec<Event> {
    if world.is_in_hot_air() {
        if world.player.y > 190.0 {
            world.press_jump();
        } else {
            world.release_jump();
        }
    }
    world.tick()
}

pub fn drives_safely(world: &mut World, ticks: u32) -> bool {
    (0..ticks).all(|_| !hurts(&drive(world)))
}

/// What a player can do to dodge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Jump,
    ShortJump,
    Slide,
}

/// How long the player of these tests slides.
const SLIDE_TICKS: u32 = 30;
/// How long everything must stay safe after a move.
const SAFE_AFTER: u32 = 10;
/// How far ahead a player looks: enough to see a fall coming.
const LOOKAHEAD: u32 = 50;
/// Moves must work for at least this many ticks in a row: about 0.13 s.
pub const HUMAN_WINDOW: usize = 8;

/// Makes a move until its end. Returns whether it was safe.
pub fn make_move(world: &mut World, how: Move) -> bool {
    match how {
        Move::Jump | Move::ShortJump => {
            world.press_jump();
            if hurts(&drive(world)) {
                return false;
            }
            if how == Move::ShortJump {
                world.release_jump();
            }
            while !world.on_ground {
                if hurts(&drive(world)) {
                    return false;
                }
            }
            world.release_jump();
            true
        }
        Move::Slide => {
            world.press_down();
            let safe = drives_safely(world, SLIDE_TICKS);
            world.release_down();
            safe
        }
    }
}

/// Plays without ever being hit, or explains why it is impossible for a human. The player never
/// shoots nor roars.
pub fn play_perfectly(world: &mut World, until: u32) -> Result<(), String> {
    while world.ticks() < until {
        if !world.on_ground || drives_safely(&mut world.clone(), LOOKAHEAD) {
            if hurts(&drive(world)) {
                return Err(format!("tick {}: unavoidable hit", world.ticks()));
            }
            continue;
        }

        let mut windows: [(Move, Vec<u32>); 3] =
            [Move::Jump, Move::ShortJump, Move::Slide].map(|how| (how, Vec::new()));
        let mut running = world.clone();
        for wait in 0..LOOKAHEAD {
            for (how, waits) in &mut windows {
                let mut probe = running.clone();
                if make_move(&mut probe, *how) && drives_safely(&mut probe, SAFE_AFTER) {
                    waits.push(wait);
                }
            }
            if hurts(&drive(&mut running)) {
                break;
            }
        }
        let (how, waits) = windows.iter().max_by_key(|(_, waits)| waits.len()).unwrap();
        if waits.len() < HUMAN_WINDOW {
            let near: Vec<_> = world.obstacles.iter().take(3).map(|o| (o.kind, o.area)).collect();
            let sizes: Vec<_> = windows.iter().map(|(how, waits)| (how, waits.len())).collect();
            return Err(format!("tick {}: windows {sizes:?}, before {near:?}", world.ticks()));
        }
        drives_safely(world, waits[waits.len() / 2]);
        make_move(world, *how);
    }
    Ok(())
}
