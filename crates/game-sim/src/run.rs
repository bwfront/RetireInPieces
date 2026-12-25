//! A run: several trips in a row. Between them, the team chooses where to go next or goes home.

use game_data::Balance;

use crate::math::Rng;
use crate::tally::whole;
use crate::world::{StartError, Team, Trip, World};
use crate::{Input, Item, Outcome, Past, Setup, Tally, loot, twist};

/// A trip the team can choose. Everything is an index into the balance data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Destination {
    pub district: usize,
    pub objective: usize,
    pub condition: Option<usize>,
    pub reward: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vote {
    /// Indexes of the destination and of the care level.
    Go {
        place: usize,
        level: usize,
    },
    GoHome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// Every trip is done.
    Finished,
    /// The team stopped early and keeps everything.
    WentHome,
    /// Nobody is left.
    Lost,
    /// The team gave up in the middle of a trip, without waiting for the bus.
    Deserted,
}

/// The trip the team is on.
#[derive(Debug, Clone)]
struct Underway {
    destination: Destination,
    level: usize,
    world: World,
}

#[derive(Debug, Clone)]
pub struct Run {
    /// Without what changes from trip to trip.
    balance: Balance,
    /// How many care levels the team may pick from.
    open_levels: usize,
    rng: Rng,
    trips: u8,
    pub(crate) team: Team,
    destinations: Vec<Destination>,
    votes: Vec<Option<Vote>>,
    trip: Option<Underway>,
    /// Choices of upgrades and weapons from the last trip.
    earned: (u32, u32),
    pub(crate) log: Vec<Past>,
    pub(crate) ending: Option<Ending>,
}

/// Takes a random number out of the list.
fn draw(rng: &mut Rng, left: &mut Vec<usize>) -> Option<usize> {
    let number = rng.pick(left)?;
    left.retain(|other| *other != number);
    Some(number)
}

/// `amount` and this many percent more.
const fn plus_percent(amount: u32, percent: u32) -> u32 {
    amount + amount * percent / 100 // not-balance: percent
}

impl Run {
    /// Starts a run. `unlocked` holds the IDs of weapons, gadgets, and upgrades someone in the team has paid
    /// for (nobody has to pay for what they start with), and `open_levels` how many care levels someone
    /// in the team has opened.
    ///
    /// # Errors
    /// When the balance data is invalid or the number of players is not supported.
    pub fn new(
        mut balance: Balance,
        seed: u64,
        setups: &[Setup],
        open_levels: usize,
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
        let plan = &balance.run;
        let open_levels = open_levels.clamp(plan.open_levels, plan.care_levels.len());
        let mut run = Self {
            team: Team::new(&balance, setups)?,
            open_levels,
            rng: Rng::new(seed),
            trips: 0,
            destinations: Vec::new(),
            votes: vec![None; setups.len()],
            trip: None,
            earned: (0, 0),
            log: Vec::new(),
            ending: None,
            balance,
        };
        run.pack();
        run.look_around(None);
        Ok(run)
    }

    /// Hands out what the care plan promises for the start.
    fn pack(&mut self) {
        for member in &mut self.team.members {
            let habit = member.habit(&self.balance);
            let count = usize::from(habit.start_upgrades);
            if count > 0 {
                let items = loot::pick_upgrades(&self.balance, &mut self.rng, count);
                member.upgrades = items
                    .into_iter()
                    .filter_map(|item| match item {
                        Item::Upgrade(upgrade) => Some(upgrade),
                        _ => None,
                    })
                    .collect();
            }
            self.earned.1 = self.earned.1.max(habit.start_weapon_offers.into());
        }
    }

    /// Finds new destinations. The same job does not come twice in a row.
    fn look_around(&mut self, last: Option<Destination>) {
        let plan = &self.balance.run;
        let mut objectives: Vec<usize> = (0..self.balance.objectives.len())
            .filter(|objective| last.is_none_or(|last| last.objective != *objective))
            .collect();
        let mut districts: Vec<usize> = (0..self.balance.town.districts.len()).collect();
        let mut rewards: Vec<usize> = (0..plan.rewards.len()).collect();
        let mut conditions: Vec<usize> = (0..plan.conditions.len()).collect();
        self.destinations.clear();
        for _ in 0..plan.options {
            let Some(objective) = draw(&mut self.rng, &mut objectives) else {
                break;
            };
            let Some(district) = draw(&mut self.rng, &mut districts) else {
                break;
            };
            let Some(reward) = draw(&mut self.rng, &mut rewards) else {
                break;
            };
            let special = self.rng.percent(plan.condition_percent);
            self.destinations.push(Destination {
                district,
                objective,
                reward,
                condition: draw(&mut self.rng, &mut conditions).filter(|_| special),
            });
        }
        self.votes.fill(None);
    }

