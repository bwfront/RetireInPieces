//! What players keep from run to run, and what they bring to it.

use game_data::Balance;
use game_sim::{Ending, Place, Profile, Run, Setup};

use crate::play_run;

const HALF_AN_HOUR: u32 = 60 * 60 * 30;
/// Counted from 0.
const NORMAL: usize = 2;
const HARD: usize = 6;
const LAST: usize = 9;
const SEEDS: u16 = 6;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// The share of finished runs on a care level for each of these players. Runs are shorter here, but
/// the first minutes are the hardest.
fn wins(setups: &[Setup], level: usize) -> Result<Vec<f32>, String> {
    let mut balance = Balance::builtin().map_err(text)?;
    balance.mission.minutes = 9.0;
    let balance = &balance;
    let place = Place {
        level,
        ..Place::default()
    };
    std::thread::scope(|scope| {
        let start = |setup, seed: u16| {
            scope.spawn(move || {
                let setup = std::slice::from_ref(setup);
                let run = Run::new(balance.clone(), seed.into(), setup, place, &[]);
                let mut run = run.map_err(text)?;
                play_run(&mut run, HALF_AN_HOUR);
                Ok::<_, String>(run.ending() == Some(Ending::Finished))
            })
        };
        let mut groups = Vec::new();
        for setup in setups {
            groups.push(
                (0..SEEDS)
                    .map(|seed| start(setup, seed))
                    .collect::<Vec<_>>(),
            );
        }
        let mut shares = Vec::new();
        for group in groups {
            let mut won = 0.0;
            for run in group {
                let is_won = run.join().map_err(|_| "a bot run crashed")??;
                won += if is_won { 1.0 } else { 0.0 };
            }
            shares.push(won / f32::from(SEEDS));
        }
        Ok(shares)
    })
}

/// Everybody starts with another weapon, so not everybody has the same chances.
#[test]
fn every_character_can_win() -> Result<(), String> {
    let balance = Balance::builtin().map_err(text)?;
    let setups = balance.characters.iter().map(|character| Setup {
        character: character.id.clone(),
        ..Setup::default()
    });
    let setups: Vec<Setup> = setups.collect();
    for (setup, share) in setups.iter().zip(wins(&setups, NORMAL)?) {
        assert!(share > 0.0, "{} never wins", setup.character);
    }
    Ok(())
}

/// The care plan opens the hard levels, but dying stays possible on the last one.
#[test]
fn a_full_care_plan_helps_on_hard_levels() -> Result<(), String> {
    let balance = Balance::builtin().map_err(text)?;
    let perks = balance.perks.list.iter();
    let perks = perks.flat_map(|perk| vec![perk.id.clone(); perk.levels.into()]);
    let full = Setup {
        perks: perks.collect(),
        ..Setup::default()
    };
    let setups = [Setup::default(), full];
    let shares = wins(&setups, HARD)?;
    assert!(
        matches!(shares.as_slice(), [without, with] if *without < 0.4 && *with > 0.6),
        "{shares:?}"
    );
    let shares = wins(&setups, LAST)?;
    assert!(shares.iter().all(|share| *share < 1.0), "{shares:?}");
    Ok(())
}

/// The first evening brings something new after almost every run.
#[test]
fn early_runs_buy_something() -> Result<(), String> {
    let mut balance = Balance::builtin().map_err(text)?;
    balance.mission.minutes = 9.0;
    let mut profile = Profile::default();
    profile.refresh(&balance);
    let mut empty_handed = 0;
    for seed in 0..3 {
        let setup = [profile.setup(&balance)];
        let unlocked = profile.unlocked(&balance);
        let place = profile.place(&balance);
        let run = Run::new(balance.clone(), seed, &setup, place, &unlocked);
        let mut run = run.map_err(text)?;
        play_run(&mut run, HALF_AN_HOUR);
        let earnings = profile.finish_run(&balance, &run.past(), 0);
        assert!(earnings.experience > 0 && earnings.all_bottles() > 0);
        let mut bought = 0;
        while let Some(article) = profile
            .articles(&balance)
            .into_iter()
            .find(|article| article.is_open && article.price <= profile.bottles)
        {
            let paid = profile.buy(&balance, article.ware, &article.id);
            paid.map_err(text)?;
            bought += 1;
        }
        empty_handed += u32::from(bought == 0);
    }
    assert!(empty_handed <= 1, "{empty_handed} of 3 runs bought nothing");
    Ok(())
}
