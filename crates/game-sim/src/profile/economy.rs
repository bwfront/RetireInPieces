//! A small model of how long the shop lasts. It does not play: it makes up results of runs that get
//! better with practice and with the care plan, and lets a player spend everything they earn.

use std::error::Error;

use game_data::Balance;

use super::{Profile, Ware};
use crate::math::Rng;
use crate::{Carried, Deeds, Ending, Kills, Past, Score, Tally};

type TestResult = Result<(), Box<dyn Error>>;

/// The menus, the cards, and a cup of coffee between two runs.
const BREAK_MINUTES: f32 = 3.0;
const EVENING_HOURS: f32 = 2.0;

struct Player {
    profile: Profile,
    rng: Rng,
    hours: f32,
    runs: u16,
}

/// How a run on the way to everything went.
#[derive(Debug, Clone, Copy)]
struct Mark {
    hours: f32,
    /// Things and levels bought or unlocked with this run.
    fresh: usize,
    /// Share of everything that the player has.
    owned: f32,
}

fn count(amount: usize) -> f32 {
    u16::try_from(amount).map_or(f32::MAX, f32::from)
}

impl Player {
    fn new(balance: &Balance, seed: u64) -> Self {
        let mut profile = Profile::default();
        profile.refresh(balance);
        Self {
            profile,
            rng: Rng::new(seed),
            hours: 0.0,
            runs: 0,
        }
    }

    /// The chance to win on a care level, counted from 0. Practice and the care plan help.
    fn chance(&self, level: usize) -> f32 {
        let bought: u16 = self.profile.perks.values().map(|own| u16::from(*own)).sum();
        let practice = (f32::from(self.runs) / 6.0).min(5.0);
        let strength = f32::from(bought).mul_add(0.05, practice);
        (strength - count(level) + 0.3)
            .mul_add(0.25, 0.0)
            .clamp(0.02, 0.85)
    }

    fn play(&mut self, balance: &Balance) -> Past {
        let open = self.profile.levels(balance);
        let bold = (0..open).rev().find(|level| self.chance(*level) > 0.35);
        let level = bold.unwrap_or(0);
        let won = self.rng.range(0.0, 1.0) < self.chance(level);
        let experience = (f32::from(self.runs) / 10.0).min(1.0);
        let minutes = if won {
            20.0
        } else {
            experience.mul_add(6.0, self.rng.range(5.0, 11.0))
        };
        self.hours += (minutes + BREAK_MINUTES) / 60.0;
        self.runs += 1;
        let whole = crate::tally::whole;
        let kills = whole(minutes * minutes * (12.0 + count(level)));
        let deeds = Deeds {
            character: "caretaker".into(),
            weapons: vec![
                Carried {
                    evolved: minutes > 14.0,
                    ..Carried::default()
                };
                5
            ],
            kills: ["scooter", "leaf_blower", "scammer"]
                .map(|enemy| Kills {
                    enemy: enemy.into(),
                    weapon: "minigun".into(),
                    gadget: String::new(),
                    count: kills / 3,
                })
                .to_vec(),
            bottles_percent: (balance.perks.list.iter())
                .map(|perk| {
                    let own = self.profile.perks.get(&perk.id).copied().unwrap_or(0);
                    f32::from(own) * perk.effect.habit.bottles_percent
                })
                .sum(),
            tally: Tally {
                kills: [((0, 0), kills)].into(),
                deaths: 4,
                best_streak: kills / 2,
                meters: minutes * 180.0,
                dashes: whole(minutes * 8.0),
                upgrades: whole(minutes * 1.5),
                pills: 3,
                ..Tally::default()
            },
        };
        Past {
            ending: if won { Ending::Finished } else { Ending::Lost },
            district: "suburb".into(),
            condition: None,
            level,
            seconds: minutes * 60.0,
            team_level: whole(minutes * 2.0),
            jobs: vec!["callcenter".into(); usize::from(minutes > 9.0)],
            score: Score {
                bottles: whole(minutes * 1.5),
                ..Score::default()
            },
            deeds: vec![deeds],
        }
    }

    /// Things and levels the player has.
    fn owned(&self, balance: &Balance) -> usize {
        let levels = self.profile.perks.values().map(|own| usize::from(*own));
        levels.sum::<usize>() + self.profile.unlocked(balance).len()
    }

    /// Plays a run and spends everything, the cheapest first.
    fn evening(&mut self, balance: &Balance) -> Result<usize, Box<dyn Error>> {
        let before = self.owned(balance);
        let past = self.play(balance);
        self.profile.finish_run(balance, &past, 0);
        loop {
            let mut wares = self.profile.affordable(balance).into_iter();
            let Some(ware) = wares.next() else { break };
            self.profile.buy(balance, ware.ware, &ware.id)?;
        }
        Ok(self.owned(balance) - before)
    }
}

/// Plays until everything is bought.
fn career(balance: &Balance, seed: u64) -> Result<Vec<Mark>, Box<dyn Error>> {
    let mut player = Player::new(balance, seed);
    let goods = player.profile.articles(balance).into_iter();
    let goods = goods.filter(|article| article.ware != Ware::Perk).count();
    let levels = balance
        .perks
        .list
        .iter()
        .map(|perk| usize::from(perk.levels));
    let earned = balance.characters.iter().filter(|item| item.earned).count();
    let all = count(goods + earned + levels.sum::<usize>());
    let mut marks = Vec::new();
    while !player.profile.articles(balance).is_empty() {
        let fresh = player.evening(balance)?;
        let owned = count(player.owned(balance)) / all;
        marks.push(Mark {
            hours: player.hours,
            fresh,
            owned,
        });
        if player.hours > 500.0 {
            return Err(format!("still not done: {:?}", marks.last()).into());
        }
    }
    Ok(marks)
}

#[test]
fn the_shop_lasts_for_dozens_of_hours() -> TestResult {
    let balance = Balance::builtin()?;
    for seed in 0..8 {
        let marks = career(&balance, seed)?;
        let first = marks.first().ok_or("no run")?;
        assert!(first.fresh > 0, "nothing after the very first run");
        let evening = marks.iter().take_while(|mark| mark.hours < EVENING_HOURS);
        let fresh: usize = evening.map(|mark| mark.fresh).sum();
        assert!(fresh >= 6, "only {fresh} new things on the first evening");
        let early = marks.iter().take(25);
        let empty = early.filter(|mark| mark.fresh == 0).count();
        assert!(empty <= 3, "{empty} of the first 25 runs brought nothing");
        let week = marks.iter().find(|mark| mark.hours > 10.0);
        let owned = week.map_or(1.0, |mark| mark.owned);
        assert!(owned < 0.7, "{owned:.2} of everything after ten hours");
        let hours = marks.last().map_or(0.0, |mark| mark.hours);
        assert!((40.0..90.0).contains(&hours), "it lasts {hours:.0} hours");
    }
    Ok(())
}
