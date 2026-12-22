//! Tests of the game rules, with the same expectations as the C++ version.

use dino_odyssey::world::*;

const MINUTE: u32 = 60 * TICKS_PER_SECOND;

/// One endless empty platform, so a test controls everything on it.
fn flat_world() -> World {
    let mut world = World::new(1);
    world.platforms = vec![Platform { x: 0.0, y: GROUND_LEVEL_LOW, w: 1e6 }];
    world.obstacles.clear();
    world.power_ups.clear();
    world.keys.clear();
    world.tick();
    world
}

fn poison_at(x: f32) -> Obstacle {
    Obstacle { kind: ObstacleKind::Poison, area: Area::new(x, GROUND_LEVEL_LOW - 35.0, 45.0, 45.0) }
}

fn robot_at(x: f32) -> Obstacle {
    Obstacle { kind: ObstacleKind::Robot, area: Area::new(x, GROUND_LEVEL_LOW - 50.0, 50.0, 50.0) }
}

/// Runs without dying, so long sessions can be inspected.
fn keep_alive(world: &mut World) {
    world.hearts = MAX_HEARTS;
    world.dead = false;
    if world.player.bottom() > GROUND_LEVEL_LOW {
        world.player.y = GROUND_LEVEL_LOW - world.player.h;
        world.velocity_y = 0.0;
    }
}

fn safe_for(world: &mut World, ticks: u32) -> bool {
    (0..ticks).all(|_| {
        let events = world.tick();
        !events.hurt && !events.death
    })
}

#[test]
fn only_spawns_what_is_about_to_be_seen() {
    let mut world = World::new(1);
    for _ in 0..5 * MINUTE {
        world.tick();
        keep_alive(&mut world);
        assert!(world.platforms.len() <= 5, "{} platforms alive", world.platforms.len());
        assert!(world.obstacles.len() <= 40, "{} obstacles alive", world.obstacles.len());
    }
}

#[test]
fn speed_changes_apply_to_ground_already_spawned() {
    let mut world = flat_world();
    world.obstacles = vec![poison_at(700.0)];
    world.speed = 8.0;
    let (ground, poison) = (world.platforms[0].x, world.obstacles[0].area.x);
    world.tick();
    assert!((ground - world.platforms[0].x - 8.0).abs() < 0.1);
    assert!((poison - world.obstacles[0].area.x - 8.0).abs() < 0.1);
}

#[test]
fn speed_rises_to_the_cap() {
    let mut world = World::new(1);
    for _ in 0..MINUTE {
        world.tick();
        keep_alive(&mut world);
    }
    assert!(world.speed > START_SPEED + 1.0 && world.speed < MAX_SPEED, "speed {}", world.speed);
    for _ in 0..4 * MINUTE {
        world.tick();
        keep_alive(&mut world);
    }
    assert_eq!(world.speed, MAX_SPEED);
}

fn world_falling_off_an_edge(ticks_after_edge: u32) -> World {
    let mut world = flat_world();
    world.platforms = vec![
        Platform { x: 0.0, y: GROUND_LEVEL_LOW, w: world.player.x + 1.0 },
        Platform { x: 5000.0, y: GROUND_LEVEL_LOW, w: 1e6 },
    ];
    while world.on_ground {
        world.tick();
    }
    for _ in 1..ticks_after_edge {
        world.tick();
    }
    world
}

#[test]
fn cannot_jump_in_mid_air() {
    let mut world = world_falling_off_an_edge(COYOTE_TICKS + 2);
    world.press_jump();
    assert!(!world.tick().jump);
    assert!(world.velocity_y > 0.0);
}

#[test]
fn can_still_jump_just_after_an_edge() {
    let mut world = world_falling_off_an_edge(COYOTE_TICKS - 2);
    world.press_jump();
    assert!(world.tick().jump);
    assert!(world.velocity_y < 0.0);
}

