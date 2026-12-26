use std::collections::BTreeSet;
use std::error::Error;
use std::time::{Duration, Instant};

use game_data::Balance;
use game_sim::{Event, Input, MAX_PLAYERS, Outcome, World, twisted};

use crate::{play, watch, watch_lazy};

/// The simulation may use a quarter of a 60 Hz frame, also in this lightly optimized build.
const TICK_BUDGET: Duration = Duration::from_millis(2);
/// Longer than any run may take.
const FOREVER: u32 = 60 * 60 * 30;
/// The care level for everybody, and the last one. Levels count from 0.
const NORMAL: usize = 2;
const LAST: usize = 9;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// How a run went.
#[derive(Debug, Default, Clone)]
struct Report {
    won: bool,
    minutes: f32,
    level: u32,
    /// Seconds until the first level.
    first_level: f32,
    /// The levels after 3 and 10 minutes.
    levels: [u32; 2],
    kills: u32,
    evolved: usize,
}

/// The balance of a care level.
fn care(level: usize) -> Result<Balance, String> {
    let balance = Balance::builtin().map_err(text)?;
    let care = balance.run.care_levels.get(level);
    let care = care.ok_or("no such care level")?.clone();
    Ok(twisted(balance, &care))
}

fn run(balance: Balance, seed: u64, players: usize) -> Result<Report, String> {
    let mut world = World::new(balance, seed, players).map_err(text)?;
    let mut report = Report::default();
    watch(&mut world, FOREVER, |world| {
        let (level, minutes) = (world.team_level().number, world.elapsed() / 60.0);
        if world.events().contains(&Event::LevelUp { level: 2 }) {
            report.first_level = world.elapsed();
        }
        for (slot, minute) in report.levels.iter_mut().zip([3.0, 10.0]) {
            if minutes <= minute {
                *slot = level;
            }
        }
    });
    let outcome = world.mission().outcome;
    let outcome = outcome.ok_or_else(|| format!("seed {seed} never ended"))?;
    let armed = world.players().iter().flat_map(|player| &player.armed);
    Ok(Report {
        won: outcome != Outcome::Lost,
        minutes: world.elapsed() / 60.0,
        level: world.team_level().number,
        kills: world.score().kills,
        evolved: armed.filter(|armed| armed.evolved).count(),
        ..report
    })
}

/// Plays all seeds at the same time.
fn runs(balance: &Balance, seeds: u64, players: usize) -> Result<Vec<Report>, String> {
    std::thread::scope(|scope| {
        let start = |seed| scope.spawn(move || run(balance.clone(), seed, players));
        let runs: Vec<_> = (0..seeds).map(start).collect();
        let mut reports = Vec::new();
        for run in runs {
            reports.push(run.join().map_err(|_| "a bot run crashed")??);
        }
        Ok(reports)
    })
}

fn wins(runs: &[Report]) -> usize {
    runs.iter().filter(|run| run.won).count()
}

/// Weak at first, a card about every 25 seconds, and more super weapons than anyone needs.
#[test]
fn runs_are_fair_for_one() -> Result<(), String> {
    let runs = runs(&care(NORMAL)?, 8, 1)?;
    assert!((3..=7).contains(&wins(&runs)), "{runs:#?}");
    for run in &runs {
        assert!((5.0..25.0).contains(&run.first_level), "{run:?}");
    }
    for run in runs.iter().filter(|run| run.won) {
        let [early, middle] = run.levels;
        assert!((7..=13).contains(&early), "{run:?}");
        assert!((20..=32).contains(&middle), "{run:?}");
        assert!((38..=55).contains(&run.level), "{run:?}");
        assert!(run.evolved > 0 && run.kills > 20_000, "{run:?}");
        assert!((20.0..24.0).contains(&run.minutes), "{run:?}");
    }
    Ok(())
}

/// Most people do not run after every point. Levels must keep coming for them, too.
#[test]
fn whoever_leaves_points_behind_keeps_getting_levels() -> Result<(), String> {
    for seed in 0..3 {
        let mut world = World::new(care(0)?, seed, 1).map_err(text)?;
        // After 5 and 9 minutes.
        let mut levels = [0, 0];
        watch_lazy(&mut world, 60 * 60 * 9, |world| {
            for (level, minute) in levels.iter_mut().zip([5.0, 9.0]) {
                if world.elapsed() <= minute * 60.0 {
                    *level = world.team_level().number;
                }
            }
        });
        let [early, late] = levels;
        assert!(late >= early + 6, "seed {seed}: {levels:?}");
    }
    Ok(())
}

