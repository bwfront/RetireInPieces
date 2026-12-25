use std::error::Error;

use game_data::{Assignment, Balance, Measure, RunFilter, Scope, Step, TripFilter};

use super::{Earnings, Profile, Record, Refusal, Source, Standing, Ware};
use crate::{Destination, Ending, Outcome, Past, Run, Setup, Tally, orders};

type TestResult = Result<(), Box<dyn Error>>;

const DONE: Outcome = Outcome::Escaped { task_done: true };

/// A trip with kills of the first enemy with the first weapon.
fn trip(level: usize, outcome: Outcome, kills: u32, deaths: u32) -> Past {
    let tally = Tally {
        kills: [((0, 0), kills), ((1, 1), 2)].into(),
        deaths,
        damage_taken: 50.0,
        best_streak: kills,
        ..Tally::default()
    };
    Past {
        destination: Destination {
            district: 0,
            objective: 0,
            condition: None,
            reward: 0,
        },
        level,
        outcome,
        seconds: 200.0,
        bottles: 60,
        tallies: vec![tally],
    }
}

fn run(ending: Ending, trips: Vec<Past>) -> Result<Run, Box<dyn Error>> {
    let mut run = Run::new(Balance::builtin()?, 1, &[Setup::default()], 0, &[])?;
    run.team.score.bottles = trips.iter().map(|trip| trip.bottles).sum();
    run.log = trips;
    run.ending = Some(ending);
    Ok(run)
}

fn assignment(measure: Measure, goal: u32) -> Assignment {
    Assignment {
        id: "test".into(),
        tier: 0,
        long_term: false,
        measure,
        within: Scope::Career,
        enemy: None,
        weapon: None,
        gadget: None,
        trip: TripFilter::default(),
        run: RunFilter::default(),
        steps: vec![Step {
            goal,
            bottles: 10,
            unlock: None,
            slot: false,
        }],
    }
}

/// A profile that has been to the ministry once.
fn profile(balance: &Balance) -> Profile {
    let mut profile = Profile::default();
    profile.refresh(balance);
    profile
}

#[test]
fn assignments_count_only_what_fits() -> TestResult {
    let trips = vec![
        trip(2, DONE, 40, 0),
        trip(4, DONE, 70, 3),
        trip(4, Outcome::Lost, 20, 1),
    ];
    let run = run(Ending::Lost, trips)?;
    let count = |change: &dyn Fn(&mut Assignment)| {
        let mut wanted = assignment(Measure::Kills, 1);
        change(&mut wanted);
        orders::count(&wanted, &run, 0)
    };
    assert_eq!(count(&|_| {}), 136);
    assert_eq!(count(&|a| a.within = Scope::Trip), 72);
    assert_eq!(count(&|a| a.enemy = Some("scooter".into())), 130);
    assert_eq!(count(&|a| a.weapon = Some("shotgun".into())), 6);
    assert_eq!(count(&|a| a.measure = Measure::Jobs), 2);
    assert_eq!(count(&|a| a.measure = Measure::Trips), 2);
    assert_eq!(count(&|a| a.measure = Measure::Runs), 1);
    assert_eq!(count(&|a| a.measure = Measure::Streak), 70);
    assert_eq!(count(&|a| a.measure = Measure::Minutes), 9);
    assert_eq!(count(&|a| a.trip.from_level = 5), 94);
    assert_eq!(count(&|a| a.trip.job_done = true), 114);
    assert_eq!(count(&|a| a.trip.most_deaths = Some(0)), 42);
    assert_eq!(count(&|a| a.trip.most_damage_taken = Some(49)), 0);
    assert_eq!(count(&|a| a.trip.most_minutes = Some(3)), 0);
    assert_eq!(
        count(&|a| a.run.ending = Some(game_data::Finish::Lost)),
        136
    );
    assert_eq!(
        count(&|a| a.run.ending = Some(game_data::Finish::Finished)),
        0
    );
    assert_eq!(count(&|a| a.run.character = Some("grandma".into())), 0);
    assert_eq!(count(&|a| a.run.most_deaths = Some(3)), 0);
    assert_eq!(count(&|a| a.run.fewest_players = 2), 0);
    assert_eq!(orders::count(&assignment(Measure::Kills, 1), &run, 5), 0);
    Ok(())
}

#[test]
fn kills_of_gadgets_count_for_themselves() -> TestResult {
    let mut last = trip(0, DONE, 40, 0);
    for tally in &mut last.tallies {
        tally.gadget_kills = [((0, 0), 7), ((1, 1), 3)].into();
    }
    let run = run(Ending::WentHome, vec![last])?;
    let count = |weapon: Option<&str>, gadget: Option<&str>| {
        let wanted = Assignment {
            weapon: weapon.map(str::to_owned),
            gadget: gadget.map(str::to_owned),
            ..assignment(Measure::Kills, 1)
        };
        orders::count(&wanted, &run, 0)
    };
    assert_eq!(count(None, None), 52);
    assert_eq!(count(Some("minigun"), None), 40);
    assert_eq!(count(None, Some("handbag")), 7);
    Ok(())
}