#[test]
fn cannot_jump_twice() {
    let mut world = flat_world();
    world.press_jump();
    assert!(world.tick().jump);
    for _ in 0..30 {
        world.press_jump();
        assert!(!world.tick().jump);
    }
}

#[test]
fn a_jump_pressed_just_before_landing_counts() {
    let mut world = flat_world();
    world.press_jump();
    world.tick();
    while world.velocity_y < 0.0 || world.player.bottom() < GROUND_LEVEL_LOW - 30.0 {
        world.tick();
    }
    assert!(!world.on_ground);
    world.press_jump();
    assert!((0..JUMP_BUFFER_TICKS).any(|_| world.tick().jump));
}

#[test]
fn falling_into_a_gap_is_fatal() {
    let mut world = world_falling_off_an_edge(1);
    let mut events = Events::default();
    for _ in 0..2 * TICKS_PER_SECOND {
        events |= world.tick();
    }
    assert!(world.dead && events.death);
}

#[test]
fn a_hit_costs_one_heart_then_protects() {
    let mut world = flat_world();
    world.obstacles = vec![poison_at(world.player.x + 60.0), poison_at(world.player.x + 120.0)];
    for _ in 0..40 {
        world.tick();
    }
    assert_eq!(world.hearts, MAX_HEARTS - 1);
    assert!(world.invincible_ticks > 0);
}

#[test]
fn separate_hits_are_fatal_in_the_end() {
    let mut world = flat_world();
    for _ in 0..MAX_HEARTS {
        assert!(!world.dead);
        world.obstacles = vec![poison_at(world.player.x)];
        for _ in 0..=INVINCIBLE_TICKS {
            world.tick();
        }
    }
    assert!(world.dead);
    assert_eq!(world.hearts, 0);
}

#[test]
fn bullets_destroy_robots_only() {
    let mut world = flat_world();
    world.ammo = 2;
    world.obstacles = vec![poison_at(world.player.x + 150.0), robot_at(world.player.x + 230.0)];
    let score = world.score();
    world.press_shoot();
    for _ in 0..20 {
        world.tick();
    }
    assert_eq!(world.obstacles.len(), 1);
    assert_eq!(world.obstacles[0].kind, ObstacleKind::Poison);
    assert_eq!(world.ammo, 1);
    assert!(world.score() >= score + ROBOT_POINTS);
}

#[test]
fn bullets_stop_at_their_range() {
    let mut world = flat_world();
    world.ammo = 1;
    world.press_shoot();
    world.tick();
    let start = world.bullets[0].area.x;
    let mut furthest = start;
    while let Some(bullet) = world.bullets.first() {
        furthest = bullet.area.x;
        world.tick();
    }
    assert!((furthest - start - BULLET_RANGE).abs() <= BULLET_SPEED, "flew {}", furthest - start);
}

#[test]
fn cannot_shoot_without_ammo() {
    let mut world = flat_world();
    world.press_shoot();
    assert!(!world.tick().shoot);
    assert!(world.bullets.is_empty());
    assert_eq!(world.ammo, 0);
}

#[test]
fn power_ups_add_ammo_up_to_the_limit() {
    let mut world = flat_world();
    for expected in [3, 6, 9, 10, 10] {
        world.power_ups = vec![world.player];
        world.tick();
        assert_eq!(world.ammo, expected);
    }
}

#[test]
fn every_action_reports_its_event() {
    let none = Events::default();

    let mut world = flat_world();
    assert_eq!(world.tick(), none);
    world.press_jump();
    assert_eq!(world.tick(), Events { jump: true, ..none });

    let mut world = flat_world();
    world.ammo = 1;
    world.press_shoot();
    assert_eq!(world.tick(), Events { shoot: true, ..none });

    let mut world = flat_world();
    world.power_ups = vec![world.player];
    assert_eq!(world.tick(), Events { pickup: true, ..none });

    let mut world = flat_world();
    world.keys = vec![world.player];
    assert_eq!(world.tick(), Events { key: true, ..none });

    let mut world = flat_world();
    world.obstacles = vec![poison_at(world.player.x)];
    assert_eq!(world.tick(), Events { hurt: true, ..none });
}