    /// Remembers what a player wants. When everyone has voted, the team leaves.
    ///
    /// # Errors
    /// When the next trip cannot start because the balance data does not fit together.
    pub fn vote(&mut self, player: usize, vote: Vote) -> Result<(), StartError> {
        let is_possible = match vote {
            Vote::Go { place, level } => {
                place < self.destinations.len() && level < self.open_levels
            }
            Vote::GoHome => self.trips > 0,
        };
        if self.trip.is_some() || self.ending.is_some() || !is_possible {
            return Ok(());
        }
        if let Some(own) = self.votes.get_mut(player) {
            *own = Some(vote);
        }
        let Some(votes) = self.votes.iter().copied().collect::<Option<Vec<Vote>>>() else {
            return Ok(());
        };
        let count = |vote: Vote| votes.iter().filter(|other| **other == vote).count();
        // Of equally popular votes, the first one wins.
        let winner = votes.iter().rev().max_by_key(|vote| count(**vote)).copied();
        match winner {
            Some(Vote::Go { place, level }) => self.depart(place, level),
            Some(Vote::GoHome) => {
                self.ending = Some(Ending::WentHome);
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn depart(&mut self, place: usize, level: usize) -> Result<(), StartError> {
        let Some(destination) = self.destinations.get(place).copied() else {
            return Ok(());
        };
        let plan = &self.balance.run;
        let mut balance = self.balance.clone();
        let care = plan.care_levels.get(level).ok_or(StartError::Unknown)?;
        twist::apply(&mut balance, care);
        let earlier = plan.head_start_per_trip * f32::from(self.trips);
        twist::hurry(&mut balance, earlier);
        let condition = destination.condition;
        let condition = condition.and_then(|index| plan.conditions.get(index));
        if let Some(condition) = condition {
            twist::apply(&mut balance, condition);
        }
        if let Some(objective) = balance.objectives.get_mut(destination.objective) {
            objective.bottles = self.bottles(destination, level);
        }
        let (offers, weapon_offers) = self.earned;
        let trip = Trip {
            district: destination.district,
            objective: destination.objective,
            offers,
            weapon_offers,
        };
        let world = World::enter(balance, self.rng.next(), &self.team, trip)?;
        self.earned = (0, 0);
        self.trip = Some(Underway {
            destination,
            level,
            world,
        });
        Ok(())
    }

    /// Deposit bottles for the job at a destination on a care level.
    pub fn bottles(&self, destination: Destination, level: usize) -> u32 {
        let plan = &self.balance.run;
        let condition = destination.condition;
        let condition = condition.and_then(|index| plan.conditions.get(index));
        let bonus = [condition, plan.care_levels.get(level)]
            .into_iter()
            .flatten()
            .map(|twist| twist.bottles_percent)
            .chain(
                plan.rewards
                    .get(destination.reward)
                    .map(|reward| reward.bottles_percent),
            )
            .sum();
        let objective = self.balance.objectives.get(destination.objective);
        objective.map_or(0, |objective| plus_percent(objective.bottles, bonus))
    }

    pub fn step(&mut self, inputs: &[Input]) {
        if let Some(trip) = &mut self.trip {
            trip.world.step(inputs);
        }
    }

    /// Ends a trip that is over: on to the next choice, or to the end of the run.
    pub fn leave(&mut self) {
        let done = |trip: &mut Underway| trip.world.mission().outcome.is_some();
        let Some(Underway {
            destination,
            level,
            world,
        }) = self.trip.take_if(done)
        else {
            return;
        };
        let before = self.team.score.bottles;
        self.team = world.team();
        self.log.extend(world.mission().outcome.map(|outcome| {
            Past {
                destination,
                level,
                outcome,
                seconds: world.elapsed(),
                bottles: self.team.score.bottles.saturating_sub(before),
                tallies: world
                    .players()
                    .iter()
                    .map(|player| player.tally.clone())
                    .collect(),
            }
        }));
        let plan = &self.balance.run;
        if world.mission().outcome == Some(Outcome::Lost) {
            self.lose(Ending::Lost);
            return;
        }
        self.trips += 1;
        let extra = u32::try_from(self.team.members.len().saturating_sub(1)).unwrap_or_default();
        self.team.reserves += plan.fresh_reserves + plan.fresh_reserves_per_extra_player * extra;
        let task_done = world.mission().is_done();
        if task_done {
            let reward = plan.rewards.get(destination.reward);
            self.team.reserves += reward.map_or(0, |reward| reward.reserves);
            let care = plan.care_levels.get(level);
            self.earned = (
                reward.map_or(0, |reward| reward.offers) + care.map_or(0, |care| care.offers),
                reward.map_or(0, |reward| reward.weapon_offers),
            );
            if level + 1 == self.open_levels {
                self.open_levels = (self.open_levels + 1).min(plan.care_levels.len());
            }
        }
        if u32::from(self.trips) >= plan.missions {
            self.ending = Some(if task_done {
                Ending::Finished
            } else {
                Ending::WentHome
            });
            return;
        }
        self.look_around(Some(destination));
    }

    /// Gives up. In the middle of a trip, that costs as many bottles as dying out: whoever wants to
    /// keep all of them has to take the bus. Between trips, the team simply goes home.
    pub fn abandon(&mut self) {
        // What is decided already stays decided.
        self.leave();
        if let Some(trip) = self.trip.take() {
            self.team = trip.world.team();
            self.lose(Ending::Deserted);
        } else if self.ending.is_none() {
            self.ending = Some(Ending::WentHome);
        }
    }

    /// Ends the run and takes away a part of the bottles.
    const fn lose(&mut self, ending: Ending) {
        let score = &mut self.team.score;
        score.bottles -= score.bottles * self.balance.run.lost_percent / 100; // not-balance: percent
        self.ending = Some(ending);
    }

    /// How the run would look if it ended right now, with everything that has happened on the
    /// current trip.
    pub(crate) fn interrupted(&self) -> Self {
        let mut run = self.clone();
        if let Some(trip) = &self.trip
            && trip.world.mission().outcome.is_none()
        {
            let world = &trip.world;
            let bottles = world.score().bottles;
            run.log.push(Past {
                destination: trip.destination,
                level: trip.level,
                outcome: Outcome::Lost,
                seconds: world.elapsed(),
                bottles: bottles.saturating_sub(self.team.score.bottles),
                tallies: world
                    .players()
                    .iter()
                    .map(|player| player.tally.clone())
                    .collect(),
            });
        }
        run.abandon();
        run
    }

    /// The trip the team is on.
    pub fn world(&self) -> Option<&World> {
        self.trip.as_ref().map(|trip| &trip.world)
    }

    /// Where the team is.
    pub fn destination(&self) -> Option<Destination> {
        self.trip.as_ref().map(|trip| trip.destination)
    }

    /// The care level of the trip the team is on.
    pub fn level(&self) -> Option<usize> {
        self.trip.as_ref().map(|trip| trip.level)
    }

    /// Where the team can go next.
    pub fn destinations(&self) -> &[Destination] {
        &self.destinations
    }

    pub fn votes(&self) -> &[Option<Vote>] {
        &self.votes
    }

    /// The balance of the run, without what is special about a trip.
    pub const fn balance(&self) -> &Balance {
        &self.balance
    }

    /// The team as it was before the current trip.
    pub const fn team(&self) -> &Team {
        &self.team
    }

    /// What happened on every trip so far, also on the last one of a lost run.
    pub fn log(&self) -> &[Past] {
        &self.log
    }

    /// How long all trips have taken together, in whole seconds.
    pub fn duration(&self) -> u32 {
        whole(self.log.iter().map(|trip| trip.seconds).sum())
    }

    /// Everything a player did on the trips so far.
    pub fn tally(&self, player: usize) -> Tally {
        let mut all = Tally::default();
        for tally in self.log.iter().filter_map(|trip| trip.tallies.get(player)) {
            all.add(tally);
        }
        all
    }

    /// Trips the team has behind it.
    pub const fn trips(&self) -> u8 {
        self.trips
    }

    /// How many care levels the team may pick from.
    pub const fn open_levels(&self) -> usize {
        self.open_levels
    }

    pub const fn ending(&self) -> Option<Ending> {
        self.ending
    }
}

#[cfg(test)]
mod tests;
