//! Tests of what the player keeps from one run to the next.

use dino_odyssey::progress::*;
use dino_odyssey::story::STORY;
use dino_odyssey::world::*;

const MINUTE: u32 = 60 * TICKS_PER_SECOND;

fn finished_world(points: f64, machines: u32) -> World {
    let mut world = World::new(1);
    world.points = points;
    world.machines_destroyed = machines;
    world
}

#[test]
fn progress_survives_saving_and_loading() {
    let progress = Progress {
        high_score: 1234,
        memories: 3,
        ending_seen: 0,
        machines: 40,
        furthest_zone: 5,
        skin: 1,
        announced_skins: 0b11,
        volume: 0,
        calm: 1,
        hints: 5,
        daily_day: 20_000,
        daily_best: 321,
    };
    assert_eq!(Progress::from_text(&progress.to_text()), progress);
}

#[test]
fn damaged_saves_keep_what_can_be_read() {
    let text = "high_score=77\nmemories=oops\n???\nunknown=4\nmachines = 12 \nvolume=-3\n";
    let expected = Progress { high_score: 77, machines: 12, ..Progress::default() };
    assert_eq!(Progress::from_text(text), expected);
    assert_eq!(Progress::from_text(""), Progress::default());
}

#[test]
fn impossible_values_are_brought_back_to_possible_ones() {
    let progress = Progress::from_text("memories=99\nvolume=900\nskin=77\n");
    assert_eq!(progress.memories as usize, STORY.len());
    assert_eq!(progress.volume, 100);
    assert_eq!(progress.skin, 0);
    assert_eq!(Progress::from_text("skin=1").skin, 0, "this skin is still locked");
}

#[test]
fn each_skin_has_its_own_mission() {
    let unlocked = |progress: &Progress| (0..SKINS).map(|s| progress.is_unlocked(s)).collect::<Vec<_>>();
    let start = Progress::default();
    assert_eq!(unlocked(&start), [true, false, false, false]);

    let machines = Progress { machines: MACHINES_FOR_SKIN, ..start.clone() };
    assert_eq!(unlocked(&machines), [true, true, false, false]);
    assert_eq!(Progress { machines: 7, ..start.clone() }.mission(1), (7, MACHINES_FOR_SKIN));

    let explorer = Progress { furthest_zone: ZONE_FOR_SKIN, ..start.clone() };
    assert_eq!(unlocked(&explorer), [true, false, true, false]);

    let reader = Progress { memories: STORY.len() as u32, ..start };
    assert_eq!(unlocked(&reader), [true, false, false, true]);
}

#[test]
fn a_run_adds_to_the_missions_and_tells_what_it_unlocked() {
    let mut progress = Progress::default();
    let outcome = progress.finish_run(&finished_world(10.0, MACHINES_FOR_SKIN - 1), None);
    assert_eq!(outcome.unlocked_skins, []);
    let outcome = progress.finish_run(&finished_world(10.0, 1), None);
    assert_eq!(outcome.unlocked_skins, [1]);
    let outcome = progress.finish_run(&finished_world(10.0, 1), None);
    assert_eq!(outcome.unlocked_skins, [1], "told again until the player has seen it");
    progress.announce(&outcome.unlocked_skins);
    let outcome = progress.finish_run(&finished_world(10.0, 1), None);
    assert_eq!(outcome.unlocked_skins, []);

    let mut world = World::new(1);
    for _ in 0..=ZONE_FOR_SKIN * ZONE_TICKS {
        world.tick();
        world.dead = false;
        world.hearts = MAX_HEARTS;
        world.player.y = 0.0;
    }
    assert_eq!(progress.finish_run(&world, None).unlocked_skins, [2]);
}

#[test]
fn the_skin_of_the_story_is_announced_after_the_run_that_ends_it() {
    let mut progress = Progress { memories: STORY.len() as u32 - 1, ..Progress::default() };
    assert_eq!(progress.recover_memory(), Some(STORY.len() - 1));
    assert_eq!(progress.finish_run(&finished_world(10.0, 0), None).unlocked_skins, [3]);
}

#[test]
fn only_a_better_score_is_a_record() {
    let mut progress = Progress::default();
    assert!(progress.finish_run(&finished_world(100.0, 0), None).new_record);
    assert!(!progress.finish_run(&finished_world(100.0, 0), None).new_record);
    assert!(!progress.finish_run(&finished_world(40.0, 0), None).new_record);
    assert_eq!(progress.best(None), 100);
}

#[test]
fn the_daily_level_has_a_record_of_its_own_every_day() {
    let mut progress = Progress::default();
    progress.finish_run(&finished_world(500.0, 0), None);
    assert!(progress.finish_run(&finished_world(100.0, 0), Some(10)).new_record);
    assert_eq!((progress.best(None), progress.best(Some(10))), (500, 100));

    assert_eq!(progress.best(Some(11)), 0);
    assert!(progress.finish_run(&finished_world(50.0, 0), Some(11)).new_record);
    assert_eq!(progress.best(Some(11)), 50);
}

