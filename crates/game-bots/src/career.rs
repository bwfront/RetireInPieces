//! Tests what players bring to a run. What they keep afterwards is tested in `game-sim`.

use game_data::Balance;
use game_sim::{Ending, Place, Run, Setup};

use crate::play_run;

const TWENTY_FIVE_MINUTES: u32 = 60 * 60 * 25;
/// How many runs of a team of one are compared.
const SEEDS: u16 = 16;

/// The share of won runs on a care level, counted from 0.
fn wins(balance: &Balance, setup: &Setup, level: usize) -> Result<f32, String> {
    let place = Place {
        level,
        ..Place::default()
    };
    let won = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..SEEDS)
            .map(|seed| {
                scope.spawn(move || {
                    let people = std::slice::from_ref(setup);
                    let run = Run::new(balance.clone(), seed.into(), people, place, &[]);
                    let mut run = run.map_err(|error| error.to_string())?;
                    play_run(&mut run, TWENTY_FIVE_MINUTES);
                    let ending = run.ending();
                    ending.ok_or_else(|| format!("seed {seed} never ended"))
                })
            })
            .collect();
        let mut won = 0.0;
        for run in runs {
            let ending = run.join().map_err(|_| "a bot run crashed")??;
            won += if ending == Ending::Finished { 1.0 } else { 0.0 };
        }
        Ok::<f32, String>(won)
    })?;
    Ok(won / f32::from(SEEDS))
}

#[test]
fn every_character_can_win() -> Result<(), String> {
    let balance = Balance::builtin().map_err(|error| error.to_string())?;
    for character in &balance.characters {
        let setup = Setup {
            character: character.id.clone(),
            ..Setup::default()
        };
        let share = wins(&balance, &setup, 2)?;
        assert!(share >= 0.5, "{} wins {share:.2}", character.id);
    }
    Ok(())
}

/// Forty hours of small upgrades are a help, but nobody sleeps through the hardest levels.
#[test]
fn a_full_care_plan_helps_and_does_not_win_alone() -> Result<(), String> {
    let balance = Balance::builtin().map_err(|error| error.to_string())?;
    let perks = balance.perks.list.iter();
    let perks = perks.flat_map(|perk| (0..perk.levels).map(|_| perk.id.clone()));
    let full = Setup {
        perks: perks.collect(),
        ..Setup::default()
    };
    let hard = balance.run.care_levels.len() - 1;
    let without = wins(&balance, &Setup::default(), hard)?;
    let with = wins(&balance, &full, hard)?;
    assert!(
        with >= without && with < 0.9,
        "level {}: {with:.2} instead of {without:.2}",
        hard + 1
    );
    Ok(())
}
