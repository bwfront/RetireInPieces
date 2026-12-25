//! A run: one town, from the taxi to the end of the shift, and what is left of it.

use game_data::Balance;

use crate::math::Rng;
use crate::tally::whole;
use crate::world::{StartError, Team, Trip, World};
use crate::{Carried, Deeds, Input, Item, Kills, Outcome, Past, Player, Setup, loot, twist};

/// Where the team goes. Everything is an index into the balance data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Place {
    pub district: usize,
    pub condition: Option<usize>,
    /// The care level.
    pub level: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ending {
    /// The boss is dead.
    Finished,
    /// Nobody is left.
    #[default]
    Lost,
    /// The team gave up.
    Deserted,
}

#[derive(Debug, Clone)]
pub struct Run {
    /// Without what the place changes.
    balance: Balance,
    place: Place,
    world: World,
    ending: Option<Ending>,
}

/// How many percent more deposit bottles a place pays.
pub(crate) fn bonus(balance: &Balance, condition: Option<&str>, level: usize) -> u32 {
    let plan = &balance.run;
    let mut conditions = plan.conditions.iter();
    let condition = conditions.find(|item| Some(item.id.as_str()) == condition);
    let level = plan.care_levels.get(level);
    let both = condition.into_iter().chain(level);
    both.map(|twist| twist.bottles_percent).sum()
}

impl Run {
    /// Starts a run. `unlocked` holds the IDs of weapons, gadgets, and upgrades someone in the team
    /// has paid for. Nobody has to pay for what they start with, and what nobody has unlocked never
    /// turns up.
    ///
    /// # Errors
    /// When the balance data is invalid, the number of players is not supported, or the place does
    /// not exist.
    pub fn new(
        mut balance: Balance,
        seed: u64,
        setups: &[Setup],
        place: Place,
        unlocked: &[String],
    ) -> Result<Self, StartError> {
        balance.validate()?;
        let is_open = |price: u32, id: &String| price == 0 || unlocked.contains(id);
        let starts = setups.iter().map(|setup| setup.start_weapon(&balance));
        let starts: Vec<String> = starts.map(str::to_owned).collect();
        balance
            .weapons
            .retain(|weapon| starts.contains(&weapon.id) || is_open(weapon.price, &weapon.id));
        balance
            .upgrades
            .list
            .retain(|upgrade| is_open(upgrade.price, &upgrade.id));
        let pockets = setups.iter().map(|setup| setup.start_gadget(&balance));
        let pockets: Vec<String> = pockets.map(str::to_owned).collect();
        balance
            .gadgets
            .retain(|gadget| pockets.contains(&gadget.id) || is_open(gadget.price, &gadget.id));
        let mut rng = Rng::new(seed);
        let mut team = Team::new(&balance, setups)?;
        let weapon_offers = pack(&balance, &mut team, &mut rng);
        let objectives: Vec<usize> = (0..balance.objectives.len()).collect();
        let trip = Trip {
            district: place.district,
            objective: rng.pick(&objectives).ok_or(StartError::Unknown)?,
            offers: 0,
            weapon_offers,
        };
        let mut twisted = balance.clone();
        let plan = &balance.run;
        let care = plan.care_levels.get(place.level);
        twist::apply(&mut twisted, care.ok_or(StartError::Unknown)?);
        if let Some(condition) = place.condition {
            let condition = plan.conditions.get(condition);
            twist::apply(&mut twisted, condition.ok_or(StartError::Unknown)?);
        }
        let world = World::enter(twisted, rng.next(), &team, trip)?;
        Ok(Self {
            balance,
            place,
            world,
            ending: None,
        })
    }

    pub fn step(&mut self, inputs: &[Input]) {
        if self.ending.is_none() {
            self.world.step(inputs);
        }
    }

    /// Ends the run when the world has decided how.
    pub const fn leave(&mut self) {
        if self.ending.is_none()
            && let Some(outcome) = self.world.mission.outcome
        {
            self.ending = Some(match outcome {
                Outcome::Escaped { task_done: true } => Ending::Finished,
                Outcome::Escaped { task_done: false } | Outcome::Lost => Ending::Lost,
            });
        }
    }

