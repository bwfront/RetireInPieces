//! What a player keeps from run to run: deposit bottles, everything bought with them, assignments,
//! experience, and records. Saving it is somebody else's job.

use std::collections::{BTreeMap, BTreeSet};

use game_data::{Assignment, Balance, Character, Measure, Rank, Scope, Step};

use crate::{Ending, Run, Setup, orders};

/// How far an assignment is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Standing {
    pub count: u32,
    /// Steps that are done and paid.
    pub steps: usize,
}

/// The best and the sum of all runs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Records {
    /// Highest care level with a finished job, counted from 1.
    pub highest_level: usize,
    /// Seconds of the fastest run with all trips.
    pub fastest_run: Option<u32>,
    pub most_kills: u32,
    pub longest_streak: u32,
    pub most_bottles: u32,
    pub runs: u32,
    pub finished: u32,
    pub went_home: u32,
    pub lost: u32,
    pub jobs: u32,
    pub kills: u32,
    pub deaths: u32,
    pub bottles: u32,
    pub meters: u32,
    pub seconds: u32,
    /// Euros.
    pub pension_saved: u64,
}

/// A record that was just broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Record {
    /// Counted from 1.
    HighestLevel(usize),
    /// In seconds.
    FastestRun(u32),
    MostKills(u32),
    LongestStreak(u32),
    MostBottles(u32),
}

/// Why something cannot be bought or chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("this does not exist or is not for sale")]
    Unknown,
    #[error("the player already has it")]
    Owned,
    #[error("the player does not have it yet")]
    NotOwned,
    #[error("not enough deposit bottles")]
    TooExpensive,
    #[error("the rank is too low")]
    RankTooLow,
    #[error("the care plan is full")]
    NoSlot,
    #[error("only one assignment can be swapped between two runs")]
    AlreadySwapped,
}

/// Kinds of things for sale. Texts for them have keys like `weapon.<id>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ware {
    Weapon,
    Upgrade,
    Character,
    Perk,
    Gadget,
}

/// Something the player can buy now or later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub ware: Ware,
    pub id: String,
    pub price: u32,
    /// The level of a perk after buying it, counted from 1.
    pub level: usize,
    /// The number of the rank it needs, counted from 1. 0 for none.
    pub rank: usize,
    /// Whether the rank is reached.
    pub is_open: bool,
}

/// What brought an award.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A step of an assignment, counted from 0.
    Assignment { id: String, step: usize },
    /// Number of a rank, counted from 1.
    Rank { id: String, number: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Award {
    pub source: Source,
    /// Deposit bottles, also instead of something that the player already owned.
    pub bottles: u32,
    /// ID of a weapon, an upgrade, or a character that is new.
    pub unlock: Option<String>,
    pub slot: bool,
    pub epitaph: Option<String>,
}

/// How far a run brought an assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advance {
    pub id: String,
    pub before: u32,
    pub after: u32,
}

/// What a run brought.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Earnings {
    /// Deposit bottles from the run itself.
    pub bottles: u32,
    /// The part of them that the ministry added because there were so few.
    pub allowance: u32,
    pub experience: u32,
    pub advances: Vec<Advance>,
    pub awards: Vec<Award>,
    pub records: Vec<Record>,
    /// The highest open care level, counted from 1, if it is a new one.
    pub opened_level: Option<usize>,
}

impl Earnings {
    /// All deposit bottles together.
    pub fn all_bottles(&self) -> u32 {
        let awards = self.awards.iter().map(|award| award.bottles);
        awards.fold(self.bottles, u32::saturating_add)
    }
}