#[test]
fn a_run_pays_and_moves_assignments_on() -> TestResult {
    let mut balance = Balance::builtin()?;
    let mut first = assignment(Measure::Kills, 100);
    first.id = "first".into();
    let mut second = assignment(Measure::Kills, 100);
    second.id = "second".into();
    let mut long = assignment(Measure::Jobs, 1);
    long.id = "long".into();
    long.long_term = true;
    let higher = long
        .steps
        .iter()
        .cloned()
        .map(|step| Step { goal: 5, ..step });
    long.steps = long.steps.iter().cloned().chain(higher).collect();
    balance.assignments.active = 1;
    balance.assignments.list = vec![first, second, long];
    let mut player = profile(&balance);
    assert_eq!(player.active, ["first"]);
    let sixty = run(Ending::WentHome, vec![trip(0, DONE, 58, 0)])?;
    let earned = player.finish_run(&balance, &sixty, 0);
    assert_eq!(player.standing("first").count, 60);
    let done = |earned: &Earnings, wanted: &str| {
        let mut awards = earned.awards.iter();
        awards.any(|award| matches!(&award.source, Source::Assignment { id, .. } if id == wanted))
    };
    assert!(!done(&earned, "first") && done(&earned, "long"));
    let earned = player.finish_run(&balance, &sixty, 0);
    assert!(done(&earned, "first") && !done(&earned, "long"));
    assert_eq!(player.active, ["second"], "the next one takes its place");
    assert_eq!(player.standing("second"), Standing::default());
    assert_eq!(player.standing("long"), Standing { count: 2, steps: 1 });
    Ok(())
}

#[test]
fn lost_runs_pay_too() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let mut worst = trip(0, Outcome::Lost, 0, 8);
    worst.bottles = 0;
    let earned = player.finish_run(&balance, &run(Ending::Lost, vec![worst])?, 0);
    assert_eq!(earned.bottles, balance.career.least_bottles);
    assert_eq!(earned.allowance, earned.bottles);
    assert!(earned.experience > 0 && player.experience == earned.experience);
    assert_eq!(player.bottles, earned.all_bottles());
    assert_eq!(player.records.lost, 1);
    Ok(())
}

#[test]
fn ranks_bring_everything_on_the_way() -> TestResult {
    let mut balance = Balance::builtin()?;
    balance.assignments.list.clear();
    let mut player = profile(&balance);
    let slots = player.slots(&balance);
    let first = player.rank(&balance).0;
    player.bought.insert("crutches".into());
    balance.career.experience.run = 1_000_000;
    let mut over = run(Ending::Lost, vec![trip(0, Outcome::Lost, 0, 0)])?;
    let earned = player.finish_run(&balance, &over, 0);
    let (last, _, next) = player.rank(&balance);
    assert_eq!((first, last, next), (1, balance.career.ranks.len(), None));
    assert_eq!(earned.awards.len(), last - first);
    assert!(player.slots(&balance) > slots);
    assert!(player.unlocked(&balance).contains(&"officer".to_owned()));
    let unlocks: Vec<_> = earned
        .awards
        .iter()
        .filter_map(|a| a.unlock.as_ref())
        .collect();
    assert_eq!(unlocks, ["officer"], "the crutches are paid back instead");
    let bottles = |id: &str| {
        let mut awards = earned.awards.iter();
        let mut ranks = balance.career.ranks.iter();
        let award = awards.find(|a| matches!(&a.source, Source::Rank { id: own, .. } if own == id));
        Some(award?.bottles - ranks.find(|rank| rank.id == id)?.bottles)
    };
    assert_eq!(bottles("bingo"), Some(110));
    over.ending = None;
    assert_eq!(player.finish_run(&balance, &over, 0), Earnings::default());
    Ok(())
}

#[test]
fn records_are_only_news_when_something_was_there_before() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let slow = run(
        Ending::Finished,
        vec![trip(2, DONE, 50, 0), trip(2, DONE, 60, 0)],
    )?;
    let fast = run(Ending::Finished, vec![trip(3, DONE, 50, 0)])?;
    assert_eq!(player.finish_run(&balance, &slow, 0).records, []);
    let broken = player.finish_run(&balance, &fast, 0).records;
    assert_eq!(broken, [Record::HighestLevel(4), Record::FastestRun(200)]);
    assert_eq!(player.finish_run(&balance, &slow, 0).records, []);
    assert_eq!(player.records.fastest_run, Some(200));
    assert_eq!((player.records.runs, player.records.kills), (3, 280));
    Ok(())
}

