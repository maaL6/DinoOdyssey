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
    Obstacle::new(ObstacleKind::Poison, Area::new(x, GROUND_LEVEL_LOW - 35.0, 45.0, 45.0))
}

fn robot_at(x: f32) -> Obstacle {
    Obstacle::new(ObstacleKind::Robot, Area::new(x, GROUND_LEVEL_LOW - 50.0, 50.0, 50.0))
}

fn hurts(events: &[Event]) -> bool {
    events.contains(&Event::Hurt) || events.contains(&Event::Death)
}

fn jumps(events: &[Event]) -> bool {
    events.contains(&Event::Jump)
}

fn takes_key(events: &[Event]) -> bool {
    events.contains(&Event::Key)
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
    (0..ticks).all(|_| !hurts(&world.tick()))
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
fn speed_keeps_rising_for_five_minutes() {
    let mut world = World::new(1);
    let mut speeds = vec![world.speed];
    for _ in 0..7 {
        for _ in 0..MINUTE {
            world.tick();
            keep_alive(&mut world);
        }
        speeds.push(world.speed);
    }
    assert!(speeds[..6].windows(2).all(|pair| pair[1] > pair[0] + 0.5), "{speeds:?}");
    assert_eq!(speeds[7], MAX_SPEED);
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
    assert!(!jumps(&world.tick()));
    assert!(world.velocity_y > 0.0);
}

#[test]
fn can_still_jump_just_after_an_edge() {
    let mut world = world_falling_off_an_edge(COYOTE_TICKS - 2);
    world.press_jump();
    assert!(jumps(&world.tick()));
    assert!(world.velocity_y < 0.0);
}

#[test]
fn cannot_jump_twice() {
    let mut world = flat_world();
    world.press_jump();
    assert!(jumps(&world.tick()));
    for _ in 0..30 {
        world.press_jump();
        assert!(!jumps(&world.tick()));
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
    assert!((0..JUMP_BUFFER_TICKS).any(|_| jumps(&world.tick())));
}

#[test]
fn falling_into_a_gap_is_fatal() {
    let mut world = world_falling_off_an_edge(1);
    let died = (0..2 * TICKS_PER_SECOND).any(|_| world.tick().contains(&Event::Death));
    assert!(world.dead && died);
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
    assert!(!world.tick().contains(&Event::Shoot));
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
    let mut world = flat_world();
    assert_eq!(world.tick(), []);
    world.press_jump();
    assert_eq!(world.tick(), [Event::Jump]);
    while !world.on_ground {
        assert!(world.velocity_y < 14.0);
        let events = world.tick();
        assert_eq!(events.contains(&Event::Land), world.on_ground);
    }

    let mut world = flat_world();
    world.ammo = 1;
    world.press_shoot();
    assert_eq!(world.tick(), [Event::Shoot]);

    let mut world = flat_world();
    world.power_ups = vec![world.player];
    assert_eq!(world.tick(), [Event::PowerUp]);

    let mut world = flat_world();
    world.keys = vec![world.player];
    assert_eq!(world.tick(), [Event::Key]);

    let mut world = flat_world();
    world.obstacles = vec![poison_at(world.player.x)];
    assert_eq!(world.tick(), [Event::Hurt]);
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

    assert!((0..40).all(|_| !takes_key(&running.tick())));

    jumping.press_jump();
    assert!((0..40).any(|_| takes_key(&jumping.tick())));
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
        for obstacle in world.obstacles.iter().filter(|o| {
            let step = speed + o.own_speed;
            o.area.x >= 400.0 && o.area.x - step < 400.0
        }) {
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
    for seed in 1..=30 {
        let mut world = World::new(seed);
        let mut tick = 0;
        while tick < 7 * MINUTE {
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
                        taken |= takes_key(&events);
                        if hurts(&events) {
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

// --- jumping higher or lower -------------------------------------------------------------

/// Presses jump, lets go after `held` ticks, and returns the greatest height reached.
fn jump_height(held: u32) -> f32 {
    let mut world = flat_world();
    world.press_jump();
    let mut top = world.player.y;
    for tick in 0..80 {
        if tick == held {
            world.release_jump();
        }
        world.tick();
        top = top.min(world.player.y);
    }
    assert!(world.on_ground);
    GROUND_LEVEL_LOW - world.player.h - top
}

#[test]
fn holding_jump_longer_goes_higher() {
    let heights = [0, 6, 10, 40].map(jump_height);
    assert!(heights.windows(2).all(|pair| pair[1] > pair[0] + 15.0), "{heights:?}");
    assert!(heights[3] > 190.0, "a full jump is as high as before: {heights:?}");
}

#[test]
fn releasing_while_falling_changes_nothing() {
    let mut world = world_falling_off_an_edge(3);
    let mut same = world.clone();
    world.release_jump();
    world.tick();
    same.tick();
    assert_eq!(world.velocity_y, same.velocity_y);
}

fn jump_over(kind: ObstacleKind, width: f32, height: f32, held: u32) -> bool {
    (0..60).any(|wait| {
        let mut world = flat_world();
        let area = Area::new(world.player.right() + 250.0, GROUND_LEVEL_LOW - height, width, height);
        world.obstacles = vec![Obstacle::new(kind, area)];
        if !safe_for(&mut world, wait) {
            return false;
        }
        world.press_jump();
        safe_for(&mut world, held) && {
            world.release_jump();
            safe_for(&mut world, 100)
        }
    })
}

#[test]
fn a_short_tap_clears_a_bottle_but_not_a_plant() {
    assert!(jump_over(ObstacleKind::Poison, 45.0, 35.0, 1));
    assert!(!jump_over(ObstacleKind::Plant, PLANT_WIDTH, PLANT_HEIGHT, 1));
    assert!(jump_over(ObstacleKind::Plant, PLANT_WIDTH, PLANT_HEIGHT, 20));
}

/// Holds the jump key for some ticks, as the game does, and counts the jumps.
fn jumps_when_held_for(ticks: u32) -> usize {
    let mut world = World::new(1);
    world.press_jump();
    let mut jumps = 0;
    for tick in 0..90 {
        if tick < ticks {
            world.hold_jump();
        } else {
            world.release_jump();
        }
        jumps += world.tick().iter().filter(|event| **event == Event::Jump).count();
    }
    jumps
}

#[test]
fn letting_go_just_before_landing_does_not_jump_again() {
    for ticks in 1..=55 {
        assert_eq!(jumps_when_held_for(ticks), 1, "held for {ticks} ticks");
    }
}

#[test]
fn holding_the_key_jumps_again_on_landing() {
    assert_eq!(jumps_when_held_for(70), 2);
}

// --- zones -------------------------------------------------------------------------------

/// The kinds of obstacles that reach the player in each zone of the first lap.
fn kinds_by_zone() -> [Vec<ObstacleKind>; ZONES] {
    let mut kinds: [Vec<ObstacleKind>; ZONES] = Default::default();
    for seed in 1..=10 {
        let mut world = World::new(seed);
        // The last tick would already belong to the second lap.
        for _ in 1..ZONES as u32 * ZONE_TICKS {
            world.tick();
            keep_alive(&mut world);
            for obstacle in world.obstacles.iter().filter(|o| o.area.x < world.player.x) {
                let seen = &mut kinds[world.zone()];
                if !seen.contains(&obstacle.kind) {
                    seen.push(obstacle.kind);
                }
            }
        }
    }
    kinds
}

#[test]
fn every_zone_brings_its_own_obstacle() {
    let kinds = kinds_by_zone();
    let own = [ObstacleKind::Plant, ObstacleKind::Crystal, ObstacleKind::Drone];
    assert!(own.iter().all(|kind| !kinds[0].contains(kind)), "{:?}", kinds[0]);
    for (zone, kind) in own.iter().enumerate() {
        assert!(kinds[zone + 1].contains(kind), "no {kind:?} in zone {}", zone + 1);
    }
}

#[test]
fn zones_follow_one_another_and_start_again() {
    let mut world = World::new(3);
    let mut entered = Vec::new();
    for _ in 0..ZONES as u32 * ZONE_TICKS + 10 {
        for event in world.tick() {
            if let Event::ZoneEntered(zone) = event {
                entered.push(zone);
            }
        }
        keep_alive(&mut world);
    }
    assert_eq!(entered, [1, 2, 3, 0]);
}

#[test]
fn crystals_land_long_before_they_reach_the_player() {
    let mut landed = 0;
    for seed in 1..=5 {
        let mut world = World::new(seed);
        for _ in 0..4 * ZONE_TICKS {
            for event in world.tick() {
                if let Event::CrystalLanded(area) = event {
                    landed += 1;
                    let ticks = (area.x - world.player.right()) / world.speed;
                    assert!((30.0..60.0).contains(&ticks), "landed {ticks} ticks away");
                    assert!(area.x < WORLD_WIDTH, "landed out of sight");
                    let on_ground = world.platforms.iter().any(|p| p.y == area.bottom());
                    assert!(on_ground, "stopped at {}", area.bottom());
                }
            }
            keep_alive(&mut world);
        }
    }
    assert!(landed > 20, "only {landed} crystals");
}

#[test]
fn drones_fly_faster_than_the_ground_moves() {
    let mut world = flat_world();
    let mut drone = robot_at(700.0);
    drone.kind = ObstacleKind::Drone;
    drone.own_speed = DRONE_SPEED;
    world.obstacles = vec![drone, poison_at(700.0)];
    for _ in 0..10 {
        world.tick();
    }
    let lead = world.obstacles[1].area.x - world.obstacles[0].area.x;
    assert!((lead - 10.0 * DRONE_SPEED).abs() < 0.1, "{lead} px ahead");
}

#[test]
fn drones_can_be_shot_but_plants_and_crystals_cannot() {
    for (kind, shot) in
        [(ObstacleKind::Drone, true), (ObstacleKind::Plant, false), (ObstacleKind::Crystal, false)]
    {
        let mut world = flat_world();
        world.ammo = 1;
        let area = Area::new(world.player.x + 150.0, GROUND_LEVEL_LOW - 50.0, 45.0, 50.0);
        world.obstacles = vec![Obstacle::new(kind, area)];
        world.press_shoot();
        let destroyed =
            (0..15).any(|_| world.tick().iter().any(|event| matches!(event, Event::Destroyed { .. })));
        assert_eq!(destroyed, shot, "{kind:?}");
    }
}

// --- combos ------------------------------------------------------------------------------

/// Shoots `robots` one after the other and returns the points each one gave.
fn shoot_robots(world: &mut World, robots: u32, pause: u32) -> Vec<u32> {
    let mut points = Vec::new();
    for _ in 0..robots {
        world.ammo = 1;
        world.obstacles = vec![robot_at(world.player.x + 60.0)];
        world.press_shoot();
        for _ in 0..pause {
            for event in world.tick() {
                if let Event::Destroyed { points: given, .. } = event {
                    points.push(given);
                }
            }
        }
    }
    points
}

#[test]
fn successes_in_a_row_multiply_the_points() {
    let points = shoot_robots(&mut flat_world(), 7, 30);
    let expected = [1, 2, 3, 4, 5, 5, 5].map(|combo: u32| combo.min(MAX_COMBO) * ROBOT_POINTS);
    assert_eq!(points, expected);
}

#[test]
fn a_combo_ends_after_a_while_or_with_a_hit() {
    let mut world = flat_world();
    assert_eq!(shoot_robots(&mut world, 2, COMBO_TICKS + 5), [ROBOT_POINTS, ROBOT_POINTS]);

    let mut world = flat_world();
    shoot_robots(&mut world, 2, 10);
    assert_eq!(world.combo, 2);
    world.obstacles = vec![poison_at(world.player.x)];
    world.tick();
    assert_eq!(world.combo, 0);
}

/// Jumps over a bottle, leaving `wait` ticks before the jump, and counts the near misses.
fn near_misses_after(wait: u32) -> Option<u32> {
    let mut world = flat_world();
    world.obstacles = vec![poison_at(world.player.right() + 150.0)];
    if !safe_for(&mut world, wait) {
        return None;
    }
    world.press_jump();
    safe_for(&mut world, 80).then_some(world.near_misses)
}

#[test]
fn dodging_by_very_little_is_rewarded() {
    let results: Vec<u32> = (0..40).filter_map(near_misses_after).collect();
    assert_eq!(results.last(), Some(&1), "the latest possible jump: {results:?}");
    assert!(results.contains(&0), "a comfortable jump: {results:?}");
}

#[test]
fn standing_under_a_robot_is_not_a_near_miss() {
    let mut world = flat_world();
    let mut robot = robot_at(world.player.right() + 50.0);
    robot.area.y = world.player.y - robot.area.h - 5.0;
    world.obstacles = vec![robot];
    assert!(safe_for(&mut world, 60));
    assert_eq!(world.near_misses, 0);
}

#[test]
fn passing_through_an_obstacle_while_protected_is_not_a_near_miss() {
    let mut world = flat_world();
    world.obstacles = vec![poison_at(world.player.x), poison_at(world.player.right() + 60.0)];
    world.tick();
    world.press_jump();
    for _ in 0..60 {
        world.tick();
    }
    assert_eq!(world.near_misses, 0);
}

// --- keys --------------------------------------------------------------------------------

#[test]
fn a_memory_key_comes_once_the_run_is_long_enough() {
    const FROM: u32 = 40 * TICKS_PER_SECOND;
    for seed in 1..=10 {
        let mut world = World::with_memory_key(seed, FROM);
        let mut first_seen = None;
        for tick in 0..2 * MINUTE {
            world.tick();
            keep_alive(&mut world);
            if first_seen.is_none() && world.keys.iter().any(|key| key.x < WORLD_WIDTH) {
                first_seen = Some(tick);
            }
        }
        let seen = first_seen.expect("no key at all");
        assert!((FROM..FROM + 40 * TICKS_PER_SECOND).contains(&seen), "seed {seed}: tick {seen}");
    }
}

#[test]
fn a_missed_memory_key_comes_back_but_a_taken_one_does_not() {
    let mut world = World::with_memory_key(2, 0);
    let mut missed = 0;
    for _ in 0..2 * MINUTE {
        world.tick();
        keep_alive(&mut world);
        missed += world.keys.iter().filter(|key| key.x < 0.0 && key.x >= -world.speed).count();
    }
    assert!(missed >= 3, "only {missed} keys offered");

    world.keys = vec![world.player];
    assert!(takes_key(&world.tick()));
    for _ in 0..2 * MINUTE {
        world.tick();
        keep_alive(&mut world);
        assert!(world.keys.is_empty());
    }
}

/// Needed for the daily level: everybody must get the same one, however they play.
#[test]
fn the_level_does_not_depend_on_what_the_player_does() {
    let mut quiet = World::new(9);
    let mut busy = World::new(9);
    for tick in 0..3 * MINUTE {
        if tick % 70 == 0 {
            busy.press_jump();
            busy.press_shoot();
        }
        quiet.tick();
        busy.tick();
        keep_alive(&mut quiet);
        keep_alive(&mut busy);
        assert_eq!(quiet.platforms, busy.platforms);
        let ahead = |world: &World| world.keys.iter().filter(|key| key.x > 700.0).count();
        assert_eq!(ahead(&quiet), ahead(&busy));
    }
}

#[test]
fn obstacles_do_not_become_rarer_as_the_game_speeds_up() {
    // Obstacles that arrive closer than this are cleared with a single jump.
    const SAME_JUMP: u32 = 45;
    let mut groups = [0; 7];
    for seed in 1..=40 {
        let mut world = World::new(seed);
        let mut last_arrival = 0;
        for tick in 0..7 * MINUTE {
            let ahead = |world: &World| world.obstacles.iter().filter(|o| o.area.x >= world.player.x).count();
            let before = ahead(&world);
            world.tick();
            keep_alive(&mut world);
            // They only leave this count by reaching the player: new ones appear off screen.
            if ahead(&world) < before {
                if tick - last_arrival > SAME_JUMP {
                    groups[(tick / MINUTE) as usize] += 1;
                }
                last_arrival = tick;
            }
        }
    }
    for minute in 2..groups.len() {
        assert!(groups[minute] * 100 >= groups[1] * 95, "minute {minute}: {groups:?}");
    }
}
