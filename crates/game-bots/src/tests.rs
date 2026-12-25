use std::error::Error;
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

use game_data::Balance;
use game_sim::{Ending, Input, MAX_PLAYERS, Outcome, Run, Setup, World};

use crate::{play, play_run};

/// The simulation may use a quarter of a 60 Hz frame, also in this lightly optimized build.
const TICK_BUDGET: Duration = Duration::from_millis(2);
const SEEDS: usize = 24;

/// How a number of bot missions with the same team size went.
#[derive(Debug, Default)]
struct Report {
    escaped: f32,
    task_done: f32,
    minutes: f32,
    deaths: f32,
    kills: f32,
    upgrades: f32,
}

fn mission(players: usize, seed: usize) -> Result<Report, String> {
    let count = |value: usize| u16::try_from(value).map_or(f32::MAX, f32::from);
    let balance = Balance::builtin().map_err(|error| error.to_string())?;
    let number = u64::try_from(seed).map_err(|error| error.to_string())?;
    let mut world = World::new(balance, number, players).map_err(|error| error.to_string())?;
    play(&mut world, 60 * 60 * 20);
    let outcome = world.mission().outcome.ok_or_else(|| {
        let places: Vec<_> = world.players().iter().map(|p| p.position).collect();
        format!("seed {seed} never ended: {places:?}")
    })?;
    let score = world.score();
    let found = world.players().iter().map(|player| player.upgrades.len());
    Ok(Report {
        escaped: count(usize::from(outcome != Outcome::Lost)),
        task_done: count(usize::from(outcome == Outcome::Escaped { task_done: true })),
        minutes: world.elapsed() / 60.0,
        deaths: count(usize::try_from(score.deaths).unwrap_or(usize::MAX)),
        kills: count(usize::try_from(score.kills).unwrap_or(usize::MAX)),
        upgrades: count(found.max().unwrap_or(0)),
    })
}

/// Plays all seeds at the same time and averages them.
fn missions(players: usize) -> Result<Report, String> {
    let runs = std::thread::scope(|scope| {
        std::array::from_fn::<_, SEEDS, _>(|seed| scope.spawn(move || mission(players, seed)))
            .map(std::thread::ScopedJoinHandle::join)
    });
    let mut all = Report::default();
    for run in runs {
        let run = run.map_err(|_| "a bot run crashed")??;
        all.escaped += run.escaped;
        all.task_done += run.task_done;
        all.minutes += run.minutes;
        all.deaths += run.deaths;
        all.kills += run.kills;
        all.upgrades += run.upgrades;
    }
    let share = u8::try_from(SEEDS).map_or(1.0, f32::from).recip();
    Ok(Report {
        escaped: all.escaped * share,
        task_done: all.task_done * share,
        minutes: all.minutes * share,
        deaths: all.deaths * share,
        kills: all.kills * share,
        upgrades: all.upgrades * share,
    })
}

/// Bots aim better than people, so they should usually make it, but not without losses.
fn check(players: usize) -> Result<(), Box<dyn Error>> {
    let report = missions(players)?;
    let people = u8::try_from(players).map(f32::from)?;
    let each = report.deaths / people;
    let fair = (0.7..=1.0).contains(&report.escaped)
        && report.task_done >= 0.7
        && (3.0..8.0).contains(&report.minutes)
        && (0.3..4.0).contains(&each)
        && (3.0..12.0).contains(&report.upgrades);
    assert!(fair, "{players} players: {report:.2?}");
    Ok(())
}

#[test]
fn missions_are_fair_for_one() -> Result<(), Box<dyn Error>> {
    check(1)
}

#[test]
fn missions_are_fair_for_two() -> Result<(), Box<dyn Error>> {
    check(2)
}

#[test]
fn missions_are_fair_for_three() -> Result<(), Box<dyn Error>> {
    check(3)
}

#[test]
fn missions_are_fair_for_four() -> Result<(), Box<dyn Error>> {
    check(4)
}

#[test]
fn missions_are_fair_for_five() -> Result<(), Box<dyn Error>> {
    check(5)
}

#[test]
fn missions_are_fair_for_six() -> Result<(), Box<dyn Error>> {
    check(6)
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
    let fire = Input {
        fire: true,
        ..Input::default()
    };
    for _ in 0..600 {
        world.step(&[fire; MAX_PLAYERS]);
    }
    assert!(world.enemies().len() >= most);
    // The fastest of several rounds, so other work on the computer does not fail the test.
    let mut best = Duration::MAX;
    for _ in 0..10 {
        let start = Instant::now();
        for _ in 0..30 {
            world.step(&[fire; MAX_PLAYERS]);
        }
        best = best.min(start.elapsed() / 30);
    }
    assert!(best < TICK_BUDGET, "one tick takes {best:?}");
    Ok(())
}

/// How whole runs of a team went.
#[derive(Debug, Default)]
struct RunReport {
    finished: f32,
    minutes: f32,
}

const RUN_SEEDS: usize = 12;

fn whole_run(players: usize, climb: Climb, seed: usize) -> Result<RunReport, String> {
    let balance = Balance::builtin().map_err(|error| error.to_string())?;
    let number = u64::try_from(seed).map_err(|error| error.to_string())?;
    let setups = vec![Setup::default(); players];
    let mut run =
        Run::new(balance, number, &setups, usize::MAX, &[]).map_err(|error| error.to_string())?;
    let mut minutes = 0.0;
    let level = |trips| climb.from + trips * climb.every_trip;
    play_run(&mut run, 60 * 60 * 20, level, |world| {
        minutes += world.elapsed() / 60.0;
    })
    .map_err(|error| error.to_string())?;
    let ending = run
        .ending()
        .ok_or_else(|| format!("seed {seed} never ended"))?;
    Ok(RunReport {
        finished: if ending == Ending::Finished { 1.0 } else { 0.0 },
        minutes,
    })
}