#[test]
fn buying_costs_bottles_and_needs_a_rank() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let perks = || balance.perks.list.iter();
    let cheap = perks().find(|perk| perk.rank == 0).ok_or("no open perk")?;
    let late = perks().max_by_key(|perk| perk.rank).ok_or("no perk")?;
    assert_eq!(
        player.buy(&balance, Ware::Perk, &cheap.id),
        Err(Refusal::TooExpensive)
    );
    player.bottles = 100_000;
    assert_eq!(
        player.buy(&balance, Ware::Perk, &late.id),
        Err(Refusal::RankTooLow)
    );
    assert_eq!(
        player.buy(&balance, Ware::Weapon, "stick"),
        Err(Refusal::Unknown)
    );
    assert_eq!(
        player.buy(&balance, Ware::Character, "officer"),
        Err(Refusal::Unknown),
        "earned, not bought"
    );
    for _ in &cheap.levels {
        player.buy(&balance, Ware::Perk, &cheap.id)?;
    }
    assert_eq!(
        player.buy(&balance, Ware::Perk, &cheap.id),
        Err(Refusal::Owned)
    );
    let price: u32 = cheap.levels.iter().map(|level| level.price).sum();
    assert_eq!(player.bottles, 100_000 - price);
    assert_eq!(player.setup(&balance).perks.len(), cheap.levels.len());
    player.buy(&balance, Ware::Weapon, "bowling")?;
    assert_eq!(
        player.buy(&balance, Ware::Weapon, "bowling"),
        Err(Refusal::Owned)
    );
    player.choose_weapon(&balance, "bowling")?;
    let refused = player.choose_gadget(&balance, "cuckoo_clock");
    assert_eq!(refused, Err(Refusal::NotOwned));
    player.buy(&balance, Ware::Gadget, "cuckoo_clock")?;
    player.choose_gadget(&balance, "cuckoo_clock")?;
    let setup = player.setup(&balance);
    assert_eq!(
        (&*setup.weapon, &*setup.gadget),
        ("bowling", "cuckoo_clock")
    );
    Ok(())
}

#[test]
fn the_care_plan_has_a_limit() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    player.bottles = 100_000;
    let open = player.articles(&balance).into_iter();
    let open = open.filter(|item| item.ware == Ware::Perk && item.is_open);
    let ids: Vec<String> = open.map(|item| item.id).collect();
    for id in &ids {
        player.buy(&balance, Ware::Perk, id)?;
    }
    let slots = player.slots(&balance);
    assert!(ids.len() > slots && player.equipped.len() == slots);
    let (first, last) = (ids.first().ok_or("none")?, ids.last().ok_or("none")?);
    assert_eq!(player.equip(&balance, last), Err(Refusal::NoSlot));
    player.unequip(first);
    player.equip(&balance, last)?;
    assert!(player.equipped.contains(last) && !player.equipped.contains(first));
    assert_eq!(
        player.equip(&balance, "immortality"),
        Err(Refusal::NotOwned)
    );
    Ok(())
}

#[test]
fn only_own_people_and_texts_can_be_chosen() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    player.choose_character(&balance, "grandma")?;
    assert_eq!(player.setup(&balance).character, "grandma");
    let refused = player.choose_character(&balance, "bowler");
    assert_eq!(refused, Err(Refusal::NotOwned));
    let texts = player.epitaphs(&balance);
    assert_eq!(texts.len(), 1);
    assert_eq!(
        player.choose_epitaph(&balance, "minister"),
        Err(Refusal::NotOwned)
    );
    // A save from somewhere else must not bring what the player does not have.
    player.character = "bowler".into();
    player.weapon = "washer".into();
    player.gadget = "emergency_button".into();
    player.equipped = vec!["elbows".into(), "nonsense".into()];
    assert_eq!(player.setup(&balance), Setup::default());
    Ok(())
}

#[test]
fn only_possible_assignments_open_and_one_can_be_swapped() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let count = balance.assignments.active;
    let mut seen = Vec::new();
    // Whoever does everything sees everything, as soon as everything is unlocked.
    for _ in 0..=balance.assignments.list.len() {
        assert!(player.active.len() <= count);
        for (order, _) in player
            .orders(&balance)
            .into_iter()
            .take(player.active.len())
        {
            let done = Standing {
                count: 0,
                steps: order.steps.len(),
            };
            seen.push(order.id.clone());
            player.assignments.insert(order.id.clone(), done);
        }
        player.refresh(&balance);
    }
    assert!(
        !seen.contains(&"in_pieces".to_owned()),
        "level 10 is closed"
    );
    player.open_levels = balance.run.care_levels.len();
    player.bottles = 100_000;
    for article in player.articles(&balance) {
        if article.ware != Ware::Perk {
            player.buy(&balance, article.ware, &article.id)?;
        }
    }
    player.refresh(&balance);
    assert_ne!(player.active, [""; 0]);

    let mut fresh = profile(&balance);
    let first = fresh.active.first().cloned().ok_or("no assignment")?;
    let others = fresh.active.clone();
    fresh.postpone(&balance, &first)?;
    assert!(fresh.active.len() == count && !fresh.active.contains(&first));
    assert_eq!(
        fresh.active.get(1..),
        others.get(1..),
        "the new one takes the place of the old one"
    );
    let second = fresh.active.first().cloned().ok_or("no assignment")?;
    assert_eq!(
        fresh.postpone(&balance, &second),
        Err(Refusal::AlreadySwapped)
    );
    Ok(())
}

#[test]
fn turning_around_at_the_door_earns_nothing() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let before = player.clone();
    for ending in [Ending::WentHome, Ending::Deserted] {
        player.finish_run(&balance, &run(ending, Vec::new())?, 0);
    }
    assert_eq!(player, before);
    Ok(())
}
