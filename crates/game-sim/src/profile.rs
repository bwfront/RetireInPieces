//! What a player keeps from run to run: deposit bottles, everything bought with them, assignments,
//! experience, and records. Saving it is somebody else's job.

use std::collections::{BTreeMap, BTreeSet};

use game_data::{Assignment, Balance, Character, District, Rank, Step};

use crate::tally::whole;
use crate::{Ending, Past, Payslip, Place, Setup, Tally, orders};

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
    /// Highest care level somebody has finished, counted from 1.
    pub highest_level: usize,
    /// Highest level of a team.
    pub best_team_level: u32,
    /// In seconds.
    pub longest_run: u32,
    pub most_kills: u32,
    pub longest_streak: u32,
    pub most_bottles: u32,
    pub runs: u32,
    pub finished: u32,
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
    TeamLevel(u32),
    /// In seconds.
    LongestRun(u32),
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
    District,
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
    /// ID of a weapon, a gadget, an upgrade, a character, or a district that is new.
    pub unlock: Option<String>,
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
    pub pay: Payslip,
    pub experience: u32,
    pub advances: Vec<Advance>,
    pub awards: Vec<Award>,
    pub records: Vec<Record>,
    /// The highest open care level, counted from 1, if it is a new one.
    pub opened_level: Option<usize>,
    /// The care level that the character has finished for the first time, counted from 1.
    pub stamp: Option<usize>,
}

impl Earnings {
    /// All deposit bottles together.
    pub fn all_bottles(&self) -> u32 {
        let awards = self.awards.iter().map(|award| award.bottles);
        awards.fold(self.pay.total(), u32::saturating_add)
    }
}

/// The player at one computer. All fields are plain, so that they are easy to save, and every method
/// copes with values that no longer fit the data.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Profile {
    /// The care level from last time, counted from 0. `None` before the first run.
    pub level: Option<usize>,
    /// ID of the district from last time. Empty for the first one.
    pub district: String,
    /// ID of the condition from last time. Empty without one.
    pub condition: String,
    pub bottles: u32,
    /// IDs of bought weapons, gadgets, upgrades, characters, and districts.
    pub bought: BTreeSet<String>,
    /// Levels of the bought perks.
    pub perks: BTreeMap<String, u8>,
    /// The highest care level every character has finished, counted from 1.
    pub stamps: BTreeMap<String, usize>,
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
    let districts = balance.town.districts.iter();
    let districts = districts.map(|item| (&item.id, item.price));
    let all = weapons.chain(gadgets).chain(upgrades);
    let mut all = all.chain(characters).chain(districts);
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

    /// IDs of the texts the player may put on the grave.
    pub fn epitaphs<'a>(&self, balance: &'a Balance) -> Vec<&'a str> {
        let ranks = self.ranks(balance);
        ranks.filter_map(|rank| rank.epitaph.as_deref()).collect()
    }

    /// IDs of everything that was bought or earned, without perks.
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

    /// Every town, and whether the player may go there.
    pub fn districts<'a>(&self, balance: &'a Balance) -> Vec<(&'a District, bool)> {
        let own = self.unlocked(balance);
        let districts = balance.town.districts.iter();
        districts
            .map(|item| (item, item.is_free() || own.contains(&item.id)))
            .collect()
    }

    /// Care levels the player may pick from.
    pub fn levels(&self, balance: &Balance) -> usize {
        let plan = &balance.run;
        self.open_levels
            .clamp(plan.open_levels, plan.care_levels.len())
    }

    /// Where the next run goes: the same place as last time, as far as it is possible.
    pub fn place(&self, balance: &Balance) -> Place {
        let districts = self.districts(balance);
        let mut districts = districts.iter();
        let district = districts.position(|(item, open)| *open && item.id == self.district);
        let mut conditions = balance.run.conditions.iter();
        let highest = self.levels(balance) - 1;
        let usual = balance.run.usual_level.saturating_sub(1);
        Place {
            district: district.unwrap_or(0),
            condition: conditions.position(|item| item.id == self.condition),
            level: self.level.unwrap_or(usual).min(highest),
        }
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
        let districts = balance.town.districts.iter();
        let districts = districts.map(|item| (Ware::District, &item.id, item.price));
        let things = weapons.chain(gadgets).chain(upgrades);
        let things = things.chain(characters).chain(districts);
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
                price: perk.price_after(level)?,
                level: usize::from(level) + 1,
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

    /// Buys something, or the next level of a perk.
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
            *self.perks.entry(article.id).or_default() += 1;
        } else {
            self.bought.insert(article.id);
        }
        Ok(())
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
        let perks = balance.perks.list.iter().flat_map(|perk| {
            let level = self.perks.get(&perk.id).copied().unwrap_or(0);
            (0..level.min(perk.levels)).map(|_| perk.id.clone())
        });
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
            perks: perks.collect(),
        }
    }

    /// Whether the player already has what it takes.
    fn is_possible(&self, balance: &Balance, assignment: &Assignment) -> bool {
        let characters = self.characters(balance);
        let mut own = characters.iter().filter(|(_, has)| *has);
        let district = assignment.run.district.as_ref();
        let evolved = assignment.run.evolved.as_ref();
        let districts = self.districts(balance);
        let character = assignment.run.character.as_ref();
        let weapon = assignment.weapon.as_ref();
        let gadget = assignment.gadget.as_ref();
        assignment.run.from_level <= self.levels(balance)
            && district.is_none_or(|id| {
                let mut open = districts.iter().filter(|(_, open)| *open);
                open.any(|(district, _)| district.id == *id)
            })
            && evolved.is_none_or(|id| self.has_weapon(balance, id))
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

    /// Everything a finished run brings to one of its players. Call it once per run.
    pub fn finish_run(&mut self, balance: &Balance, past: &Past, player: usize) -> Earnings {
        // Whoever turns around at the front door has not worked.
        if whole(past.seconds) < balance.career.pay.least_seconds {
            return Earnings::default();
        }
        let mut earnings = Earnings {
            pay: Payslip::new(balance, past, player),
            experience: experience(balance, past, player),
            ..Earnings::default()
        };
        if past.ending == Ending::Finished {
            self.win(balance, past, player, &mut earnings);
        }
        // Whatever the player owned before is worth its price when they earn it.
        let owned = self.unlocked(balance);
        let refund = |id: Option<&String>| {
            let known = id.filter(|id| owned.contains(id));
            known.and_then(|id| price(balance, id)).unwrap_or(0)
        };
        let fresh = |id: &Option<String>| id.clone().filter(|id| !owned.contains(id));
        for (assignment, before) in self.orders(balance) {
            let after = advance(assignment, before, orders::count(assignment, past, player));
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
            epitaph: rank.epitaph.clone(),
        }));
        earnings.records = self.records.add(past, player);
        self.records.bottles = self.records.bottles.saturating_add(earnings.all_bottles());
        self.bottles = self.bottles.saturating_add(earnings.all_bottles());
        self.swapped = false;
        self.refresh(balance);
        earnings
    }

    /// The boss is dead: that opens the next care level and brings a stamp.
    fn win(&mut self, balance: &Balance, past: &Past, player: usize, earnings: &mut Earnings) {
        let open = self.levels(balance);
        if past.level + 1 == open {
            self.open_levels = (open + 1).min(balance.run.care_levels.len());
            earnings.opened_level = (self.open_levels > open).then_some(self.open_levels);
        }
        if let Some(deeds) = past.deeds.get(player) {
            let stamp = self.stamps.entry(deeds.character.clone()).or_default();
            if past.level + 1 > *stamp {
                *stamp = past.level + 1;
                earnings.stamp = Some(*stamp);
            }
        }
    }
}