/// Bots go home alive from this share of their runs, and finished ones last this long.
fn check_runs(players: usize, climb: Climb, fair: RangeInclusive<f32>) -> Result<(), String> {
    let runs = std::thread::scope(|scope| {
        std::array::from_fn::<_, RUN_SEEDS, _>(|seed| {
            scope.spawn(move || whole_run(players, climb, seed))
        })
        .map(std::thread::ScopedJoinHandle::join)
    });
    let mut all = RunReport::default();
    let mut long = 0.0;
    for run in runs {
        let run = run.map_err(|_| "a bot run crashed")??;
        all.finished += run.finished;
        all.minutes = run.minutes.mul_add(run.finished, all.minutes);
        long += run.finished;
    }
    let count = u8::try_from(RUN_SEEDS).map_or(1.0, f32::from);
    let (finished, minutes) = (all.finished / count, all.minutes / long.max(1.0));
    // People take longer than bots, so this makes about 40 minutes.
    if fair.contains(&finished) && (long < 1.0 || (16.0..32.0).contains(&minutes)) {
        return Ok(());
    }
    Err(format!(
        "{players} players, {climb:?}: {finished:.2} finished in {minutes:.0} minutes"
    ))
}

/// The care level of the first trip, and how much harder every trip gets. Levels count from 0.
#[derive(Debug, Clone, Copy)]
struct Climb {
    from: usize,
    every_trip: usize,
}

/// One level up with every trip keeps pace with the upgrades.
const NORMAL: Climb = Climb {
    from: 2,
    every_trip: 1,
};
const FAIR: RangeInclusive<f32> = 0.3..=0.95;

#[test]
fn runs_are_fair_for_one() -> Result<(), String> {
    check_runs(1, NORMAL, FAIR)
}

#[test]
fn runs_are_fair_for_two() -> Result<(), String> {
    check_runs(2, NORMAL, FAIR)
}

#[test]
fn runs_are_fair_for_three() -> Result<(), String> {
    check_runs(3, NORMAL, FAIR)
}

#[test]
fn runs_are_fair_for_four() -> Result<(), String> {
    check_runs(4, NORMAL, FAIR)
}

#[test]
fn runs_are_fair_for_five() -> Result<(), String> {
    check_runs(5, NORMAL, FAIR)
}

#[test]
fn runs_are_fair_for_six() -> Result<(), String> {
    check_runs(6, NORMAL, FAIR)
}

const fn always(level: usize) -> Climb {
    Climb {
        from: level,
        every_trip: 0,
    }
}

/// The first level is for people who just want to have a look.
#[test]
fn the_first_level_forgives_a_lot() -> Result<(), String> {
    check_runs(1, always(0), 0.95..=1.0)?;
    check_runs(4, always(0), 0.95..=1.0)
}

/// Bots without anything from the shop have no business on the last level.
#[test]
fn the_last_level_is_brutal() -> Result<(), String> {
    check_runs(1, always(9), 0.0..=0.1)?;
    check_runs(4, always(9), 0.0..=0.1)
}

/// Bots do most of the jobs with every balance in this list.
fn can_do_the_job(armed: Vec<(String, Balance)>) -> Result<(), String> {
    std::thread::scope(|scope| {
        let start = |(id, balance): (String, Balance)| {
            scope.spawn(move || -> Result<(String, u32), String> {
                let mut done = 0;
                for seed in 0..12 {
                    let mut world =
                        World::new(balance.clone(), seed, 1).map_err(|error| error.to_string())?;
                    play(&mut world, 60 * 60 * 20);
                    done += u32::from(world.mission().is_done());
                }
                Ok((id, done))
            })
        };
        let jobs: Vec<_> = armed.into_iter().map(start).collect();
        for job in jobs {
            let (id, done) = job.join().map_err(|_| "a bot run crashed")??;
            if done < 7 {
                return Err(format!("{id}: only {done} of 12 jobs done"));
            }
        }
        Ok(())
    })
}

/// The tests share the weapons, so that they run at the same time.
const WEAPON_TESTS: usize = 4;

fn weapons_can_do_the_job(part: usize) -> Result<(), String> {
    let balance = Balance::builtin().map_err(|error| error.to_string())?;
    let armed = balance.weapons.iter().skip(part).step_by(WEAPON_TESTS);
    let armed = armed.map(|weapon| {
        let mut balance = balance.clone();
        balance.pensioner.weapon.clone_from(&weapon.id);
        (weapon.id.clone(), balance)
    });
    can_do_the_job(armed.collect())
}

#[test]
fn every_weapon_can_do_the_job_1() -> Result<(), String> {
    weapons_can_do_the_job(0)
}

#[test]
fn every_weapon_can_do_the_job_2() -> Result<(), String> {
    weapons_can_do_the_job(1)
}

#[test]
fn every_weapon_can_do_the_job_3() -> Result<(), String> {
    weapons_can_do_the_job(2)
}

#[test]
fn every_weapon_can_do_the_job_4() -> Result<(), String> {
    weapons_can_do_the_job(3)
}

#[test]
fn every_gadget_can_do_the_job() -> Result<(), String> {
    let balance = Balance::builtin().map_err(|error| error.to_string())?;
    let equipped = balance.gadgets.iter().map(|gadget| {
        let mut balance = balance.clone();
        balance.pensioner.gadget.clone_from(&gadget.id);
        (gadget.id.clone(), balance)
    });
    can_do_the_job(equipped.collect())
}
