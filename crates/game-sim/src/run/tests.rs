use std::error::Error;

use game_data::Balance;

use crate::{Ending, Input, Item, Outcome, Run, Setup, Stage, Vote, World, loot};

type TestResult = Result<(), Box<dyn Error>>;

const NORMAL: usize = 2;

const fn go(place: usize) -> Vote {
    Vote::Go {
        place,
        level: NORMAL,
    }
}

fn run(players: usize) -> Result<Run, Box<dyn Error>> {
    Ok(Run::new(
        Balance::builtin()?,
        3,
        &vec![Setup::default(); players],
        0,
        &[],
    )?)
}

fn world(run: &mut Run) -> Result<&mut World, Box<dyn Error>> {
    Ok(run
        .trip
        .as_mut()
        .map(|trip| &mut trip.world)
        .ok_or("no trip")?)
}

/// Travels to the first destination and ends the trip right away.
fn trip(run: &mut Run, outcome: Outcome) -> TestResult {
    for player in 0..run.votes().len() {
        run.vote(player, go(0))?;
    }
    finish(run, outcome)
}

/// Ends the current trip right away.
fn finish(run: &mut Run, outcome: Outcome) -> TestResult {
    run.step(&[Input::default()]);
    let done = outcome == Outcome::Escaped { task_done: true };
    let world = world(run)?;
    if done {
        for spot in &mut world.mission.spots {
            spot.stage = Stage::Done;
        }
        world.step(&[]);
    }
    world.mission.outcome = Some(outcome);
    run.leave();
    Ok(())
}

#[test]
fn a_run_ends_after_all_trips() -> TestResult {
    let mut run = run(2)?;
    let mut bottles = 0;
    let mut last = None;
    for count in 0..run.balance().run.missions {
        assert_eq!(run.ending(), None);
        assert_eq!(u32::from(run.trips()), count);
        assert_eq!(run.destinations().len(), run.balance().run.options);
        let jobs = run.destinations().iter().map(|place| place.objective);
        assert!(
            jobs.clone().all(|job| Some(job) != last),
            "the same job again"
        );
        last = jobs.clone().next();
        trip(&mut run, Outcome::Escaped { task_done: true })?;
        assert!(run.team().score.bottles > bottles);
        bottles = run.team().score.bottles;
    }
    assert_eq!(run.ending(), Some(Ending::Finished));
    Ok(())
}

#[test]
fn everything_comes_along_to_the_next_trip() -> TestResult {
    let mut run = run(1)?;
    run.vote(0, go(0))?;
    let weapon = 1;
    {
        let World {
            players, balance, ..
        } = world(&mut run)?;
        let player = players.first_mut().ok_or("no player")?;
        player.equip(balance, &[0, 2]);
        player.arm(balance, weapon);
        // Dying does not lose anything as long as the bus gets away.
        player.health = 0.0;
    }
    run.step(&[]);
    assert_eq!(world(&mut run)?.urns().len(), 1);
    world(&mut run)?.mission.outcome = Some(Outcome::Escaped { task_done: false });
    run.leave();
    run.vote(0, go(1))?;
    let player = world(&mut run)?.players().first().ok_or("no player")?;
    assert_eq!(player.upgrades, [0, 2]);
    assert_eq!(player.weapon, weapon);
    assert_eq!(player.generation, 1);
    assert!(player.is_alive() && player.health >= player.loadout.health);
    Ok(())
}

#[test]
fn finished_jobs_pay_and_fleeing_does_not() -> TestResult {
    for (task_done, wanted) in [(true, 1), (false, 0)] {
        let mut run = run(1)?;
        let rewards = &run.balance().run.rewards;
        let armory = rewards.iter().position(|reward| reward.weapon_offers > 0);
        let armory = armory.ok_or("no reward with weapons")?;
        for destination in &mut run.destinations {
            destination.reward = armory;
        }
        trip(&mut run, Outcome::Escaped { task_done })?;
        run.vote(0, go(0))?;
        let offers = world(&mut run)?.offers();
        assert_eq!(offers.len(), wanted);
        let mut choices = offers.iter().flat_map(|offer| &offer.choices);
        assert!(choices.all(|choice| !matches!(choice.item, Item::Upgrade(_))));
    }
    Ok(())
}

#[test]
fn the_dead_lose_a_part_and_going_home_loses_nothing() -> TestResult {
    let mut home = run(1)?;
    home.vote(0, Vote::GoHome)?;
    assert_eq!(
        home.ending(),
        None,
        "nobody goes home before the first trip"
    );
    trip(&mut home, Outcome::Escaped { task_done: true })?;
    let bottles = home.team().score.bottles;
    let mut lost = home.clone();
    home.vote(0, Vote::GoHome)?;
    assert_eq!(home.ending(), Some(Ending::WentHome));
    assert_eq!(home.team().score.bottles, bottles);
    trip(&mut lost, Outcome::Lost)?;
    assert_eq!(lost.ending(), Some(Ending::Lost));
    assert!(lost.team().score.bottles < bottles);
    Ok(())
}