/// Where an assignment stands after this much more.
fn advance(assignment: &Assignment, before: Standing, amount: u32) -> Standing {
    let count = if orders::adds_up(assignment) {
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

fn experience(balance: &Balance, past: &Past, player: usize) -> u32 {
    let worth = &balance.career.experience;
    let count = |amount: usize| u32::try_from(amount).unwrap_or(u32::MAX);
    let mut work = whole(past.seconds) * worth.minute / 60; // not-balance: seconds per minute
    work += count(past.jobs.len()) * worth.job;
    if past.ending == Ending::Finished {
        work += worth.win;
    }
    work += work * worth.level_percent * count(past.level) / 100; // not-balance: percent
    let tally = past.deeds.get(player).map(|own| &own.tally);
    let kills = tally.map_or(0, Tally::all_kills) / worth.kills_per_point;
    let deaths = tally.map_or(0, |tally| tally.deaths) * worth.death;
    worth.run + work + kills + deaths
}

impl Records {
    /// Adds a run and returns the records it broke. The first run breaks none.
    fn add(&mut self, past: &Past, player: usize) -> Vec<Record> {
        let old = self.clone();
        let nothing = Tally::default();
        let tally = past.deeds.get(player).map_or(&nothing, |own| &own.tally);
        let seconds = whole(past.seconds);
        let kills = tally.all_kills();
        let sum = |all: &mut u32, more: u32| *all = all.saturating_add(more);
        let won = past.ending == Ending::Finished;
        sum(&mut self.runs, 1);
        let ended = if won {
            &mut self.finished
        } else {
            &mut self.lost
        };
        sum(ended, 1);
        sum(&mut self.jobs, u32::try_from(past.jobs.len()).unwrap_or(0));
        sum(&mut self.kills, kills);
        sum(&mut self.deaths, tally.deaths);
        sum(&mut self.meters, whole(tally.meters));
        sum(&mut self.seconds, seconds);
        self.pension_saved = self.pension_saved.saturating_add(past.score.pension_saved);
        let highest = if won { past.level + 1 } else { 0 };
        self.highest_level = self.highest_level.max(highest);
        self.best_team_level = self.best_team_level.max(past.team_level);
        self.longest_run = self.longest_run.max(seconds);
        self.most_kills = self.most_kills.max(kills);
        self.longest_streak = self.longest_streak.max(tally.best_streak);
        self.most_bottles = self.most_bottles.max(past.score.bottles);
        let broken = [
            (self.highest_level > old.highest_level)
                .then_some(Record::HighestLevel(self.highest_level)),
            (self.best_team_level > old.best_team_level)
                .then_some(Record::TeamLevel(self.best_team_level)),
            (self.longest_run > old.longest_run).then_some(Record::LongestRun(self.longest_run)),
            (self.most_kills > old.most_kills).then_some(Record::MostKills(self.most_kills)),
            (self.longest_streak > old.longest_streak)
                .then_some(Record::LongestStreak(self.longest_streak)),
            (self.most_bottles > old.most_bottles)
                .then_some(Record::MostBottles(self.most_bottles)),
        ];
        let broken = broken.into_iter().flatten();
        broken.filter(|_| old.runs > 0).collect()
    }
}

#[cfg(test)]
mod tests;
