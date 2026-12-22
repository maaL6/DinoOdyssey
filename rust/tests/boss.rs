//! Tests of the Warden, the machine waiting at the end of each lap.

mod common;

use common::*;
use dino_odyssey::world::*;

const FIGHT_FROM: u32 = ZONES as u32 * ZONE_TICKS;

/// Plays until the Warden is there.
fn fight(seed: u64) -> World {
    let mut world = World::new(seed);
    play_perfectly(&mut world, FIGHT_FROM).unwrap_or_else(|problem| panic!("seed {seed}, {problem}"));
    assert!(world.boss.is_some());
    world
}

/// Ticks on without being hurt, while `player` acts, and returns what happened.
fn watch(world: &mut World, ticks: u32, mut player: impl FnMut(&mut World)) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        player(world);
        events.extend(world.tick());
        keep_alive(world);
    }
    events
}

fn count(events: &[Event], wanted: fn(&Event) -> bool) -> usize {
    events.iter().filter(|event| wanted(event)).count()
}

#[test]
fn the_warden_comes_at_the_end_of_each_lap_and_leaves() {
    let mut world = World::new(5);
    let mut visits = Vec::new();
    for _ in 0..2 * LAP_TICKS + 10 {
        for event in world.tick() {
            match event {
                Event::BossArrived => visits.push(("arrived", world.ticks())),
                Event::BossLeft => visits.push(("left", world.ticks())),
                _ => {}
            }
        }
        keep_alive(&mut world);
    }
    let expected = [
        ("arrived", FIGHT_FROM),
        ("left", LAP_TICKS),
        ("arrived", LAP_TICKS + FIGHT_FROM),
        ("left", 2 * LAP_TICKS),
    ];
    assert_eq!(visits, expected);
    assert_eq!(world.bosses_defeated, 0);
}

#[test]
fn the_fight_stays_in_the_last_zone() {
    let world = fight(5);
    assert_eq!((world.zone(), world.zones_entered()), (ZONES - 1, ZONES as u32 - 1));
}

#[test]
fn the_road_is_flat_and_empty_during_the_fight() {
    for seed in 1..=20 {
        let mut world = fight(seed);
        let road = *world.platforms.iter().find(|p| p.x < 0.0 && p.right() > WORLD_WIDTH).unwrap();
        while world.ticks() < LAP_TICKS {
            world.tick();
            keep_alive(&mut world);
            assert_eq!((world.on_ground, world.player.bottom()), (true, road.y), "seed {seed}");
            let mut others = world.obstacles.iter().filter(|o| o.kind != ObstacleKind::Plasma);
            assert!(others.all(|o| o.area.x > WORLD_WIDTH), "seed {seed}, tick {}", world.ticks());
        }
    }
}

#[test]
fn it_aims_before_it_shoots_high_or_low() {
    let mut world = fight(5);
    let (mut aimed_for, mut shots) = (0, [0, 0]);
    for _ in 0..BOSS_TICKS {
        aimed_for =
            if world.boss.as_ref().is_some_and(|boss| boss.aim.is_some()) { aimed_for + 1 } else { 0 };
        let events = world.tick();
        if let Some(Event::BossShot(aim)) = events.iter().find(|event| matches!(event, Event::BossShot(_))) {
            assert!(aimed_for >= 30, "only {aimed_for} ticks of warning");
            shots[*aim as usize] += 1;
        }
        keep_alive(&mut world);
    }
    assert!(shots.iter().all(|&shots| shots >= 5), "{shots:?}");
}

#[test]
fn a_low_shot_is_jumped_and_a_high_one_avoided_with_a_slide() {
    for (aim, how, wrong) in
        [(Aim::Low, Move::ShortJump, Move::Slide), (Aim::High, Move::Slide, Move::ShortJump)]
    {
        let mut world = fight(5);
        while !world.tick().contains(&Event::BossShot(aim)) {
            keep_alive(&mut world);
        }
        keep_alive(&mut world);
        world.invincible_ticks = 0;
        world.obstacles.drain(..world.obstacles.len() - 1);
        let clears = |how| {
            (0..40)
                .filter(|&wait| {
                    let mut world = world.clone();
                    safe_for(&mut world, wait) && make_move(&mut world, how)
                })
                .count()
        };
        assert!(clears(how) >= HUMAN_WINDOW, "{aim:?}: {}", clears(how));
        assert!(clears(wrong) < HUMAN_WINDOW, "{aim:?}: {}", clears(wrong));
    }
}

#[test]
fn shots_from_the_ground_reach_it_and_defeat_it() {
    let mut world = fight(5);
    let health = world.boss.as_ref().unwrap().health;
    let points = world.score();
    world.hearts = 1;
    let events = watch(&mut world, 1500, |world| {
        world.ammo = 5;
        if world.ticks().is_multiple_of(20) {
            world.press_shoot();
        }
    });
    assert_eq!(count(&events, |event| matches!(event, Event::BossHit(_))) as u32, health - 1);
    assert_eq!(count(&events, |event| matches!(event, Event::BossDefeated(_))), 1);
    assert_eq!(count(&events, |event| *event == Event::BossLeft), 0);
    assert!(world.boss.is_none());
    assert_eq!(world.bosses_defeated, 1);
    assert!(world.score() >= points + BOSS_POINTS);
    assert_eq!(world.energy, ROAR_ENERGY, "ready to roar again");
}

