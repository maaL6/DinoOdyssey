//! Tests of the ground ahead: every level must be possible, varied, and the same for everybody.

mod common;

use common::*;
use dino_odyssey::world::*;

const HIGH_JUMP: u32 = 60;

/// Runs along a level that cannot hurt, and calls `look` after each tick.
fn explore(seed: u64, ticks: u32, mut look: impl FnMut(&World)) {
    let mut world = World::new(seed);
    for _ in 0..ticks {
        world.obstacles.retain(|o| o.area.x > world.player.right() + 40.0);
        world.tick();
        keep_alive(&mut world);
        look(&world);
    }
}

/// A flat road with this piece of ground 100 pixels ahead of the player.
fn road_with(piece: Platform) -> World {
    let mut world = flat_world();
    let x = world.player.right() + 100.0;
    world.platforms = vec![
        Platform::ground(0.0, GROUND_LEVEL_LOW, x),
        Platform { x, ..piece },
        Platform::ground(x + piece.w, GROUND_LEVEL_LOW, 1e6),
    ];
    world
}

/// A player with perfect foresight who never shoots must never be forced to take a hit,
/// and must always have a humanly possible window for the right move.
#[test]
fn every_level_can_be_dodged() {
    for seed in 1..=30 {
        let mut world = World::new(seed);
        if let Err(problem) = play_perfectly(&mut world, 7 * MINUTE) {
            panic!("seed {seed}, {problem}");
        }
    }
}

// --- wires -------------------------------------------------------------------------------

#[test]
fn wires_ask_for_a_slide() {
    let wire = Area::new(400.0, -100.0, 24.0, GROUND_LEVEL_LOW - 36.0 + 100.0);
    let clears = |how: Option<Move>| {
        (0..60).any(|wait| {
            let mut world = flat_world();
            world.obstacles = vec![Obstacle::new(ObstacleKind::Wire, wire)];
            safe_for(&mut world, wait)
                && how.is_none_or(|how| make_move(&mut world, how))
                && safe_for(&mut world, 60)
        })
    };
    assert!(clears(Some(Move::Slide)));
    assert!(!clears(None) && !clears(Some(Move::Jump)) && !clears(Some(Move::ShortJump)));
}

#[test]
fn wires_appear_once_the_player_has_warmed_up() {
    let mut first = [0; 10];
    for (first, seed) in first.iter_mut().zip(1..) {
        explore(seed, 2 * MINUTE, |world| {
            let seen = world.obstacles.iter().any(|o| o.kind == ObstacleKind::Wire && o.area.x < WORLD_WIDTH);
            if seen && *first == 0 {
                *first = world.ticks();
            }
        });
    }
    assert!(first.iter().all(|&tick| tick > 15 * TICKS_PER_SECOND && tick < 2 * MINUTE), "{first:?}");
}

// --- mushrooms ---------------------------------------------------------------------------

#[test]
fn a_mushroom_throws_the_player_higher_than_a_jump() {
    let top = |start: fn(&mut World)| {
        let mut world = flat_world();
        start(&mut world);
        (0..HIGH_JUMP).fold(f32::INFINITY, |top, _| {
            world.tick();
            top.min(world.player.y)
        })
    };
    let jump = top(World::press_jump);
    let bounce = top(|world| {
        world.mushrooms = vec![Area::new(world.player.right() + 1.0, GROUND_LEVEL_LOW - 30.0, 54.0, 30.0)];
    });
    assert!(bounce < jump - 30.0 && bounce > 0.0, "{bounce} and {jump}");
}

#[test]
fn a_mushroom_tells_when_it_throws_the_player_once() {
    let mut world = flat_world();
    world.mushrooms = vec![Area::new(world.player.right() + 1.0, GROUND_LEVEL_LOW - 30.0, 54.0, 30.0)];
    let bounces = (0..50).flat_map(|_| world.tick()).filter(|event| *event == Event::Bounce);
    assert_eq!(bounces.count(), 1);
}

// --- ice ---------------------------------------------------------------------------------

fn icy_road() -> World {
    road_with(Platform {
        kind: PlatformKind::Ice,
        ..Platform::ground(0.0, GROUND_LEVEL_LOW, 44.0 * START_SPEED)
    })
}

