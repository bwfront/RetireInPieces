use std::error::Error;

use game_data::Balance;

use crate::{Ending, Input, Outcome, Place, Run, Setup, Stage, World, loot};

type TestResult = Result<(), Box<dyn Error>>;

fn run(players: usize, place: Place) -> Result<Run, Box<dyn Error>> {
    let setups = vec![Setup::default(); players];
    Ok(Run::new(Balance::builtin()?, 3, &setups, place, &[])?)
}

/// Ends the run right away.
fn finish(run: &mut Run, outcome: Outcome) {
    if outcome == (Outcome::Escaped { task_done: true }) {
        for spot in &mut run.world.mission.spots {
            spot.stage = Stage::Done;
        }
    }
    run.world.mission.outcome = Some(outcome);
    run.leave();
}

#[test]
fn a_run_ends_when_the_world_has_decided() -> TestResult {
    let mut won = run(2, Place::default())?;
    won.step(&[Input::default(); 2]);
    won.leave();
    assert_eq!(won.ending(), None);
    finish(&mut won, Outcome::Escaped { task_done: true });
    assert_eq!(won.ending(), Some(Ending::Finished));
    let mut lost = run(1, Place::default())?;
    finish(&mut lost, Outcome::Lost);
    assert_eq!(lost.ending(), Some(Ending::Lost));
    Ok(())
}

#[test]
fn giving_up_never_undoes_a_result() -> TestResult {
    let mut won = run(1, Place::default())?;
    let mut fled = won.clone();
    won.world.mission.outcome = Some(Outcome::Escaped { task_done: true });
    won.abandon();
    assert_eq!(won.ending(), Some(Ending::Finished));
    fled.abandon();
    assert_eq!(fled.ending(), Some(Ending::Deserted));
    fled.world.mission.outcome = Some(Outcome::Lost);
    fled.leave();
    assert_eq!(fled.ending(), Some(Ending::Deserted));
    Ok(())
}

#[test]
fn the_past_knows_everything_by_name() -> TestResult {
    let place = Place {
        district: 1,
        condition: Some(2),
        level: 1,
    };
    let mut run = run(1, place)?;
    let id = run.balance().objectives.iter().map(|job| job.id.clone());
    let ids: Vec<String> = id.collect();
    run.step(&[Input::default()]);
    let player = run.world.players.first_mut().ok_or("no player")?;
    player.tally.kills.insert((1, 0), 5);
    player.tally.gadget_kills.insert((0, 1), 2);
    assert_eq!(run.past().ending, Ending::Deserted, "it still goes on");
    finish(&mut run, Outcome::Escaped { task_done: true });
    let past = run.past();
    let balance = run.balance();
    let district = balance.town.districts.get(1).map(|item| &item.id);
    assert_eq!(Some(&past.district), district);
    let condition = balance.run.conditions.get(2).map(|item| &item.id);
    assert_eq!(past.condition.as_ref(), condition);
    assert_eq!((past.ending, past.level), (Ending::Finished, 1));
    assert!(past.jobs.len() == 1 && past.jobs.iter().all(|job| ids.contains(job)));
    let deeds = past.deeds.first().ok_or("nobody was there")?;
    assert_eq!(deeds.character, "caretaker");
    let kills = |own: &crate::Kills| (own.enemy.clone(), own.weapon.clone(), own.gadget.clone());
    let kills: Vec<_> = deeds.kills.iter().map(kills).collect();
    let text = |text: &str| text.to_owned();
    assert_eq!(
        kills,
        [
            (text("leaf_blower"), text("minigun"), text("")),
            (text("scooter"), text(""), text("folding_chairs"))
        ]
    );
    Ok(())
}

#[test]
fn places_that_do_not_exist_cannot_be_reached() {
    let nowhere = [
        Place {
            district: 99,
            ..Place::default()
        },
        Place {
            condition: Some(99),
            ..Place::default()
        },
        Place {
            level: 99,
            ..Place::default()
        },
    ];
    for place in nowhere {
        assert!(run(1, place).is_err(), "{place:?}");
    }
}

#[test]
fn locked_things_only_turn_up_when_paid_for() -> TestResult {
    let has = |unlocked: &[String]| -> Result<(bool, bool), Box<dyn Error>> {
        let place = Place::default();
        let run = Run::new(Balance::builtin()?, 3, &[Setup::default()], place, unlocked)?;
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
    let mut before = (0.0, 0.0, 0.0, None);
    for level in 0..data.run.care_levels.len() {
        let place = Place {
            level,
            ..Place::default()
        };
        let mut run = run(1, place)?;
        let world = &mut run.world;
        let enemy = world.balance.enemies.first_mut().ok_or("no enemy")?;
        let damage = *enemy.attack.damage_mut();
        let bonus = Some(super::bonus(&data, None, level));
        let now = (world.balance.director.rate, enemy.health, damage, bonus);
        assert!(now.0 > before.0 && now.1 > before.1 && now.2 > before.2 && now.3 > before.3);
        before = now;
    }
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