/// The player at one computer. All fields are plain, so that they are easy to save, and every method
/// copes with values that no longer fit the data.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Profile {
    /// The care level from last time, counted from 0. `None` before the first trip.
    pub level: Option<usize>,
    pub bottles: u32,
    /// IDs of bought weapons, gadgets, upgrades, and characters.
    pub bought: BTreeSet<String>,
    /// Levels of the bought perks.
    pub perks: BTreeMap<String, usize>,
    /// IDs of the perks in the slots.
    pub equipped: Vec<String>,
    /// ID of the chosen character. Empty for the first one.
    pub character: String,
    /// ID of the chosen weapon. Empty for the character's own.
    pub weapon: String,
    /// ID of the chosen gadget. Empty for the one from the ministry.
    pub gadget: String,
    /// ID of the text on the grave. Empty for the first one.
    pub epitaph: String,
    /// How many care levels are open.
    pub open_levels: usize,
    /// Of a whole life.
    pub experience: u32,
    pub assignments: BTreeMap<String, Standing>,
    /// IDs of the assignments that are open, without the long-term ones.
    pub active: Vec<String>,
    /// IDs of assignments the player did not like. They come last.
    pub postponed: Vec<String>,
    /// Whether an assignment was swapped since the last run.
    pub swapped: bool,
    /// Names of what the player has looked at, so that it is not announced again.
    pub seen: BTreeSet<String>,
    pub records: Records,
}

fn price(balance: &Balance, id: &str) -> Option<u32> {
    let weapons = balance.weapons.iter().map(|item| (&item.id, item.price));
    let upgrades = balance.upgrades.list.iter();
    let upgrades = upgrades.map(|item| (&item.id, item.price));
    let characters = balance.characters.iter();
    let characters = characters.map(|item| (&item.id, item.price));
    let gadgets = balance.gadgets.iter().map(|item| (&item.id, item.price));
    let mut all = weapons.chain(gadgets).chain(upgrades).chain(characters);
    all.find(|(other, _)| *other == id).map(|(_, price)| price)
}