#[test]
fn ice_breaks_under_a_player_who_stays_on_it() {
    let mut world = icy_road();
    let events: Vec<Event> = (0..200).flat_map(|_| world.tick()).collect();
    let when = |wanted: fn(&Event) -> bool| events.iter().position(wanted);
    let cracked = when(|event| matches!(event, Event::IceCracked(_)));
    let broken = when(|event| matches!(event, Event::IceBroken(_)));
    assert!(cracked.is_some() && cracked < broken, "{events:?}");
    assert!(world.dead);
}

#[test]
fn ice_leaves_time_to_jump_after_the_first_crack() {
    let safe = (0..60).filter(|&wait| {
        let mut world = icy_road();
        while !world.tick().iter().any(|event| matches!(event, Event::IceCracked(_))) {}
        safe_for(&mut world, wait) && make_move(&mut world, Move::Jump) && safe_for(&mut world, 60)
    });
    let safe = safe.count();
    assert!((20..=36).contains(&safe), "{safe} ticks");
}

// --- hot air -----------------------------------------------------------------------------

/// A gap of `ticks` with hot air in it.
fn windy_road(ticks: f32) -> World {
    let mut world = flat_world();
    let x = world.player.right() + 50.0;
    let gap = ticks * world.speed;
    world.platforms =
        vec![Platform::ground(0.0, GROUND_LEVEL_LOW, x), Platform::ground(x + gap, GROUND_LEVEL_LOW, 1e6)];
    world.updrafts = vec![Area::new(x, 0.0, gap, WORLD_HEIGHT)];
    world
}

#[test]
fn hot_air_carries_a_player_who_holds_the_jump_key() {
    let ride = |late: u32| {
        let mut world = windy_road(130.0);
        let mut events = Vec::new();
        for _ in 0..220 {
            let in_the_air = !world.on_ground;
            if in_the_air && world.is_in_hot_air() && world.ticks() > 12 + late {
                world.press_jump();
            }
            events.extend(world.tick());
            assert!(world.player.y >= 0.0, "it stays on the screen");
        }
        assert!(events.iter().filter(|event| **event == Event::Ride).count() <= 1);
        !world.dead
    };
    assert!(ride(0));
    assert!(ride(30), "even half a second late");
    assert!(!ride(500), "but not without the key");
}

#[test]
fn hot_air_waits_in_the_last_zone_only_at_first() {
    let (mut rides, mut early) = (0, 0);
    for seed in 1..=20 {
        let mut seen = false;
        explore(seed, ZONES as u32 * ZONE_TICKS - 1, |world| {
            let in_sight = world.updrafts.iter().any(|area| area.x < world.player.x);
            rides += u32::from(in_sight && !seen);
            early += u32::from(in_sight && world.zone() < 3);
            seen = in_sight;
        });
    }
    assert!(rides >= 15, "{rides} rides");
    assert_eq!(early, 0);
}

// --- forks -------------------------------------------------------------------------------

#[test]
fn the_way_above_is_reached_by_a_full_jump_only() {
    let end = |how: Option<Move>| {
        let mut world = flat_world();
        world
            .platforms
            .push(Platform { kind: PlatformKind::Upper, ..Platform::ground(0.0, GROUND_LEVEL_HIGH, 1e6) });
        assert!(how.is_none_or(|how| make_move(&mut world, how)));
        world.tick();
        world.player.bottom()
    };
    assert_eq!(end(Some(Move::Jump)), GROUND_LEVEL_HIGH);
    assert_eq!(end(Some(Move::ShortJump)), GROUND_LEVEL_LOW);
    assert_eq!(end(None), GROUND_LEVEL_LOW);
}

