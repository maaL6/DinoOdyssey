//! Tests of sliding, roaring, power-ups and the powers of the skins.

mod common;

use common::*;
use dino_odyssey::world::*;

fn hanging_at(x: f32) -> Obstacle {
    Obstacle::new(ObstacleKind::Robot, Area::new(x, GROUND_LEVEL_LOW - 86.0, 50.0, 50.0))
}

fn ticks_in_the_air(world: &mut World) -> u32 {
    (1..500)
        .find(|_| {
            world.tick();
            world.on_ground
        })
        .unwrap()
}

// --- sliding -----------------------------------------------------------------------------

#[test]
fn sliding_makes_the_player_lower_with_the_feet_on_the_ground() {
    let mut world = flat_world();
    world.press_down();
    assert_eq!(world.tick(), [Event::Slide]);
    assert!(world.sliding && world.on_ground);
    assert_eq!((world.player.h, world.player.bottom()), (SLIDING_HEIGHT, GROUND_LEVEL_LOW));

    assert!((0..100).all(|_| world.tick().is_empty()), "holding the key slides on, and says it once");
    assert!(world.sliding);

    world.release_down();
    world.tick();
    assert!(!world.sliding);
    assert_eq!((world.player.h, world.player.bottom()), (STANDING_HEIGHT, GROUND_LEVEL_LOW));
}

#[test]
fn a_very_short_press_still_slides_for_a_moment() {
    let mut world = flat_world();
    world.press_down();
    world.release_down();
    let sliding = (0..100).filter(|_| {
        world.tick();
        world.sliding
    });
    assert_eq!(sliding.count() as u32, SHORTEST_SLIDE_TICKS);
}

#[test]
fn sliding_passes_under_what_hits_a_standing_player() {
    let mut standing = flat_world();
    standing.obstacles = vec![hanging_at(300.0)];
    let mut sliding = standing.clone();
    assert!(!safe_for(&mut standing, 80));

    sliding.press_down();
    assert!(safe_for(&mut sliding, 80));
    assert!(sliding.obstacles.is_empty(), "it was passed");
}

#[test]
fn the_player_does_not_stand_up_into_an_obstacle() {
    let mut world = flat_world();
    world.press_down();
    world.tick();
    world.obstacles = vec![hanging_at(world.player.x - 10.0)];
    world.release_down();
    assert!(safe_for(&mut world, 60));
    assert!(!world.sliding, "it stands up once the obstacle is behind");
}

#[test]
fn jumping_ends_a_slide() {
    let mut world = flat_world();
    world.press_down();
    world.tick();
    world.press_jump();
    assert_eq!(world.tick(), [Event::Jump]);
    assert!(!world.sliding);
    assert_eq!(world.player.h, STANDING_HEIGHT);
}

#[test]
fn pressing_down_in_the_air_lands_sooner() {
    let mut normal = flat_world();
    normal.press_jump();
    (0..20).for_each(|_| drop(normal.tick()));
    let mut diving = normal.clone();
    diving.press_down();
    let (slow, fast) = (ticks_in_the_air(&mut normal), ticks_in_the_air(&mut diving));
    assert!(fast * 2 < slow, "{fast} ticks instead of {slow}");
    diving.tick();
    assert!(diving.sliding, "it goes on with a slide while the key is held");
}

// --- roar --------------------------------------------------------------------------------

#[test]
fn successes_give_energy() {
    let mut world = flat_world();
    world.ammo = 1;
    world.obstacles = vec![robot_at(world.player.right() + 30.0)];
    world.press_shoot();
    while world.machines_destroyed == 0 {
        world.tick();
    }
    assert_eq!(world.energy, MACHINE_ENERGY);

    world.keys = vec![world.player];
    world.tick();
    assert_eq!(world.energy, MACHINE_ENERGY + KEY_ENERGY);

    world.energy = ROAR_ENERGY - 1;
    world.keys = vec![world.player];
    world.tick();
    assert_eq!(world.energy, ROAR_ENERGY, "never more than a roar takes");
}

#[test]
fn a_close_call_gives_energy() {
    let latest_jump = (0..40).rev().find_map(|wait| {
        let mut world = flat_world();
        world.obstacles = vec![poison_at(world.player.right() + 150.0)];
        let running = safe_for(&mut world, wait);
        world.press_jump();
        (running && safe_for(&mut world, 80)).then_some(world)
    });
    let world = latest_jump.expect("some jump clears the bottle");
    assert_eq!((world.near_misses, world.energy), (1, NEAR_MISS_ENERGY));
}

