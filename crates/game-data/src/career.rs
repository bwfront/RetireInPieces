//! What stays after a run: assignments of the ministry, experience, and ranks.

use serde::Deserialize;

use crate::model::{Balance, DataError, invalid, unique};

/// Orders of the ministry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignments {
    /// How many are open at the same time, not counting the long-term ones.
    pub active: usize,
    #[serde(rename = "assignment")]
    pub list: Vec<Assignment>,
}

/// Something to achieve, as a number that has to reach a goal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub id: String,
    /// Lower tiers come first.
    #[serde(default)]
    pub tier: u32,
    /// Always open, next to the others.
    #[serde(default)]
    pub long_term: bool,
    pub measure: Measure,
    /// In how much time the goal must be reached.
    #[serde(default)]
    pub within: Scope,
    /// Only these enemies count, for `kills`.
    pub enemy: Option<String>,
    /// Only kills with this weapon in hand count, for `kills`.
    pub weapon: Option<String>,
    /// Only kills by this gadget count, for `kills`.
    pub gadget: Option<String>,
    /// Only this job counts, for `jobs`.
    pub objective: Option<String>,
    /// Only runs like this count.
    #[serde(default)]
    pub run: RunFilter,
    /// One after the other.
    #[serde(rename = "step")]
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Everything adds up, over any number of runs.
    #[default]
    Career,
    Run,
}

/// What is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Runs,
    /// Finished jobs in the towns.
    Jobs,
    Kills,
    /// Kills without dying in between.
    Streak,
    Deaths,
    Damage,
    DamageTaken,
    /// Upgrades of all kinds.
    Upgrades,
    Pills,
    Dashes,
    Meters,
    Minutes,
    /// Deposit bottles found in a town.
    Bottles,
    /// Kills of enemies that are something special.
    Elites,
    /// The team level.
    Level,
    /// Weapons that became their super version.
    Evolutions,
}

/// How a run can end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    /// The boss is dead.
    Finished,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RunFilter {
    pub ending: Option<Finish>,
    /// The number of a care level, counted from 1. Harder ones count too.
    pub from_level: usize,
    pub district: Option<String>,
    pub condition: Option<String>,
    pub character: Option<String>,
    /// A weapon that the player had to turn into its super version.
    pub evolved: Option<String>,
    pub fewest_players: usize,
    pub most_deaths: Option<u32>,
    pub most_damage_taken: Option<u32>,
    pub most_minutes: Option<u32>,
    pub most_weapons: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub goal: u32,
    /// Deposit bottles for reaching it.
    #[serde(default)]
    pub bottles: u32,
    /// ID of a weapon, a gadget, an upgrade, a character, or a district.
    pub unlock: Option<String>,
}

/// How pensioners rise, even when they lose.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Career {
    pub pay: Pay,
    pub experience: Experience,
    #[serde(rename = "rank")]
    pub ranks: Vec<Rank>,
}

/// Deposit bottles for a run. Care levels and conditions add their percentage to everything.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pay {
    /// What a run pays at least.
    pub least: u32,
    /// Whoever turns around before has not worked, and gets nothing.
    pub least_seconds: u32,
    pub minute: u32,
    /// For every team level.
    pub level: u32,
    /// For every finished job.
    pub job: u32,
    /// For the boss.
    pub win: u32,
}

/// Experience for what happened in a run.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    /// For showing up.
    pub run: u32,
    pub minute: u32,
    pub job: u32,
    pub win: u32,
    /// How much more minutes, jobs, and wins are worth with every care level.
    pub level_percent: u32,
    pub kills_per_point: u32,
    /// The ministry appreciates it.
    pub death: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rank {
    pub id: String,
    /// Experience of a whole life.
    pub experience: u32,
    #[serde(default)]
    pub bottles: u32,
    /// ID of a weapon, a gadget, an upgrade, a character, or a district.
    pub unlock: Option<String>,
    /// ID of a text to choose for the own grave.
    pub epitaph: Option<String>,
}

impl Assignments {
    /// Checks everything, also that whatever it mentions exists.
    pub(crate) fn validate(&self, balance: &Balance) -> Result<(), DataError> {
        let file = "assignments.toml";
        unique(file, self.list.iter().map(|item| item.id.as_str()))?;
        if self.active == 0 {
            return Err(invalid(file, "active must not be 0"));
        }
        self.list.iter().try_for_each(|assignment| {
            assignment.problem(balance).map_or(Ok(()), |problem| {
                Err(invalid(file, format!("{}: {problem}", assignment.id)))
            })
        })
    }
}

impl Assignment {
    /// The numbers of the filters, by the name that texts use as a placeholder. The goal is `n`.
    pub fn numbers(&self) -> Vec<(&'static str, usize)> {
        let amount = |limit: u32| usize::try_from(limit).unwrap_or(usize::MAX);
        let run = &self.run;
        [
            ("level", run.from_level),
            ("deaths", run.most_deaths.map_or(0, amount)),
            ("damage", run.most_damage_taken.map_or(0, amount)),
            ("minutes", run.most_minutes.map_or(0, amount)),
            ("players", run.fewest_players),
            ("weapons", run.most_weapons.unwrap_or(0)),
        ]
        .into_iter()
        .filter(|(_, number)| *number > 0)
        .collect()
    }