/// Jumps to the way above as soon as there is one.
#[test]
fn both_ways_of_a_fork_can_be_followed() {
    let (mut above, mut below) = (0, 0);
    for seed in 1..=40 {
        let mut world = World::new(seed);
        while world.ticks() < 4 * MINUTE {
            let next = world.ticks() + 1;
            play_perfectly(&mut world, next).unwrap_or_else(|problem| panic!("seed {seed}, {problem}"));

            let entrance = |p: &&Platform| {
                let distance = p.x - world.player.right();
                p.kind == PlatformKind::Upper
                    && distance > 30.0 * world.speed
                    && distance < 34.0 * world.speed
            };
            let Some(upper) = world.platforms.iter().find(entrance).copied() else { continue };
            if !world.on_ground {
                continue;
            }
            let after = world.ticks() + ((upper.right() - world.player.x) / world.speed) as u32 + 40;

            let mut climbing = world.clone();
            assert!(make_move(&mut climbing, Move::Jump), "seed {seed}: the entrance is not clear");
            assert_eq!(climbing.player.bottom(), GROUND_LEVEL_HIGH, "seed {seed}");
            play_perfectly(&mut climbing, after)
                .unwrap_or_else(|problem| panic!("above, seed {seed}, {problem}"));
            above += 1;

            // Without the way above, the one below must be possible alone.
            let mut staying = world.clone();
            staying.platforms.retain(|p| p.kind != PlatformKind::Upper);
            play_perfectly(&mut staying, after)
                .unwrap_or_else(|problem| panic!("below, seed {seed}, {problem}"));
            below += 1;
            while world.ticks() < after - 45 {
                let next = world.ticks() + 1;
                play_perfectly(&mut world, next).unwrap();
            }
        }
    }
    assert!(above >= 40 && below >= 40, "{above} forks");
}

#[test]
fn the_way_above_gives_more() {
    let (mut above, mut below) = (0, 0);
    for seed in 1..=20 {
        let mut seen_at = 0.0;
        explore(seed, 4 * MINUTE, |world| {
            let Some(upper) = world.platforms.iter().find(|p| p.kind == PlatformKind::Upper) else { return };
            let start = world.distance + f64::from(upper.x);
            if (start - seen_at).abs() < 100.0 || upper.x < 200.0 {
                return;
            }
            seen_at = start;
            for item in
                world.power_ups.iter().filter(|item| item.area.x > upper.x && item.area.x < upper.right())
            {
                if item.area.bottom() <= GROUND_LEVEL_HIGH + 20.0 {
                    above += 1;
                } else {
                    below += 1;
                }
            }
        });
    }
    assert!(above > 100 && below == 0, "{above} above, {below} below");
}

// --- power-ups ---------------------------------------------------------------------------

#[test]
fn special_power_ups_are_rare_but_regular() {
    let mut seen = [0; 5];
    for seed in 1..=20 {
        explore(seed, 5 * MINUTE, |world| {
            for item in &world.power_ups {
                if item.area.x >= 400.0 && item.area.x - world.speed < 400.0 {
                    seen[item.kind as usize] += 1;
                }
            }
        });
    }
    let every = |kind: PowerUpKind| 20 * 300 / seen[kind as usize].max(1);
    assert!(
        (20..70).contains(&every(PowerUpKind::Shield)),
        "a shield every {} s",
        every(PowerUpKind::Shield)
    );
    assert!((35..100).contains(&every(PowerUpKind::Clock)), "a clock every {} s", every(PowerUpKind::Clock));
    assert!((70..200).contains(&every(PowerUpKind::Heart)), "a heart every {} s", every(PowerUpKind::Heart));
}

/// Everybody gets the same daily level, however they play.
#[test]
fn the_level_does_not_depend_on_the_player() {
    let run = |player: fn(&mut World)| {
        let mut world = World::new(9);
        let mut ground = Vec::new();
        for _ in 0..6 * MINUTE {
            player(&mut world);
            world.tick();
            keep_alive(&mut world);
            let last = world.platforms.last().unwrap();
            let end = (world.distance + f64::from(last.right())).round();
            if ground.last().is_none_or(|(_, before): &(f32, f64)| (end - before).abs() > 50.0) {
                ground.push((last.y, end));
            }
        }
        ground
    };
    let quiet = run(|_| {});
    let busy = run(|world| {
        world.energy = ROAR_ENERGY;
        world.press_roar();
        world.ammo = 5;
        world.press_shoot();
        world.press_jump();
    });
    assert_eq!(quiet.len(), busy.len());
    for (a, b) in quiet.iter().zip(&busy) {
        assert!(a.0 == b.0 && (a.1 - b.1).abs() < 5.0, "{a:?} and {b:?}");
    }
}
