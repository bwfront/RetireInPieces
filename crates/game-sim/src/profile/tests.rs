mod economy;

use std::error::Error;

use game_data::{Assignment, Balance, Finish, Measure, RunFilter, Scope, Step};

use super::{Earnings, Profile, Record, Refusal, Source, Standing, Ware};
use crate::{Carried, Deeds, Ending, Kills, Past, Place, Score, Setup, Tally, orders};

type TestResult = Result<(), Box<dyn Error>>;

fn killed(enemy: &str, weapon: &str, gadget: &str, count: u32) -> Kills {
    Kills {
        enemy: enemy.into(),
        weapon: weapon.into(),
        gadget: gadget.into(),
        count,
    }
}

/// A run of ten minutes with one job, on the care level with this index.
fn past(ending: Ending, level: usize, kills: u32) -> Past {
    let tally = Tally {
        kills: [((0, 0), kills)].into(),
        deaths: 2,
        damage_taken: 50.0,
        best_streak: kills,
        ..Tally::default()
    };
    let deeds = Deeds {
        character: "caretaker".into(),
        weapons: vec![Carried {
            weapon: "minigun".into(),
            level: 8,
            evolved: true,
        }],
        kills: vec![
            killed("scooter", "minigun", "", kills),
            killed("leaf_blower", "", "handbag", 7),
        ],
        bottles_percent: 0.0,
        tally,
    };
    Past {
        ending,
        district: "suburb".into(),
        condition: None,
        level,
        seconds: 600.0,
        team_level: 21,
        jobs: vec!["callcenter".into()],
        score: Score {
            bottles: 40,
            ..Score::default()
        },
        deeds: vec![deeds],
    }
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
        objective: None,
        run: RunFilter::default(),
        steps: vec![Step {
            goal,
            bottles: 10,
            unlock: None,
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
fn assignments_count_only_what_fits() {
    let past = past(Ending::Lost, 4, 100);
    let count = |change: &dyn Fn(&mut Assignment)| {
        let mut wanted = assignment(Measure::Kills, 1);
        change(&mut wanted);
        orders::count(&wanted, &past, 0)
    };
    assert_eq!(count(&|_| {}), 107);
    assert_eq!(count(&|a| a.enemy = Some("scooter".into())), 100);
    assert_eq!(count(&|a| a.weapon = Some("minigun".into())), 100);
    assert_eq!(count(&|a| a.weapon = Some("shotgun".into())), 0);
    assert_eq!(count(&|a| a.gadget = Some("handbag".into())), 7);
    assert_eq!(count(&|a| a.measure = Measure::Jobs), 1);
    let bank = |a: &mut Assignment| {
        a.measure = Measure::Jobs;
        a.objective = Some("bottles".into());
    };
    assert_eq!(count(&bank), 0);
    assert_eq!(count(&|a| a.measure = Measure::Runs), 1);
    assert_eq!(count(&|a| a.measure = Measure::Streak), 100);
    assert_eq!(count(&|a| a.measure = Measure::Minutes), 10);
    assert_eq!(count(&|a| a.measure = Measure::Level), 21);
    assert_eq!(count(&|a| a.measure = Measure::Evolutions), 1);
    let filter = |change: &dyn Fn(&mut RunFilter)| count(&|a| change(&mut a.run)) > 0;
    assert!(filter(&|run| run.from_level = 5) && !filter(&|run| run.from_level = 6));
    assert!(filter(&|run| run.ending = Some(Finish::Lost)));
    assert!(!filter(&|run| run.ending = Some(Finish::Finished)));
    assert!(!filter(&|run| run.character = Some("grandma".into())));
    assert!(!filter(&|run| run.district = Some("estate".into())));
    assert!(!filter(&|run| run.condition = Some("full_moon".into())));
    assert!(filter(&|run| run.evolved = Some("minigun".into())));
    assert!(!filter(&|run| run.evolved = Some("shotgun".into())));
    assert!(filter(&|run| run.most_deaths = Some(2)));
    assert!(!filter(&|run| run.most_deaths = Some(1)));
    assert!(!filter(&|run| run.most_damage_taken = Some(49)));
    assert!(!filter(&|run| run.most_minutes = Some(9)));
    assert!(filter(&|run| run.most_weapons = Some(1)));
    assert!(!filter(&|run| run.most_weapons = Some(0)));
    assert!(!filter(&|run| run.fewest_players = 2));
    assert_eq!(orders::count(&assignment(Measure::Kills, 1), &past, 5), 0);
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
    let higher = long.steps.iter().cloned();
    let higher = higher.map(|step| Step { goal: 5, ..step });
    long.steps = long.steps.iter().cloned().chain(higher).collect();
    balance.assignments.active = 1;
    balance.assignments.list = vec![first, second, long];
    let mut player = profile(&balance);
    assert_eq!(player.active, ["first"]);
    let sixty = past(Ending::Lost, 0, 53);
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
fn everything_on_the_payslip_counts() -> TestResult {
    let mut balance = Balance::builtin()?;
    let pay = &mut balance.career.pay;
    (pay.minute, pay.level, pay.job, pay.win) = (2, 1, 15, 50);
    let mut player = profile(&balance);
    let lost = player
        .finish_run(&balance, &past(Ending::Lost, 0, 0), 0)
        .pay;
    let parts = (lost.time, lost.level, lost.jobs, lost.win, lost.found);
    assert_eq!(parts, (20, 20, 15, 0, 40));
    assert_eq!((lost.bonus, lost.care, lost.total()), (0, 0, 95));
    let mut hard = past(Ending::Finished, 4, 0);
    for deeds in &mut hard.deeds {
        deeds.bottles_percent = 10.0;
    }
    let won = player.finish_run(&balance, &hard, 0).pay;
    assert_eq!((won.win, won.bonus), (50, 145), "twice as much on level 5");
    assert_eq!((won.care, won.total()), (29, 319));
    let before = player.bottles;
    let mut short = past(Ending::Lost, 0, 0);
    short.score.bottles = 0;
    (short.seconds, short.team_level) = (61.0, 1);
    short.jobs.clear();
    let earned = player.finish_run(&balance, &short, 0);
    assert_eq!(earned.pay.total(), balance.career.pay.least);
    assert!(earned.experience > 0 && earned.pay.allowance > 0);
    assert_eq!(player.bottles, before + earned.all_bottles());
    assert_eq!((player.records.lost, player.records.finished), (2, 1));
    Ok(())
}

#[test]
fn a_win_on_the_highest_open_level_opens_the_next() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let open = player.levels(&balance);
    let lost = player.finish_run(&balance, &past(Ending::Lost, open - 1, 0), 0);
    assert_eq!((lost.opened_level, lost.stamp), (None, None));
    let easy = player.finish_run(&balance, &past(Ending::Finished, 0, 0), 0);
    assert_eq!((easy.opened_level, easy.stamp), (None, Some(1)));
    let won = past(Ending::Finished, open - 1, 0);
    let first = player.finish_run(&balance, &won, 0);
    assert_eq!(
        (first.opened_level, first.stamp),
        (Some(open + 1), Some(open))
    );
    let again = player.finish_run(&balance, &won, 0);
    assert_eq!((again.opened_level, again.stamp), (None, None));
    assert_eq!(player.stamps.get("caretaker"), Some(&open));
    player.open_levels = 99;
    assert_eq!(player.levels(&balance), balance.run.care_levels.len());
    Ok(())
}

#[test]
fn ranks_bring_everything_on_the_way() -> TestResult {
    let mut balance = Balance::builtin()?;
    balance.assignments.list.clear();
    let mut player = profile(&balance);
    let first = player.rank(&balance).0;
    player.bought.insert("crutches".into());
    let price = balance.upgrades.list.iter().find(|u| u.id == "crutches");
    let price = price.ok_or("no crutches")?.price;
    for rank in &mut balance.career.ranks {
        if rank.id == "bingo" {
            rank.unlock = Some("crutches".into());
        }
    }
    balance.career.experience.run = 1_000_000;
    let earned = player.finish_run(&balance, &past(Ending::Lost, 0, 0), 0);
    let (last, _, next) = player.rank(&balance);
    assert_eq!((first, last, next), (1, balance.career.ranks.len(), None));
    assert_eq!(earned.awards.len(), last - first);
    assert!(player.unlocked(&balance).contains(&"officer".to_owned()));
    let unlocks = earned.awards.iter().filter_map(|a| a.unlock.as_ref());
    let unlocks: Vec<_> = unlocks.collect();
    assert_eq!(unlocks, ["officer"], "the crutches are paid back instead");
    let bottles = |id: &str| {
        let mut awards = earned.awards.iter();
        let mut ranks = balance.career.ranks.iter();
        let award = awards.find(|a| matches!(&a.source, Source::Rank { id: own, .. } if own == id));
        Some(award?.bottles - ranks.find(|rank| rank.id == id)?.bottles)
    };
    assert_eq!(bottles("bingo"), Some(price));
    Ok(())
}

#[test]
fn records_are_only_news_when_something_was_there_before() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let good = past(Ending::Finished, 2, 53);
    let better = Past {
        level: 3,
        seconds: 700.0,
        ..good.clone()
    };
    assert_eq!(player.finish_run(&balance, &good, 0).records, []);
    let broken = player.finish_run(&balance, &better, 0).records;
    assert_eq!(broken, [Record::HighestLevel(4), Record::LongestRun(700)]);
    assert_eq!(player.finish_run(&balance, &good, 0).records, []);
    assert_eq!((player.records.runs, player.records.kills), (3, 159));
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
    player.bottles = 1_000_000;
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
    let mut price = 0;
    let mut last = 0;
    for level in 0..cheap.levels {
        let next = cheap.price_after(level).ok_or("no price")?;
        assert!(next > last, "level {level} is not dearer");
        (last, price) = (next, price + next);
        player.buy(&balance, Ware::Perk, &cheap.id)?;
    }
    assert_eq!(
        player.buy(&balance, Ware::Perk, &cheap.id),
        Err(Refusal::Owned)
    );
    assert_eq!(player.bottles, 1_000_000 - price);
    let own = player.setup(&balance).perks.len();
    assert_eq!(own, usize::from(cheap.levels), "everything always applies");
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
fn the_next_run_goes_to_the_same_place_if_it_is_open() -> TestResult {
    let balance = Balance::builtin()?;
    let mut player = profile(&balance);
    let usual = Place {
        level: balance.run.usual_level - 1,
        ..Place::default()
    };
    assert_eq!(player.place(&balance), usual);
    let mut closed = balance.town.districts.iter().filter(|item| !item.is_free());
    let closed = closed.next().ok_or("all districts are free")?;
    player.district.clone_from(&closed.id);
    let condition = balance.run.conditions.last().ok_or("no condition")?;
    player.condition.clone_from(&condition.id);
    player.level = Some(99);
    let place = player.place(&balance);
    assert_eq!(place.district, 0, "nobody has paid for it");
    assert_eq!(place.condition, Some(balance.run.conditions.len() - 1));
    assert_eq!(place.level, player.levels(&balance) - 1);
    player.bottles = closed.price;
    player.buy(&balance, Ware::District, &closed.id)?;
    let there = player.place(&balance).district;
    let district = balance.town.districts.get(there).ok_or("nowhere")?;
    assert_eq!(district.id, closed.id);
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
    player.perks = [("elbows".to_owned(), 9), ("nonsense".to_owned(), 1)].into();
    let known = Setup {
        perks: vec!["elbows".into()],
        ..Setup::default()
    };
    assert_eq!(player.setup(&balance), known);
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
    let short = Past {
        seconds: 40.0,
        ..past(Ending::Deserted, 0, 0)
    };
    let earned = player.finish_run(&balance, &short, 0);
    assert_eq!((earned, player), (Earnings::default(), before));
    Ok(())
}