#[test]
fn the_daily_level_changes_every_day_but_is_the_same_for_everybody() {
    let level = |day| {
        let mut world = daily_run(day);
        (0..MINUTE).for_each(|_| {
            world.tick();
            world.dead = false;
            world.hearts = MAX_HEARTS;
        });
        world.platforms
    };
    assert_eq!(level(20_000), level(20_000));
    assert_ne!(level(20_000), level(20_001));
}

/// Plays without being able to die or to touch anything, until a key is on screen.
fn seconds_until_a_key(progress: &Progress, seed: u64) -> u32 {
    let mut world = progress.new_run(seed);
    while !world.keys.iter().any(|key| key.x < WORLD_WIDTH) {
        world.tick();
        world.dead = false;
        world.hearts = MAX_HEARTS;
        world.player.y = -1000.0;
        world.velocity_y = 0.0;
    }
    world.ticks() / TICKS_PER_SECOND
}

#[test]
fn each_memory_asks_for_a_longer_run() {
    let average = |memories| {
        let progress = Progress { memories, ..Progress::default() };
        (1..=10).map(|seed| seconds_until_a_key(&progress, seed)).sum::<u32>() / 10
    };
    let waits: Vec<u32> = (0..STORY.len() as u32).map(average).collect();
    assert!(waits.windows(2).all(|pair| pair[1] > pair[0] + 10), "{waits:?}");
    assert!(waits[0] < 45, "the first one comes early: {waits:?}");
    assert!((110..160).contains(&waits[STORY.len() - 1]), "the last one is a challenge: {waits:?}");
}

#[test]
fn a_run_gives_one_memory_until_the_story_is_complete() {
    let mut world = Progress::default().new_run(4);
    world.keys = vec![world.player];
    world.tick();
    for _ in 0..3 * MINUTE {
        world.tick();
        world.dead = false;
        world.hearts = MAX_HEARTS;
        assert!(world.keys.is_empty());
    }

    let mut complete = Progress { memories: STORY.len() as u32, ..Progress::default() };
    assert_eq!(complete.recover_memory(), None);
    assert!(seconds_until_a_key(&complete, 4) < 60, "keys still give points");
}

#[test]
fn two_windows_do_not_erase_what_the_other_one_saved() {
    let saved = Progress {
        high_score: 500,
        memories: 4,
        ending_seen: 1,
        machines: 10,
        furthest_zone: 3,
        announced_skins: 0b101,
        hints: 0b1100,
        volume: 80,
        daily_day: 100,
        daily_best: 90,
        ..Progress::default()
    };
    let mut progress = Progress {
        high_score: 700,
        memories: 2,
        machines: 30,
        furthest_zone: 1,
        announced_skins: 0b11,
        hints: 0b11,
        volume: 20,
        calm: 1,
        skin: 1,
        daily_day: 100,
        daily_best: 40,
        ..Progress::default()
    };
    progress.merge(&saved);
    let expected = Progress {
        high_score: 700,
        memories: 4,
        ending_seen: 1,
        machines: 30,
        furthest_zone: 3,
        skin: 1,
        announced_skins: 0b111,
        volume: 20, // the settings are those of this window
        calm: 1,
        hints: 0b1111,
        daily_day: 100,
        daily_best: 90,
    };
    assert_eq!(progress, expected);
}

#[test]
fn the_latest_daily_level_is_the_one_kept() {
    let on = |daily_day, daily_best| Progress { daily_day, daily_best, ..Progress::default() };
    for (mine, saved, kept) in
        [((8, 50), (9, 10), (9, 10)), ((9, 10), (8, 50), (9, 10)), ((9, 60), (9, 10), (9, 60))]
    {
        let mut progress = on(mine.0, mine.1);
        progress.merge(&on(saved.0, saved.1));
        assert_eq!((progress.daily_day, progress.daily_best), kept);
    }
}

/// The game saves a copy of the progress during a run, in case it never ends properly.
#[test]
fn a_run_saved_on_the_way_is_not_counted_twice() {
    let mut progress = Progress { machines: 5, ..Progress::default() };
    let mut on_the_way = progress.clone();
    on_the_way.finish_run(&finished_world(30.0, 2), None);
    assert_eq!((on_the_way.machines, on_the_way.high_score), (7, 30));

    progress.finish_run(&finished_world(80.0, 3), None);
    progress.merge(&on_the_way);
    assert_eq!((progress.machines, progress.high_score), (8, 80));
}

#[test]
fn each_skin_has_a_power_of_its_own_except_in_the_daily_level() {
    let powers: Vec<Power> =
        (0..SKINS as u32).map(|skin| Progress { skin, ..Progress::default() }.new_run(1).power).collect();
    assert_eq!(powers, [Power::LoudVoice, Power::ExtraShot, Power::Glide, Power::Magnet]);
    assert_eq!(Progress::default().new_run(1).energy, ROAR_ENERGY / 2);
    assert_eq!((daily_run(20_000).power, daily_run(20_000).energy), (Power::None, 0));
}

#[test]
fn the_fight_does_not_count_as_a_new_zone() {
    let mut world = World::new(1);
    while world.ticks() < LAP_TICKS + 5 {
        world.tick();
        world.dead = false;
        world.hearts = MAX_HEARTS;
        world.player.y = 0.0;
    }
    let mut progress = Progress::default();
    progress.finish_run(&world, None);
    assert_eq!(progress.furthest_zone, ZONES as u32);
}