#[test]
fn score_grows_with_distance() {
    let (mut slow, mut fast) = (flat_world(), flat_world());
    fast.speed = 2.0 * START_SPEED;
    for _ in 0..700 {
        slow.tick();
        fast.tick();
    }
    assert!(slow.score().abs_diff(700 / TICKS_PER_POINT) <= 5, "score {}", slow.score());
    assert!(fast.score() as f32 > slow.score() as f32 * 1.8, "score {}", fast.score());
}

#[test]
fn keys_need_a_jump() {
    let mut running = flat_world();
    running.keys = vec![Area::new(running.player.x + 100.0, GROUND_LEVEL_LOW - 200.0, 50.0, 50.0)];
    let mut jumping = running.clone();
    let score = jumping.score();

    assert!((0..40).all(|_| !running.tick().key));

    jumping.press_jump();
    assert!((0..40).any(|_| jumping.tick().key));
    assert!(jumping.keys.is_empty());
    assert!(jumping.score() >= score + KEY_POINTS);
}

#[test]
fn power_ups_and_keys_stand_over_free_ground() {
    let mut seen = 0;
    for seed in 1..=10 {
        let mut world = World::new(seed);
        for _ in 0..3 * MINUTE {
            world.tick();
            keep_alive(&mut world);
            for item in world.power_ups.iter().chain(&world.keys).filter(|item| item.x > 0.0) {
                seen += 1;
                let supported =
                    world.platforms.iter().any(|p| item.x >= p.x && item.right() <= p.right() + 0.1);
                assert!(supported, "over a gap, seed {seed}");
                assert!(
                    world.obstacles.iter().all(|o| !o.area.overlaps(item)),
                    "in an obstacle, seed {seed}"
                );
            }
        }
    }
    assert!(seen > 0);
}

#[derive(Default)]
struct Census {
    robots: u32,
    power_ups: u32,
    keys: u32,
    arrivals: Vec<u32>,
}

fn count_spawns(seed: u64, ticks: u32) -> Census {
    let mut census = Census::default();
    let mut world = World::new(seed);
    for tick in 0..ticks {
        // Everything passes x=400 exactly once, whatever the current speed.
        let speed = world.speed;
        let crosses = |area: &Area| area.x >= 400.0 && area.x - speed < 400.0;
        for obstacle in world.obstacles.iter().filter(|o| crosses(&o.area)) {
            census.arrivals.push(tick);
            if obstacle.kind == ObstacleKind::Robot {
                census.robots += 1;
            }
        }
        census.power_ups += world.power_ups.iter().filter(|p| crosses(p)).count() as u32;
        census.keys += world.keys.iter().filter(|k| crosses(k)).count() as u32;
        world.tick();
        keep_alive(&mut world);
        world.player.y = -1000.0; // out of reach, so nothing is collected or hit
        world.velocity_y = 0.0;
    }
    census
}

#[test]
fn ammo_is_scarcer_than_robots() {
    let (mut robots, mut ammo) = (0, 0);
    for seed in 1..=10 {
        let census = count_spawns(seed, 3 * MINUTE);
        robots += census.robots;
        ammo += census.power_ups * AMMO_PER_POWERUP;
    }
    assert!(ammo < robots && ammo * 3 > robots, "{ammo} ammo for {robots} robots");
}

#[test]
fn keys_are_rare_but_regular() {
    let keys: u32 = (1..=20).map(|seed| count_spawns(seed, 3 * MINUTE).keys).sum();
    let seconds = 20.0 * 180.0 / keys as f32;
    assert!((18.0..40.0).contains(&seconds), "one key every {seconds} s");
}

