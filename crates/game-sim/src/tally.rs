//! What every player did, for assignments and records. Nothing in the simulation depends on it.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::world::{Event, World};
use crate::{Ending, Enemy, Player, Score};

/// The deeds of one player.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tally {
    /// Kills by enemy and by the weapon in hand, as indexes into the balance data of the run.
    pub kills: BTreeMap<(usize, usize), u32>,
    /// Kills by enemy and by gadget.
    pub gadget_kills: BTreeMap<(usize, usize), u32>,
    pub damage: f32,
    pub damage_taken: f32,
    pub deaths: u32,
    /// Most kills without dying in between.
    pub best_streak: u32,
    pub(crate) streak: u32,
    /// Upgrades taken out of crates.
    pub upgrades: u32,
    pub pills: u32,
    /// Kills of enemies that were something special.
    pub elites: u32,
    pub urns: u32,
    pub dashes: u32,
    pub meters: f32,
}

impl Tally {
    pub fn all_kills(&self) -> u32 {
        self.kills.values().chain(self.gadget_kills.values()).sum()
    }

    /// Without a gadget, it was the weapon.
    pub(crate) fn kill(&mut self, enemy: usize, weapon: usize, gadget: Option<usize>) {
        let kills = match gadget {
            Some(gadget) => self.gadget_kills.entry((enemy, gadget)),
            None => self.kills.entry((enemy, weapon)),
        };
        *kills.or_default() += 1;
        self.streak += 1;
        self.best_streak = self.best_streak.max(self.streak);
    }

    pub(crate) const fn die(&mut self) {
        self.deaths += 1;
        self.streak = 0;
    }

    /// Adds what happened in another town. Streaks do not go on.
    pub fn add(&mut self, later: &Self) {
        for (key, count) in &later.kills {
            *self.kills.entry(*key).or_default() += count;
        }
        for (key, count) in &later.gadget_kills {
            *self.gadget_kills.entry(*key).or_default() += count;
        }
        self.damage += later.damage;
        self.damage_taken += later.damage_taken;
        self.deaths += later.deaths;
        self.best_streak = self.best_streak.max(later.best_streak);
        self.upgrades += later.upgrades;
        self.pills += later.pills;
        self.elites += later.elites;
        self.urns += later.urns;
        self.dashes += later.dashes;
        self.meters += later.meters;
    }
}

/// Kills of one enemy with one weapon or gadget.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Kills {
    pub enemy: String,
    /// Empty when it was a gadget.
    pub weapon: String,
    /// Empty when it was a weapon.
    pub gadget: String,
    pub count: u32,
}

/// A weapon somebody had in the end.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carried {
    pub weapon: String,
    pub level: u8,
    pub evolved: bool,
}

/// What a player did in a run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Deeds {
    pub character: String,
    pub weapons: Vec<Carried>,
    pub kills: Vec<Kills>,
    /// More deposit bottles, from the care plan.
    pub bottles_percent: f32,
    pub tally: Tally,
}

/// A run that is over. It holds IDs instead of indexes, because a run does not know about things that
/// nobody in the team has unlocked.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Past {
    pub ending: Ending,
    pub district: String,
    pub condition: Option<String>,
    /// Index of the care level.
    pub level: usize,
    pub seconds: f32,
    pub team_level: u32,
    /// IDs of the finished jobs.
    pub jobs: Vec<String>,
    pub score: Score,
    /// One per player.
    pub deeds: Vec<Deeds>,
}

/// The whole part of an amount.
pub(crate) fn whole(amount: f32) -> u32 {
    // Rust has no conversion that reports what does not fit, except for times.
    let most = 4.0e9; // not-balance: about as much as fits
    let time = Duration::try_from_secs_f32(amount.min(most)).unwrap_or_default();
    u32::try_from(time.as_secs()).unwrap_or(u32::MAX)
}

/// Gives everyone the credit for the damage they did to this enemy.
pub(crate) fn credit(players: &mut [Player], enemy: &mut Enemy, events: &mut Vec<Event>) {
    let amount: f32 = enemy.wounds.iter().sum();
    if amount <= 0.0 {
        return;
    }
    events.push(Event::Wounded {
        position: enemy.position,
        amount,
        critical: std::mem::take(&mut enemy.critical),
    });
    for (player, damage) in players.iter_mut().zip(&mut enemy.wounds) {
        player.tally.damage += std::mem::take(damage);
    }
}

pub(crate) fn step(world: &mut World) {
    for enemy in &mut world.enemies {
        credit(&mut world.players, enemy, &mut world.events);
    }
}