    fn problem(&self, balance: &Balance) -> Option<String> {
        let kills = self.measure == Measure::Kills;
        if !kills && (self.enemy.is_some() || self.weapon.is_some() || self.gadget.is_some()) {
            return Some("only kills have an enemy, a weapon, or a gadget".into());
        }
        if self.measure != Measure::Jobs && self.objective.is_some() {
            return Some("only jobs have an objective".into());
        }
        if self.weapon.is_some() && self.gadget.is_some() {
            return Some("nobody dies of a weapon and a gadget".into());
        }
        let goals = || self.steps.iter().map(|step| step.goal);
        if self.steps.is_empty() || !goals().zip(goals().skip(1)).all(|(a, b)| a < b) {
            return Some("every step needs a higher goal than the one before".into());
        }
        if goals().any(|goal| goal == 0) {
            return Some("a goal must not be 0".into());
        }
        if self.run.from_level > balance.run.care_levels.len() {
            return Some("this care level does not exist".into());
        }
        let unlocks = self.steps.iter().filter_map(|step| step.unlock.as_ref());
        for id in unlocks {
            if !balance.can_unlock(id) {
                return Some(format!("nothing to unlock is called {id}"));
            }
        }
        let known = [
            (
                &self.enemy,
                balance.enemies.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.weapon,
                balance.weapons.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.gadget,
                balance.gadgets.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.objective,
                balance.objectives.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.run.district,
                balance.town.districts.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.run.condition,
                balance.run.conditions.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.run.evolved,
                balance.weapons.iter().map(|item| &item.id).collect(),
            ),
            (
                &self.run.character,
                balance.characters.iter().map(|item| &item.id).collect(),
            ),
        ];
        known.into_iter().find_map(|(wanted, ids): (_, Vec<_>)| {
            let id = wanted.as_ref()?;
            (!ids.contains(&id)).then(|| format!("{id} does not exist"))
        })
    }
}

impl Career {
    pub(crate) fn validate(&self, balance: &Balance) -> Result<(), DataError> {
        let file = "ranks.toml";
        unique(file, self.ranks.iter().map(|rank| rank.id.as_str()))?;
        let epitaphs = self.ranks.iter().filter_map(|rank| rank.epitaph.as_deref());
        unique(file, epitaphs)?;
        if self.ranks.first().is_none_or(|rank| rank.experience > 0) {
            return Err(invalid(file, "the first rank must need no experience"));
        }
        let rising = |pair: &[Rank]| match pair {
            [low, high] => low.experience < high.experience,
            _ => true,
        };
        if !self.ranks.windows(2).all(rising) {
            return Err(invalid(file, "every rank must need more experience"));
        }
        if self.experience.kills_per_point == 0 {
            return Err(invalid(file, "kills_per_point must not be 0"));
        }
        if self.pay.least_seconds == 0 {
            return Err(invalid(file, "least_seconds must not be 0"));
        }
        for id in self.ranks.iter().filter_map(|rank| rank.unlock.as_ref()) {
            if !balance.can_unlock(id) {
                return Err(invalid(file, format!("nothing to unlock is called {id}")));
            }
        }
        if balance
            .perks
            .list
            .iter()
            .any(|perk| perk.rank > self.ranks.len())
        {
            return Err(invalid(
                "perks.toml",
                "a perk needs a rank that does not exist",
            ));
        }
        Ok(())
    }
}

impl Balance {
    /// Whether this ID belongs to a locked weapon, gadget, upgrade, character, or district.
    fn can_unlock(&self, id: &str) -> bool {
        let mut weapons = self.weapons.iter();
        let mut gadgets = self.gadgets.iter();
        let mut upgrades = self.upgrades.list.iter();
        let mut characters = self.characters.iter();
        let mut districts = self.town.districts.iter();
        weapons.any(|weapon| weapon.id == id && weapon.price > 0)
            || gadgets.any(|gadget| gadget.id == id && gadget.price > 0)
            || upgrades.any(|upgrade| upgrade.id == id && upgrade.price > 0)
            || characters.any(|character| character.id == id && !character.is_free())
            || districts.any(|district| district.id == id && !district.is_free())
    }

    /// Checks what stays after a run. A world does not need any of it, so this happens only once,
    /// when the data is loaded.
    ///
    /// # Errors
    /// Names the file and the first problem in it.
    pub fn validate_career(&self) -> Result<(), DataError> {
        let weapons = self.weapons.iter().map(|item| item.id.as_str());
        let gadgets = self.gadgets.iter().map(|item| item.id.as_str());
        let upgrades = self.upgrades.list.iter().map(|item| item.id.as_str());
        let characters = self.characters.iter().map(|item| item.id.as_str());
        let districts = self.town.districts.iter().map(|item| item.id.as_str());
        // They share one list of what is unlocked.
        let goods = weapons.chain(gadgets).chain(upgrades);
        let goods = goods.chain(characters).chain(districts);
        unique("characters.toml", goods)?;
        self.assignments.validate(self)?;
        self.career.validate(self)?;
        let steps = self.assignments.list.iter().flat_map(|item| &item.steps);
        let ranks = self.career.ranks.iter();
        let goods: Vec<&String> = steps
            .filter_map(|step| step.unlock.as_ref())
            .chain(ranks.filter_map(|rank| rank.unlock.as_ref()))
            .collect();
        let people = self.characters.iter().filter(|item| item.earned);
        let people = people.map(|item| ("characters.toml", &item.id));
        let towns = self.town.districts.iter().filter(|item| item.earned);
        let towns = towns.map(|item| ("town.toml", &item.id));
        for (file, id) in people.chain(towns) {
            if !goods.contains(&id) {
                return Err(invalid(file, format!("nothing unlocks {id}")));
            }
        }
        Ok(())
    }
}