/// The first half decides whether a team gets going. A whole run of six takes too long for a test.
fn half_a_run(players: usize) -> Result<(), String> {
    let mut balance = care(NORMAL)?;
    balance.horde.minutes = 10.0;
    let runs = runs(&balance, 4, players)?;
    assert!(wins(&runs) >= 2, "{runs:#?}");
    for run in runs.iter().filter(|run| run.won) {
        assert!((20..=32).contains(&run.level), "{run:?}");
    }
    Ok(())
}

#[test]
fn teams_of_two_get_going() -> Result<(), String> {
    half_a_run(2)
}

#[test]
fn teams_of_four_get_going() -> Result<(), String> {
    half_a_run(4)
}

#[test]
fn teams_of_six_get_going() -> Result<(), String> {
    half_a_run(6)
}

/// The first level is for people who just want to have a look.
#[test]
fn the_first_level_forgives_a_lot() -> Result<(), String> {
    let runs = runs(&care(0)?, 4, 1)?;
    assert_eq!(wins(&runs), 4, "{runs:#?}");
    Ok(())
}

/// Bots without anything from the shop have no business on the last level.
#[test]
fn the_last_level_is_brutal() -> Result<(), String> {
    let runs = runs(&care(LAST)?, 8, 1)?;
    assert!(
        runs.iter().all(|run| !run.won && run.minutes < 10.0),
        "{runs:#?}"
    );
    Ok(())
}

/// Nobody carries more than this one weapon, but it grows.
#[test]
fn every_weapon_does_its_job_alone() -> Result<(), String> {
    let mut balance = care(1)?;
    balance.growth.most_weapons = 1;
    balance.horde.minutes = 8.0;
    let balance = &balance;
    let minutes = std::thread::scope(|scope| {
        let start = |weapon: &'_ game_data::Weapon| {
            let id = weapon.id.clone();
            scope.spawn(move || -> Result<(String, f32), String> {
                let mut balance = balance.clone();
                balance.pensioner.weapon.clone_from(&id);
                let mut minutes = 0.0;
                for seed in 0..3 {
                    minutes += run(balance.clone(), seed, 1)?.minutes / 3.0;
                }
                Ok((id, minutes))
            })
        };
        let jobs: Vec<_> = balance.weapons.iter().map(start).collect();
        let mut all = Vec::new();
        for job in jobs {
            all.push(job.join().map_err(|_| "a bot run crashed")??);
        }
        Ok::<_, String>(all)
    })?;
    let weak: Vec<_> = minutes
        .iter()
        .filter(|(_, minutes)| *minutes < 5.0)
        .collect();
    assert!(weak.is_empty(), "{weak:?}");
    Ok(())
}

#[test]
fn a_full_horde_stays_within_the_tick_budget() -> Result<(), Box<dyn Error>> {
    let mut balance = Balance::builtin()?;
    for stage in &mut balance.horde.stages {
        stage.crowd = f32::MAX;
        stage.per_second = 1000.0;
    }
    balance.pensioner.health = f32::MAX;
    for enemy in &mut balance.enemies {
        enemy.health = f32::MAX;
    }
    let most = balance.horde.most_alive;
    let mut world = World::new(balance, 1, MAX_PLAYERS)?;
    for _ in 0..600 {
        world.step(&[Input::default(); MAX_PLAYERS]);
    }
    assert!(world.enemies().len() >= most);
    // The fastest of several rounds, so other work on the computer does not fail the test.
    let mut best = Duration::MAX;
    for _ in 0..10 {
        let start = Instant::now();
        for _ in 0..30 {
            world.step(&[Input::default(); MAX_PLAYERS]);
        }
        best = best.min(start.elapsed() / 30);
    }
    assert!(best < TICK_BUDGET, "one tick takes {best:?}");
    Ok(())
}

/// Bots choose their cards, so different seeds end with different weapons.
#[test]
fn no_two_runs_are_the_same() -> Result<(), String> {
    let mut found = BTreeSet::new();
    for seed in 0..6 {
        let mut world = World::new(care(0)?, seed, 1).map_err(text)?;
        play(&mut world, 60 * 60 * 3);
        let player = world.players().first().ok_or("no player")?;
        found.insert(
            player
                .armed
                .iter()
                .map(|own| own.weapon)
                .collect::<Vec<_>>(),
        );
    }
    assert!(found.len() >= 5, "{found:?}");
    Ok(())
}