impl Profile {
    /// The number of the rank, counted from 1, the rank itself, and the next one.
    pub fn rank<'a>(&self, balance: &'a Balance) -> (usize, Option<&'a Rank>, Option<&'a Rank>) {
        let ranks = &balance.career.ranks;
        let number = self.rank_number(balance);
        (
            number,
            ranks.get(number.saturating_sub(1)),
            ranks.get(number),
        )
    }

    fn rank_number(&self, balance: &Balance) -> usize {
        let ranks = balance.career.ranks.iter();
        ranks
            .take_while(|rank| rank.experience <= self.experience)
            .count()
    }

    fn ranks<'a>(&self, balance: &'a Balance) -> impl Iterator<Item = &'a Rank> {
        balance.career.ranks.iter().take(self.rank_number(balance))
    }

    /// Steps of assignments that are done.
    fn steps<'a>(&self, balance: &'a Balance) -> impl Iterator<Item = &'a Step> {
        balance.assignments.list.iter().flat_map(|assignment| {
            let done = self.standing(&assignment.id).steps;
            assignment.steps.iter().take(done)
        })
    }

    pub fn standing(&self, assignment: &str) -> Standing {
        self.assignments
            .get(assignment)
            .copied()
            .unwrap_or_default()
    }

    /// How many perks fit into the care plan.
    pub fn slots(&self, balance: &Balance) -> usize {
        let ranks = self.ranks(balance).filter(|rank| rank.slot).count();
        let steps = self.steps(balance).filter(|step| step.slot).count();
        (balance.perks.slots + ranks + steps).min(balance.perks.most_slots)
    }

    /// IDs of the texts the player may put on the grave.
    pub fn epitaphs<'a>(&self, balance: &'a Balance) -> Vec<&'a str> {
        let ranks = self.ranks(balance);
        ranks.filter_map(|rank| rank.epitaph.as_deref()).collect()
    }

    /// IDs of all weapons, gadgets, upgrades, and characters that were bought or earned.
    pub fn unlocked(&self, balance: &Balance) -> Vec<String> {
        let ranks = self.ranks(balance).filter_map(|rank| rank.unlock.as_ref());
        let steps = self.steps(balance).filter_map(|step| step.unlock.as_ref());
        let mut all = self.bought.clone();
        all.extend(ranks.chain(steps).cloned());
        all.into_iter().collect()
    }

    fn has_character(&self, balance: &Balance, character: &Character) -> bool {
        character.is_free() || self.unlocked(balance).contains(&character.id)
    }

    /// Whether the player may start with this weapon.
    fn has_weapon(&self, balance: &Balance, id: &str) -> bool {
        let free = balance.weapon(id).is_some_and(|weapon| weapon.price == 0);
        free || (balance.weapon(id).is_some() && self.unlocked(balance).iter().any(|own| own == id))
    }

    /// Whether the player may start with this gadget.
    fn has_gadget(&self, balance: &Balance, id: &str) -> bool {
        let mut gadgets = balance.gadgets.iter();
        let gadget = gadgets.find(|gadget| gadget.id == id);
        gadget.is_some_and(|gadget| {
            gadget.price == 0 || self.unlocked(balance).iter().any(|own| own == id)
        })
    }

    /// Everyone the player can choose, and everyone they cannot choose yet.
    pub fn characters<'a>(&self, balance: &'a Balance) -> Vec<(&'a Character, bool)> {
        let characters = balance.characters.iter();
        characters
            .map(|character| (character, self.has_character(balance, character)))
            .collect()
    }

    /// Everything for sale that the player does not have yet, the cheapest first. What needs a higher
    /// rank comes last.
    pub fn articles(&self, balance: &Balance) -> Vec<Article> {
        let unlocked = self.unlocked(balance);
        let rank = self.rank_number(balance);
        let weapons = balance.weapons.iter();
        let weapons = weapons.map(|item| (Ware::Weapon, &item.id, item.price));
        let upgrades = balance.upgrades.list.iter();
        let upgrades = upgrades.map(|item| (Ware::Upgrade, &item.id, item.price));
        let characters = balance.characters.iter();
        let characters = characters.map(|item| (Ware::Character, &item.id, item.price));
        let gadgets = balance.gadgets.iter();
        let gadgets = gadgets.map(|item| (Ware::Gadget, &item.id, item.price));
        let things = weapons.chain(gadgets).chain(upgrades).chain(characters);
        let things = things.filter(|(_, id, price)| *price > 0 && !unlocked.contains(id));
        let things = things.map(|(ware, id, price)| Article {
            ware,
            id: id.clone(),
            price,
            level: 1,
            rank: 0,
            is_open: true,
        });
        let perks = balance.perks.list.iter().filter_map(|perk| {
            let level = self.perks.get(&perk.id).copied().unwrap_or(0);
            Some(Article {
                ware: Ware::Perk,
                id: perk.id.clone(),
                price: perk.levels.get(level)?.price,
                level: level + 1,
                rank: perk.rank,
                is_open: perk.rank <= rank,
            })
        });
        let mut all: Vec<Article> = things.chain(perks).collect();
        all.sort_by_key(|article| {
            let wait = if article.is_open { 0 } else { article.rank };
            (wait, article.price)
        });
        all
    }

    /// Buys something, or the next level of a perk. A new perk goes into a free slot right away.
    ///
    /// # Errors
    /// Says why not.
    pub fn buy(&mut self, balance: &Balance, ware: Ware, id: &str) -> Result<(), Refusal> {
        let mut articles = self.articles(balance).into_iter();
        let Some(article) = articles.find(|item| item.ware == ware && item.id == id) else {
            let is_own =
                self.perks.contains_key(id) || self.unlocked(balance).iter().any(|o| o == id);
            return Err(if is_own {
                Refusal::Owned
            } else {
                Refusal::Unknown
            });
        };
        if !article.is_open {
            return Err(Refusal::RankTooLow);
        }
        let left = self.bottles.checked_sub(article.price);
        self.bottles = left.ok_or(Refusal::TooExpensive)?;
        if ware == Ware::Perk {
            self.perks.insert(article.id, article.level);
            if article.level == 1 && self.equipped.len() < self.slots(balance) {
                self.equipped.push(id.to_owned());
            }
        } else {
            self.bought.insert(article.id);
        }
        Ok(())
    }

    /// Puts a perk into a free slot.
    ///
    /// # Errors
    /// Says why not.
    pub fn equip(&mut self, balance: &Balance, perk: &str) -> Result<(), Refusal> {
        if !self.perks.contains_key(perk) {
            return Err(Refusal::NotOwned);
        }
        if self.equipped.iter().any(|own| own == perk) {
            return Ok(());
        }
        if self.equipped.len() >= self.slots(balance) {
            return Err(Refusal::NoSlot);
        }
        self.equipped.push(perk.to_owned());
        Ok(())
    }

    /// Takes a perk out of its slot.
    pub fn unequip(&mut self, perk: &str) {
        self.equipped.retain(|own| own != perk);
    }

    /// Chooses who goes on the next run. They bring their own weapon.
    ///
    /// # Errors
    /// Says why not.
    pub fn choose_character(&mut self, balance: &Balance, id: &str) -> Result<(), Refusal> {
        let mut characters = balance.characters.iter();
        let character = characters.find(|character| character.id == id);
        if !self.has_character(balance, character.ok_or(Refusal::Unknown)?) {
            return Err(Refusal::NotOwned);
        }
        id.clone_into(&mut self.character);
        self.weapon.clear();
        Ok(())
    }

    /// Chooses the weapon for the start of the next run. An empty ID is the character's own.
    ///
    /// # Errors
    /// Says why not.
    pub fn choose_weapon(&mut self, balance: &Balance, id: &str) -> Result<(), Refusal> {
        if !id.is_empty() && !self.has_weapon(balance, id) {
            return Err(Refusal::NotOwned);
        }
        id.clone_into(&mut self.weapon);
        Ok(())
    }

    /// Chooses the gadget for the start of the next run. An empty ID is the one from the ministry.
    ///
    /// # Errors
    /// Says why not.
    pub fn choose_gadget(&mut self, balance: &Balance, id: &str) -> Result<(), Refusal> {
        if !id.is_empty() && !self.has_gadget(balance, id) {
            return Err(Refusal::NotOwned);
        }
        id.clone_into(&mut self.gadget);
        Ok(())
    }

    /// Chooses what stands on the grave.
    ///
    /// # Errors
    /// Says why not.
    pub fn choose_epitaph(&mut self, balance: &Balance, id: &str) -> Result<(), Refusal> {
        if !self.epitaphs(balance).contains(&id) {
            return Err(Refusal::NotOwned);
        }
        id.clone_into(&mut self.epitaph);
        Ok(())
    }

    /// What the player brings to the next run. Leaves out whatever they do not have.
    pub fn setup(&self, balance: &Balance) -> Setup {
        let mut characters = balance.characters.iter();
        let character = characters.find(|character| character.id == self.character);
        let character = character.filter(|character| self.has_character(balance, character));
        let mut perks: Vec<(&String, usize)> = Vec::new();
        for id in &self.equipped {
            let mut list = balance.perks.list.iter();
            let level = self.perks.get(id).copied().unwrap_or(0);
            let known = list.find(|perk| perk.id == *id);
            let level = known.map_or(0, |perk| level.min(perk.levels.len()));
            if level > 0 && perks.iter().all(|(other, _)| *other != id) {
                perks.push((id, level));
            }
        }
        perks.truncate(self.slots(balance));
        Setup {
            character: character.map_or_else(String::new, |character| character.id.clone()),
            weapon: if self.has_weapon(balance, &self.weapon) {
                self.weapon.clone()
            } else {
                String::new()
            },
            gadget: if self.has_gadget(balance, &self.gadget) {
                self.gadget.clone()
            } else {
                String::new()
            },
            perks: perks
                .into_iter()
                .flat_map(|(id, level)| (0..level).map(|_| id.clone()))
                .collect(),
        }
    }

    /// Whether the player already has what it takes.
    fn is_possible(&self, balance: &Balance, assignment: &Assignment) -> bool {
        let characters = self.characters(balance);
        let mut own = characters.iter().filter(|(_, has)| *has);
        let open = self.open_levels.max(balance.run.open_levels);
        let character = assignment.run.character.as_ref();
        let weapon = assignment.weapon.as_ref();
        let gadget = assignment.gadget.as_ref();
        assignment.trip.from_level <= open
            && character.is_none_or(|id| own.clone().any(|(character, _)| character.id == *id))
            && gadget.is_none_or(|id| self.has_gadget(balance, id))
            && weapon.is_none_or(|id| {
                self.has_weapon(balance, id)
                    || own.any(|(character, _)| character.weapon.as_ref() == Some(id))
            })
    }

    /// Fills up the open assignments. Call it once after loading; every run does it by itself.
    pub fn refresh(&mut self, balance: &Balance) {
        let list = &balance.assignments.list;
        let is_open = |profile: &Self, item: &Assignment| {
            !item.long_term && profile.standing(&item.id).steps < item.steps.len()
        };
        let mut active = std::mem::take(&mut self.active);
        active.retain(|id| {
            list.iter()
                .any(|item| item.id == *id && is_open(self, item))
        });
        active.truncate(balance.assignments.active);
        let mut waiting: Vec<&Assignment> = list
            .iter()
            .filter(|item| is_open(self, item) && !active.contains(&item.id))
            .filter(|item| self.is_possible(balance, item))
            .collect();
        waiting.sort_by_key(|item| {
            let postponed = self.postponed.iter().position(|id| *id == item.id);
            (postponed.map_or(0, |place| place + 1), item.tier)
        });
        let free = balance.assignments.active.saturating_sub(active.len());
        active.extend(waiting.into_iter().take(free).map(|item| item.id.clone()));
        self.postponed.retain(|id| !active.contains(id));
        self.active = active;
    }

    /// Swaps an open assignment for another one. It comes back when there is nothing else to do.
    ///
    /// # Errors
    /// Says why not.
    pub fn postpone(&mut self, balance: &Balance, id: &str) -> Result<(), Refusal> {
        if self.swapped {
            return Err(Refusal::AlreadySwapped);
        }
        let place = self.active.iter().position(|open| open == id);
        let place = place.ok_or(Refusal::Unknown)?;
        self.postponed.push(self.active.remove(place));
        let others = self.active.clone();
        self.refresh(balance);
        // The new one lies where the old one was.
        let new = self.active.iter().position(|id| !others.contains(id));
        if let Some(new) = new {
            let id = self.active.remove(new);
            self.active.insert(place.min(self.active.len()), id);
        }
        self.swapped = true;
        Ok(())
    }

    /// The open assignments and then the long-term ones, with how far they are.
    pub fn orders<'a>(&self, balance: &'a Balance) -> Vec<(&'a Assignment, Standing)> {
        let list = || balance.assignments.list.iter();
        let active = self.active.iter();
        let active = active.filter_map(|id| list().find(|item| item.id == *id));
        active
            .chain(list().filter(|item| item.long_term))
            .map(|item| (item, self.standing(&item.id)))
            .collect()
    }

    /// Remembers the care levels a run has opened, so that nothing is lost when the game is closed.
    pub fn open(&mut self, run: &Run) {
        self.open_levels = self.open_levels.max(run.open_levels());
    }

    /// Everything a finished run brings to one of its players. `balance` is the full one, because the
    /// one of the run lacks what is locked. Call it once per run.
    pub fn finish_run(&mut self, balance: &Balance, run: &Run, player: usize) -> Earnings {
        let Some(ending) = run.ending() else {
            return Earnings::default();
        };
        let saved = run.team().score.bottles;
        // Whoever turns around at the front door has not worked.
        if run.log().is_empty() {
            self.bottles = self.bottles.saturating_add(saved);
            return Earnings {
                bottles: saved,
                ..Earnings::default()
            };
        }
        let bottles = saved.max(balance.career.least_bottles);
        let known = self.open_levels.max(balance.run.open_levels);
        self.open(run);
        let mut earnings = Earnings {
            bottles,
            allowance: bottles - saved,
            experience: experience(balance, run, player),
            opened_level: (self.open_levels > known).then_some(self.open_levels),
            ..Earnings::default()
        };
        // Whatever the player owned before is worth its price when they earn it.
        let owned = self.unlocked(balance);
        let refund = |id: Option<&String>| {
            let known = id.filter(|id| owned.contains(id));
            known.and_then(|id| price(balance, id)).unwrap_or(0)
        };
        let fresh = |id: &Option<String>| id.clone().filter(|id| !owned.contains(id));
        for (assignment, before) in self.orders(balance) {
            let after = advance(assignment, before, orders::count(assignment, run, player));
            if after == before {
                continue;
            }
            earnings.advances.push(Advance {
                id: assignment.id.clone(),
                before: before.count,
                after: after.count,
            });
            let steps = assignment.steps.iter().enumerate();
            let done = steps.take(after.steps).skip(before.steps);
            earnings.awards.extend(done.map(|(step, prize)| Award {
                source: Source::Assignment {
                    id: assignment.id.clone(),
                    step,
                },
                bottles: prize.bottles + refund(prize.unlock.as_ref()),
                unlock: fresh(&prize.unlock),
                slot: prize.slot,
                epitaph: None,
            }));
            self.assignments.insert(assignment.id.clone(), after);
        }
        let before = self.rank_number(balance);
        self.experience = self.experience.saturating_add(earnings.experience);
        let ranks = self.ranks(balance).enumerate().skip(before);
        earnings.awards.extend(ranks.map(|(index, rank)| Award {
            source: Source::Rank {
                id: rank.id.clone(),
                number: index + 1,
            },
            bottles: rank.bottles + refund(rank.unlock.as_ref()),
            unlock: fresh(&rank.unlock),
            slot: rank.slot,
            epitaph: rank.epitaph.clone(),
        }));
        earnings.records = self.records.add(run, player, ending);
        self.records.bottles = self.records.bottles.saturating_add(earnings.all_bottles());
        self.bottles = self.bottles.saturating_add(earnings.all_bottles());
        self.swapped = false;
        self.refresh(balance);
        earnings
    }
}