    /// Gives up. What is decided already stays decided.
    pub const fn abandon(&mut self) {
        self.leave();
        if self.ending.is_none() {
            self.ending = Some(Ending::Deserted);
        }
    }

    pub const fn world(&self) -> &World {
        &self.world
    }

    pub const fn place(&self) -> Place {
        self.place
    }

    /// The balance of the run, without what is special about the place.
    pub const fn balance(&self) -> &Balance {
        &self.balance
    }

    pub const fn ending(&self) -> Option<Ending> {
        self.ending
    }

    /// In whole seconds.
    pub fn duration(&self) -> u32 {
        whole(self.world.elapsed)
    }

    /// Everything that happened, for assignments and records. A run that still goes on counts as if
    /// the team gave up now.
    pub fn past(&self) -> Past {
        let balance = &self.balance;
        let level = self.place.level;
        let condition = self.place.condition;
        let condition = condition.and_then(|index| balance.run.conditions.get(index));
        let district = balance.town.districts.get(self.place.district);
        let mission = &self.world.mission;
        Past {
            ending: self.ending.unwrap_or(Ending::Deserted),
            district: district.map_or_else(String::new, |district| district.id.clone()),
            condition: condition.map(|condition| condition.id.clone()),
            level,
            seconds: self.world.elapsed,
            team_level: self.world.level.number,
            jobs: mission
                .is_done()
                .then(|| mission.objective.id.clone())
                .into_iter()
                .collect(),
            score: self.world.score,
            deeds: (self.world.players.iter())
                .map(|player| deeds(balance, player))
                .collect(),
        }
    }
}

/// Hands out what the care plan promises for the start, and returns the choices of weapons.
fn pack(balance: &Balance, team: &mut Team, rng: &mut Rng) -> u32 {
    let mut weapon_offers = 0;
    for member in &mut team.members {
        let habit = member.habit(balance);
        let count = usize::from(habit.start_upgrades);
        if count > 0 {
            let items = loot::pick_upgrades(balance, rng, count).into_iter();
            let items = items.filter_map(|item| match item {
                Item::Upgrade(upgrade) => Some(upgrade),
                _ => None,
            });
            member.upgrades = items.collect();
        }
        weapon_offers = weapon_offers.max(habit.start_weapon_offers.into());
    }
    weapon_offers
}

fn deeds(balance: &Balance, player: &Player) -> Deeds {
    let weapon = |index: usize| {
        let weapon = balance.weapons.get(index);
        weapon.map_or_else(String::new, |weapon| weapon.id.clone())
    };
    let gadget = |index: usize| {
        let gadget = balance.gadgets.get(index);
        gadget.map_or_else(String::new, |gadget| gadget.id.clone())
    };
    let enemy = |index: usize| {
        let enemy = balance.enemies.get(index);
        enemy.map_or_else(String::new, |enemy| enemy.id.clone())
    };
    let tally = &player.tally;
    let by_weapon = tally.kills.iter().map(|((victim, own), count)| Kills {
        enemy: enemy(*victim),
        weapon: weapon(*own),
        gadget: String::new(),
        count: *count,
    });
    let by_gadget = tally.gadget_kills.iter();
    let by_gadget = by_gadget.map(|((victim, own), count)| Kills {
        enemy: enemy(*victim),
        weapon: String::new(),
        gadget: gadget(*own),
        count: *count,
    });
    let character = balance.characters.get(player.character);
    Deeds {
        character: character.map_or_else(String::new, |character| character.id.clone()),
        weapons: (player.armed.iter())
            .map(|armed| Carried {
                weapon: weapon(armed.weapon),
                level: armed.level,
                evolved: armed.evolved,
            })
            .collect(),
        kills: by_weapon.chain(by_gadget).collect(),
        bottles_percent: player.loadout.habit.bottles_percent,
        tally: tally.clone(),
    }
}

#[cfg(test)]
mod tests;