#[test]
fn most_votes_win() -> TestResult {
    let mut run = run(3)?;
    let wanted = *run.destinations().get(2).ok_or("too few destinations")?;
    run.vote(0, go(1))?;
    run.vote(1, go(2))?;
    assert!(run.world().is_none(), "one vote is missing");
    run.vote(1, go(7))?;
    run.vote(2, go(2))?;
    assert_eq!(run.destination(), Some(wanted));
    Ok(())
}

#[test]
fn locked_things_only_turn_up_when_paid_for() -> TestResult {
    let has = |unlocked: &[String]| -> Result<(bool, bool), Box<dyn Error>> {
        let run = Run::new(Balance::builtin()?, 3, &[Setup::default()], 0, unlocked)?;
        let mut upgrades = run.balance().upgrades.list.iter();
        let gnome = upgrades.any(|upgrade| upgrade.id == "garden_gnome");
        Ok((run.balance().weapon("bowling").is_some(), gnome))
    };
    assert_eq!(has(&[])?, (false, false));
    let paid = ["bowling".to_owned(), "garden_gnome".to_owned()];
    assert_eq!(has(&paid)?, (true, true));
    Ok(())
}

#[test]
fn harder_levels_are_harder_and_pay_better() -> TestResult {
    let data = Balance::builtin()?;
    let levels = data.run.care_levels.len();
    let mut before = (0.0, 0.0, 0.0, 0);
    for level in 0..levels {
        let mut run = Run::new(data.clone(), 3, &[Setup::default()], levels, &[])?;
        for destination in &mut run.destinations {
            destination.condition = None;
        }
        run.vote(0, Vote::Go { place: 0, level })?;
        assert_eq!(run.level(), Some(level));
        let world = world(&mut run)?;
        let bottles = world.mission.objective.bottles;
        let crowd = world.stage().crowd;
        let enemy = world.balance.enemies.first_mut().ok_or("no enemy")?;
        let damage = enemy.attack.damage();
        let now = (crowd, enemy.health, damage, bottles);
        assert!(now.0 > before.0 && now.1 > before.1 && now.2 > before.2 && now.3 > before.3);
        before = now;
    }
    Ok(())
}

#[test]
fn a_job_on_the_highest_open_level_opens_the_next() -> TestResult {
    let mut run = run(1)?;
    let open = run.open_levels();
    let try_level = |run: &mut Run, level: usize, task_done: bool| -> TestResult {
        run.vote(0, Vote::Go { place: 0, level })?;
        finish(run, Outcome::Escaped { task_done })
    };
    run.vote(
        0,
        Vote::Go {
            place: 0,
            level: open,
        },
    )?;
    assert!(run.world().is_none(), "this level is still closed");
    try_level(&mut run, open - 1, false)?;
    assert_eq!(run.open_levels(), open, "running away opens nothing");
    try_level(&mut run, 0, true)?;
    assert_eq!(run.open_levels(), open, "an easy job opens nothing");
    try_level(&mut run, open - 1, true)?;
    assert_eq!(run.open_levels(), open + 1);
    Ok(())
}

#[test]
fn crates_stand_in_a_row_even_next_to_walls() -> TestResult {
    let mut rows = 0;
    for seed in 0..20 {
        let mut world = World::new(Balance::builtin()?, seed, 1)?;
        let spots: Vec<_> = world
            .mission
            .spots
            .iter()
            .map(|spot| spot.position)
            .collect();
        for spot in spots {
            loot::drop_offer(&mut world, spot, loot::Goods::Upgrades);
        }
        for offer in world.offers() {
            rows += 1;
            for pair in offer.choices.windows(2) {
                if let [left, right] = pair {
                    let gap = right.position - left.position;
                    assert!(gap.x > 3.0 && gap.y.abs() < 0.01, "seed {seed}: {gap:?}");
                }
            }
        }
    }
    assert!(rows > 60);
    Ok(())
}

#[test]
fn giving_up_costs_as_much_as_dying_out() -> TestResult {
    let mut ends = Vec::new();
    for give_up in [false, true] {
        let mut run = run(1)?;
        trip(&mut run, Outcome::Escaped { task_done: true })?;
        let before = run.team().score.bottles;
        run.vote(0, go(0))?;
        if give_up {
            run.abandon();
            assert_eq!(run.ending(), Some(Ending::Deserted));
        } else {
            finish(&mut run, Outcome::Lost)?;
        }
        assert!(run.world().is_none() && run.team().score.bottles < before);
        ends.push(run.team().score.bottles);
    }
    assert_eq!(ends.first(), ends.last());
    Ok(())
}

#[test]
fn giving_up_never_undoes_a_result() -> TestResult {
    let mut run = run(1)?;
    trip(&mut run, Outcome::Escaped { task_done: true })?;
    let bottles = run.team().score.bottles;
    // Between trips, nothing is lost.
    run.abandon();
    assert_eq!(run.ending(), Some(Ending::WentHome));
    assert_eq!(run.team().score.bottles, bottles);
    // A second time changes nothing.
    run.abandon();
    assert_eq!(run.ending(), Some(Ending::WentHome));
    Ok(())
}
