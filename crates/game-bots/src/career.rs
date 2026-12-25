//! Tests what players keep from run to run, and what they bring to it.

use game_data::Balance;
use game_sim::{Ending, Profile, Run, Setup};

use crate::play_run;

const TWENTY_MINUTES: u32 = 60 * 60 * 20;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Plays a whole run. `level` picks the care level for the number of trips behind the team.
fn run(
    balance: &Balance,
    seed: u64,
    profile: &Profile,
    setup: Setup,
    level: impl Fn(usize) -> usize,
) -> Result<Run, String> {
    let unlocked = profile.unlocked(balance);
    let open = profile.open_levels;
    let mut run = Run::new(balance.clone(), seed, &[setup], open, &unlocked).map_err(text)?;
    play_run(&mut run, TWENTY_MINUTES, level, |_| {}).map_err(text)?;
    if run.ending().is_none() {
        return Err(format!("seed {seed} never ended"));
    }
    Ok(run)
}

/// How many runs of a team of one are compared.
const SEEDS: u16 = 16;

/// The share of finished runs. `climb` is how much harder every trip gets.
fn wins(balance: &Balance, setup: &Setup, climb: usize) -> Result<f32, String> {
    let veteran = Profile {
        open_levels: balance.run.care_levels.len(),
        ..Profile::default()
    };
    let won = std::thread::scope(|scope| {
        let mut runs = Vec::new();
        for seed in 0..SEEDS {
            let veteran = &veteran;
            runs.push(scope.spawn(move || {
                run(balance, seed.into(), veteran, setup.clone(), |trips| {
                    2 + trips * climb
                })
            }));
        }
        let mut won = 0.0;
        for run in runs {
            let run = run.join().map_err(|_| "a bot run crashed")??;
            won += if run.ending() == Some(Ending::Finished) {
                1.0
            } else {
                0.0
            };
        }
        Ok::<f32, String>(won)
    })?;
    Ok(won / f32::from(SEEDS))
}

#[test]
fn every_character_can_win() -> Result<(), String> {
    let balance = Balance::builtin().map_err(text)?;
    for character in &balance.characters {
        let setup = Setup {
            character: character.id.clone(),
            ..Setup::default()
        };
        let share = wins(&balance, &setup, 0)?;
        assert!(
            share >= 0.5,
            "{} finishes {share:.2} of the runs",
            character.id
        );
    }
    Ok(())
}

/// Friends who play rarely must keep up, so a full care plan is a help and not the solution.
#[test]
fn a_full_care_plan_shifts_the_odds_only_a_little() -> Result<(), String> {
    let balance = Balance::builtin().map_err(text)?;
    let plan = |ids: &[&str]| {
        let perks = balance.perks.list.iter();
        let perks = perks.filter(|perk| ids.contains(&perk.id.as_str()));
        Setup {
            perks: perks
                .flat_map(|perk| perk.levels.iter().map(|_| perk.id.clone()))
                .collect(),
            ..Setup::default()
        }
    };
    let without = wins(&balance, &Setup::default(), 1)?;
    for ids in [
        ["goody_bag", "large_family", "senior_ticket"],
        ["bar_stool", "hypertension", "living_will"],
        ["elbows", "nearsighted", "thermos"],
        ["goody_bag", "family_silver", "right_of_withdrawal"],
    ] {
        let with = wins(&balance, &plan(&ids), 1)?;
        let gain = with - without;
        assert!(
            (-0.15..=0.5).contains(&gain),
            "{ids:?}: {with:.2} instead of {without:.2}"
        );
    }
    Ok(())
}

/// The first evenings bring something new after almost every run, and still leave a lot to do.
#[test]
fn there_is_always_something_to_buy_next() -> Result<(), String> {
    let balance = Balance::builtin().map_err(text)?;
    std::thread::scope(|scope| {
        let players = [0, 1, 2].map(|player| scope.spawn(move || first_evenings(player)));
        for player in players {
            player.join().map_err(|_| "a bot run crashed")??;
        }
        Ok::<(), String>(())
    })?;
    let mut fresh = Profile::default();
    fresh.refresh(&balance);
    let first = fresh.articles(&balance);
    assert!(first.first().is_some_and(|article| article.price <= 100));
    Ok(())
}

fn first_evenings(player: u64) -> Result<(), String> {
    let balance = Balance::builtin().map_err(text)?;
    let mut profile = Profile::default();
    profile.refresh(&balance);
    let all = profile.articles(&balance).len();
    let mut empty_handed = 0;
    for evening in 0..6 {
        let setup = profile.setup(&balance);
        let open = profile.open_levels.max(balance.run.open_levels);
        let run = run(&balance, player * 100 + evening, &profile, setup, |trips| {
            (1 + trips).min(open - 1)
        })?;
        let earnings = profile.finish_run(&balance, &run, 0);
        assert!(earnings.experience > 0 && earnings.all_bottles() > 0);
        let mut bought = 0;
        while let Some(article) = profile
            .articles(&balance)
            .into_iter()
            .find(|article| article.is_open && article.price <= profile.bottles)
        {
            profile
                .buy(&balance, article.ware, &article.id)
                .map_err(text)?;
            bought += 1;
        }
        empty_handed += u32::from(bought == 0);
    }
    let left = profile.articles(&balance).len();
    assert!(empty_handed <= 1, "{empty_handed} of 6 runs bought nothing");
    assert!(left * 2 > all, "only {left} of {all} things are left");
    Ok(())
}