#[test]
fn a_roar_sweeps_the_screen_and_takes_all_the_energy() {
    let mut world = flat_world();
    world.obstacles = vec![poison_at(260.0), robot_at(500.0), poison_at(WORLD_WIDTH + 100.0)];
    world.energy = ROAR_ENERGY;
    let score = world.score();
    world.press_roar();
    let events = world.tick();
    assert_eq!(events[0], Event::Roar);
    assert_eq!(events.iter().filter(|e| matches!(e, Event::Destroyed { .. })).count(), 2);
    assert_eq!(world.obstacles.len(), 1, "what is not on the screen yet stays");
    assert_eq!((world.energy, world.machines_destroyed), (0, 1));
    assert!(world.score() >= score + ROBOT_POINTS + ROAR_POINTS);
    assert_eq!(world.combo, 0, "a roar is not a success in a row");
}

#[test]
fn there_is_no_roar_without_enough_energy() {
    let mut world = flat_world();
    world.obstacles = vec![poison_at(500.0)];
    world.energy = ROAR_ENERGY - 1;
    world.press_roar();
    assert!(world.tick().is_empty());
    assert_eq!((world.obstacles.len(), world.energy), (1, ROAR_ENERGY - 1));

    world.energy = ROAR_ENERGY;
    assert!(world.tick().is_empty(), "an early press is forgotten");
}

// --- power-ups ---------------------------------------------------------------------------

fn take(world: &mut World, kind: PowerUpKind) {
    world.power_ups = vec![power_up(kind, world.player)];
    assert_eq!(world.tick(), [Event::PowerUp(kind)]);
    assert!(world.power_ups.is_empty());
}

#[test]
fn a_shield_takes_one_hit() {
    let mut world = flat_world();
    take(&mut world, PowerUpKind::Shield);
    assert!(world.shield);
    assert_eq!(world.ammo, 0);

    world.combo = 3;
    world.combo_ticks = 100;
    world.obstacles = vec![poison_at(world.player.x)];
    assert_eq!(world.tick(), [Event::ShieldBroken]);
    assert_eq!((world.shield, world.hearts, world.combo), (false, MAX_HEARTS, 3));

    world.obstacles = vec![poison_at(world.player.x)];
    assert!(world.tick().is_empty(), "there is time to get out");
    world.invincible_ticks = 0;
    world.obstacles = vec![poison_at(world.player.x)];
    assert_eq!(world.tick(), [Event::Hurt]);
}

#[test]
fn a_heart_heals_or_gives_points() {
    let mut world = flat_world();
    world.hearts = 1;
    take(&mut world, PowerUpKind::Heart);
    assert_eq!(world.hearts, 2);

    world.hearts = MAX_HEARTS;
    let score = world.score();
    take(&mut world, PowerUpKind::Heart);
    assert_eq!(world.hearts, MAX_HEARTS);
    assert!(world.score() >= score + HEART_POINTS);
}

#[test]
fn a_clock_slows_time_for_a_while_without_changing_the_rules() {
    let mut world = flat_world();
    let mut same = world.clone();
    assert_eq!(world.time_scale(), 1.0);
    take(&mut world, PowerUpKind::Clock);
    same.tick();
    assert_eq!(world.time_scale(), SLOW_TIME_SCALE);
    for _ in 0..SLOW_TICKS {
        world.tick();
        same.tick();
    }
    assert_eq!(world.time_scale(), 1.0);
    assert_eq!((world.distance, world.score()), (same.distance, same.score()));
}

#[test]
fn amber_gives_a_little_of_everything() {
    let mut world = flat_world();
    let score = world.score();
    take(&mut world, PowerUpKind::Amber);
    assert_eq!((world.energy, world.ammo), (AMBER_ENERGY, 0));
    assert!(world.score() >= score + AMBER_POINTS);
}

// --- powers ------------------------------------------------------------------------------

#[test]
fn a_loud_voice_starts_with_half_a_roar() {
    assert_eq!(World::new(1).energy, 0);
    assert_eq!(World::new(1).with_power(Power::LoudVoice).energy, ROAR_ENERGY / 2);
}

#[test]
fn an_extra_shot_comes_with_each_potion() {
    let mut world = flat_world().with_power(Power::ExtraShot);
    take(&mut world, PowerUpKind::Potion);
    assert_eq!(world.ammo, AMMO_PER_POTION + 1);
}