/// Where an assignment stands after this much more.
fn advance(assignment: &Assignment, before: Standing, amount: u32) -> Standing {
    let adds_up = assignment.within == Scope::Career && assignment.measure != Measure::Streak;
    let count = if adds_up {
        before.count.saturating_add(amount)
    } else {
        before.count.max(amount)
    };
    let reached = assignment.steps.iter().filter(|step| step.goal <= count);
    Standing {
        count,
        steps: reached.count().max(before.steps),
    }
}

fn experience(balance: &Balance, run: &Run, player: usize) -> u32 {
    let worth = &balance.career.experience;
    let mut all = worth.run;
    for trip in run.log() {
        if trip.outcome != crate::Outcome::Lost {
            all += worth.trip;
        }
        if trip.is_job_done() {
            let level = u32::try_from(trip.level).unwrap_or_default();
            all += worth.job + worth.job * worth.level_percent * level / 100; // not-balance: percent
        }
    }
    let tally = run.tally(player);
    all += tally.all_kills() / worth.kills_per_point + tally.deaths * worth.death;
    if run.ending() == Some(Ending::Finished) {
        all += worth.finished;
    }
    all
}

impl Records {
    /// Adds a run and returns the records it broke. The first run breaks none.
    fn add(&mut self, run: &Run, player: usize, ending: Ending) -> Vec<Record> {
        let old = self.clone();
        let tally = run.tally(player);
        let seconds = orders::duration(run);
        let score = run.team().score;
        let done = || run.log().iter().filter(|trip| trip.is_job_done());
        let kills = tally.all_kills();
        let sum = |all: &mut u32, more: u32| *all = all.saturating_add(more);
        sum(&mut self.runs, 1);
        sum(
            match ending {
                Ending::Finished => &mut self.finished,
                Ending::WentHome => &mut self.went_home,
                Ending::Lost | Ending::Deserted => &mut self.lost,
            },
            1,
        );
        sum(&mut self.jobs, u32::try_from(done().count()).unwrap_or(0));
        sum(&mut self.kills, kills);
        sum(&mut self.deaths, tally.deaths);
        sum(&mut self.meters, crate::tally::whole(tally.meters));
        sum(&mut self.seconds, seconds);
        self.pension_saved = self.pension_saved.saturating_add(score.pension_saved);
        let highest = done().map(|trip| trip.level + 1).max().unwrap_or(0);
        self.highest_level = self.highest_level.max(highest);
        self.most_kills = self.most_kills.max(kills);
        self.longest_streak = self.longest_streak.max(tally.best_streak);
        self.most_bottles = self.most_bottles.max(score.bottles);
        if ending == Ending::Finished {
            self.fastest_run = Some(self.fastest_run.map_or(seconds, |best| best.min(seconds)));
        }
        let fastest = self.fastest_run.filter(|_| old.fastest_run.is_some());
        let fastest = fastest.filter(|_| self.fastest_run != old.fastest_run);
        [
            (self.highest_level > old.highest_level)
                .then_some(Record::HighestLevel(self.highest_level)),
            fastest.map(Record::FastestRun),
            (self.most_kills > old.most_kills).then_some(Record::MostKills(self.most_kills)),
            (self.longest_streak > old.longest_streak)
                .then_some(Record::LongestStreak(self.longest_streak)),
            (self.most_bottles > old.most_bottles)
                .then_some(Record::MostBottles(self.most_bottles)),
        ]
        .into_iter()
        .flatten()
        .filter(|_| old.runs > 0)
        .collect()
    }
}

#[cfg(test)]
mod tests;