#[test]
fn a_roar_hurts_it_and_clears_its_shots() {
    let mut world = fight(5);
    watch(&mut world, 300, |_| {});
    let health = world.boss.as_ref().unwrap().health;
    world.energy = ROAR_ENERGY;
    world.press_roar();
    world.tick();
    assert_eq!(world.boss.as_ref().unwrap().health, health - ROAR_DAMAGE);
    assert!(world.obstacles.iter().all(|o| o.area.x > WORLD_WIDTH));
}

#[test]
fn there_are_enough_potions_to_win_without_a_roar() {
    for seed in 1..=10 {
        let mut world = fight(seed);
        world.ammo = 0;
        let mut taken = 0;
        while world.boss.is_some() {
            let events = world.tick();
            keep_alive(&mut world);
            taken += count(&events, |event| *event == Event::PowerUp(PowerUpKind::Potion)) as u32;
        }
        assert!(taken * AMMO_PER_POTION >= FIRST_BOSS_HEALTH + 3, "seed {seed}: {taken} potions");
    }
}

#[test]
fn it_comes_back_stronger() {
    let mut world = fight(5);
    let first = world.boss.as_ref().unwrap().health;
    watch(&mut world, LAP_TICKS, |_| {});
    assert!(world.boss.as_ref().unwrap().health > first);
}

/// The daily level goes on in the same way for those who win and those who do not.
#[test]
fn winning_does_not_change_the_road_after_the_fight() {
    let road = |wins: bool| {
        let mut world = fight(8);
        watch(&mut world, BOSS_TICKS + MINUTE, |world| {
            if wins && world.boss.is_some() {
                world.ammo = 5;
                world.press_shoot();
            }
        });
        assert_eq!(world.bosses_defeated, u32::from(wins));
        (world.platforms, world.obstacles)
    };
    assert_eq!(road(true), road(false));
}

#[test]
fn its_shots_go_where_it_said() {
    let mut world = fight(5);
    let mut announced = None;
    for _ in 0..600 {
        let events = world.tick();
        keep_alive(&mut world);
        if events.iter().any(|event| matches!(event, Event::BossShot(_))) {
            let shot: Area = world.obstacles.last().unwrap().area;
            let expected: Area = Option::take(&mut announced).unwrap();
            assert_eq!((shot.y, shot.h), (expected.y, expected.h));
        }
        announced = world.boss.as_ref().and_then(|boss| boss.next_shot()).or(announced);
    }
}

#[test]
fn winning_early_covers_the_rest_of_the_road_with_amber() {
    let mut world = fight(5);
    watch(&mut world, 1200, |world| {
        world.ammo = 5;
        world.press_shoot();
    });
    assert_eq!(world.bosses_defeated, 1);
    let mut empty = 0;
    let mut longest = 0;
    while world.ticks() < LAP_TICKS - 60 {
        let in_sight = |item: &PowerUp| item.kind == PowerUpKind::Amber && item.area.x < WORLD_WIDTH;
        empty = if world.power_ups.iter().any(in_sight) { 0 } else { empty + 1 };
        longest = longest.max(empty);
        world.tick();
        keep_alive(&mut world);
    }
    assert!(longest < 60, "{longest} ticks without amber");
}

/// Those who come with everything they can carry still have to dodge for a while.
#[test]
fn it_survives_a_full_load_and_a_roar() {
    let mut world = fight(5);
    world.ammo = MAX_AMMO;
    world.energy = ROAR_ENERGY;
    let start = world.ticks();
    while world.boss.is_some() {
        world.press_shoot();
        world.press_roar();
        world.tick();
        keep_alive(&mut world);
    }
    assert_eq!(world.bosses_defeated, 1);
    let seconds = (world.ticks() - start) / TICKS_PER_SECOND;
    assert!((7..30).contains(&seconds), "{seconds} s");
}

/// The player may be over a gap when it arrives.
#[test]
fn it_shoots_along_the_road_wherever_the_player_is() {
    for seed in [5, 21110] {
        let mut world = fight(seed);
        let is_road = |p: &&Platform| p.kind == PlatformKind::Ground && p.w > 20_000.0;
        let road = world.platforms.iter().find(is_road).unwrap().y;
        for _ in 0..600 {
            for event in world.tick() {
                let shot = world.obstacles.last().map(|shot| shot.area.bottom());
                match event {
                    Event::BossShot(Aim::Low) => assert_eq!(shot, Some(road), "seed {seed}"),
                    Event::BossShot(Aim::High) => assert!(shot < Some(road), "seed {seed}"),
                    _ => {}
                }
            }
            keep_alive(&mut world);
        }
    }
}