#[test]
fn gliding_only_changes_a_fall_with_the_key_held() {
    let jump = |power, held: bool| {
        let mut world = flat_world().with_power(power);
        world.press_jump();
        (0..28).for_each(|_| drop(world.tick()));
        if !held {
            world.release_jump();
        }
        ticks_in_the_air(&mut world)
    };
    assert_eq!(jump(Power::Glide, false), jump(Power::None, false));
    let (glide, fall) = (jump(Power::Glide, true), jump(Power::None, true));
    assert!((fall + 5..fall + 15).contains(&glide), "{glide} ticks instead of {fall}");
}

#[test]
fn a_magnet_takes_power_ups_from_a_distance() {
    let above = |world: &World| Area { y: world.player.y - 90.0, ..world.player };
    let mut world = flat_world();
    world.power_ups = vec![potion(above(&world))];
    assert!(world.tick().is_empty());
    world.power = Power::Magnet;
    assert_eq!(world.tick(), [Event::PowerUp(PowerUpKind::Potion)]);
}

// --- several keys at once ----------------------------------------------------------------

#[test]
fn down_wins_over_a_jump_key_that_stays_held() {
    let mut world = flat_world();
    world.press_jump();
    let mut slid = 0;
    for tick in 0..200 {
        world.hold_jump();
        if tick == 20 {
            world.press_down();
        }
        world.tick();
        slid += u32::from(world.sliding);
    }
    assert!(slid > 150, "{slid} ticks of sliding");

    world.press_jump();
    assert!(jumps(&world.tick()), "but a new press jumps out of the slide");
}

#[test]
fn a_key_held_since_a_pause_counts_in_the_air() {
    let top = |held: bool| {
        let mut world = flat_world();
        world.press_jump();
        world.tick();
        world.release_jump();
        if held {
            world.hold_jump();
        }
        (0..60).fold(f32::INFINITY, |top, _| {
            world.tick();
            top.min(world.player.y)
        })
    };
    assert!(top(true) < top(false) - 50.0);
}

#[test]
fn shots_leave_from_the_same_height_during_a_slide() {
    let height = |sliding: bool| {
        let mut world = flat_world();
        if sliding {
            world.press_down();
            world.tick();
        }
        world.ammo = 1;
        world.press_shoot();
        world.tick();
        world.bullets[0].area.y
    };
    assert_eq!(height(true), height(false));
}

// --- things on the way above -------------------------------------------------------------

/// A flat road with a way above it.
fn two_ways() -> World {
    let mut world = flat_world();
    world
        .platforms
        .push(Platform { kind: PlatformKind::Upper, ..Platform::ground(0.0, GROUND_LEVEL_HIGH, 1e6) });
    world
}

#[test]
fn a_mushroom_is_out_of_reach_from_the_way_below() {
    let bounces = |feet: f32, y: f32| {
        (20..140).any(|distance| {
            let mut world = two_ways();
            world.player.y = feet - world.player.h;
            let x = world.player.right() + distance as f32;
            world.mushrooms = vec![Area::new(x, y - MUSHROOM_HEIGHT, MUSHROOM_WIDTH, MUSHROOM_HEIGHT)];
            world.press_jump();
            world.tick();
            world.release_jump(); // a short jump
            (0..60).flat_map(|_| world.tick()).any(|event| event == Event::Bounce)
        })
    };
    assert!(bounces(GROUND_LEVEL_LOW, GROUND_LEVEL_LOW));
    assert!(bounces(GROUND_LEVEL_HIGH, GROUND_LEVEL_HIGH));
    assert!(!bounces(GROUND_LEVEL_LOW, GROUND_LEVEL_HIGH));
}

#[test]
fn a_wire_below_the_way_above_is_not_a_close_call() {
    for x in 200..500 {
        let mut world = two_ways();
        world.player.y = GROUND_LEVEL_HIGH - world.player.h;
        let wire = Area::new(x as f32, GROUND_LEVEL_HIGH + 6.0, 24.0, 58.0);
        world.obstacles = vec![Obstacle::new(ObstacleKind::Wire, wire)];
        world.press_jump();
        world.tick();
        (0..80).for_each(|_| drop(world.tick()));
        assert_eq!((world.near_misses, world.energy), (0, 0), "at {x}");
    }
}