#[test]
fn obstacles_come_often_and_without_a_monotonous_rhythm() {
    let (mut repeats, mut total) = (0, 0);
    for seed in 1..=5 {
        let arrivals = count_spawns(seed, 3 * MINUTE).arrivals;
        let seconds = 180.0 / arrivals.len() as f32;
        assert!(seconds < 2.2, "one obstacle every {seconds} s");
        for three in arrivals.windows(3) {
            total += 1;
            if (three[2] - three[1]).abs_diff(three[1] - three[0]) <= 2 {
                repeats += 1;
            }
        }
    }
    assert!(repeats * 5 < total, "{repeats} of {total} gaps repeat the previous one");
}

fn jump_is_safe(world: &World) -> bool {
    let mut world = world.clone();
    world.press_jump();
    loop {
        if !safe_for(&mut world, 1) {
            return false;
        }
        if world.on_ground {
            return safe_for(&mut world, 10);
        }
    }
}

/// A player with perfect foresight who never shoots must never be forced to take a hit,
/// and must always have a humanly possible window to press jump.
#[test]
fn every_level_can_be_dodged() {
    const LOOKAHEAD: u32 = 50;
    for seed in 1..=40 {
        let mut world = World::new(seed);
        let mut tick = 0;
        while tick < 4 * MINUTE {
            if world.on_ground && !safe_for(&mut world.clone(), LOOKAHEAD) {
                let mut takeoffs = Vec::new();
                let mut probe = world.clone();
                for wait in 0..LOOKAHEAD {
                    if jump_is_safe(&probe) {
                        takeoffs.push(wait);
                    }
                    if !safe_for(&mut probe, 1) {
                        break;
                    }
                }
                assert!(
                    takeoffs.len() >= 8,
                    "seed {seed}, tick {tick}: jump window of {} ticks",
                    takeoffs.len()
                );
                let wait = takeoffs[takeoffs.len() / 2];
                assert!(safe_for(&mut world, wait));
                tick += wait;
                world.press_jump();
            }
            assert!(safe_for(&mut world, 1), "seed {seed}, tick {tick}: unavoidable hit");
            tick += 1;
        }
    }
}

/// Whenever a key comes near a player running on the ground, some jump must take it safely.
#[test]
fn every_key_can_be_taken_safely() {
    let mut offered = 0;
    for seed in 1..=60 {
        let mut world = World::new(seed);
        for tick in 0..3 * MINUTE {
            let distance = world.keys.first().map(|key| key.x - world.player.right());
            if world.on_ground && distance.is_some_and(|d| d > 0.0 && d < 30.0 * world.speed) {
                offered += 1;
                let mut probe = world.clone();
                let reachable = (0..50).any(|_| {
                    let mut jump = probe.clone();
                    jump.press_jump();
                    let mut taken = false;
                    let landed = loop {
                        let events = jump.tick();
                        taken |= events.key;
                        if events.hurt || events.death {
                            break false;
                        }
                        if jump.on_ground {
                            break true;
                        }
                    };
                    probe.tick();
                    landed && taken && safe_for(&mut jump, 10)
                });
                assert!(reachable, "seed {seed}, tick {tick}");
                world.keys.clear();
            }
            world.tick();
            keep_alive(&mut world);
        }
    }
    assert!(offered >= 200, "only {offered} keys seen");
}

#[test]
fn the_same_seed_gives_the_same_level() {
    let run = |seed| {
        let mut world = World::new(seed);
        for _ in 0..MINUTE {
            world.tick();
            keep_alive(&mut world);
        }
        (world.platforms, world.obstacles)
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7), run(8));
}

#[test]
fn same_game_speed_on_every_display() {
    for hertz in [30, 60, 75, 144, 240] {
        let mut step = FixedStep::default();
        let ticks: u32 = (0..10 * hertz).map(|_| step.advance(1.0 / f64::from(hertz))).sum();
        assert!(ticks.abs_diff(10 * TICKS_PER_SECOND) <= 1, "{ticks} ticks in 10 s at {hertz} Hz");
    }
}

#[test]
fn a_long_hitch_does_not_fast_forward() {
    assert!(FixedStep::default().advance(5.0) <= 15);
}
