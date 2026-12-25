//! Finds out how much a run did for an assignment.

use game_data::{Assignment, Finish, Measure, RunFilter, Scope, TripFilter};

use crate::tally::whole;
use crate::{Ending, Past, Run, Tally};

/// How many seconds a filter allows.
const fn seconds(minutes: u32) -> u32 {
    minutes * 60 // not-balance: seconds per minute
}

pub(crate) fn duration(run: &Run) -> u32 {
    whole(run.log().iter().map(|trip| trip.seconds).sum())
}

/// Whether there is no limit, or the amount stays below it.
fn within(amount: u32, limit: Option<u32>) -> bool {
    limit.is_none_or(|limit| amount <= limit)
}

fn is_run_right(filter: &RunFilter, run: &Run, player: usize) -> bool {
    let wanted = filter.ending.map(|ending| match ending {
        Finish::Finished => Ending::Finished,
        Finish::WentHome => Ending::WentHome,
        Finish::Lost => Ending::Lost,
    });
    let team = run.team();
    let Some(member) = team.members.get(player) else {
        return false;
    };
    let character = run.balance().characters.get(member.character);
    let mut perks = member.perks.clone();
    perks.dedup();
    wanted.is_none_or(|wanted| run.ending() == Some(wanted))
        && (filter.character.as_ref())
            .is_none_or(|id| character.is_some_and(|character| character.id == *id))
        && team.members.len() >= filter.fewest_players
        && team.score.bottles >= filter.fewest_bottles
        && within(run.tally(player).deaths, filter.most_deaths)
        && within(duration(run), filter.most_minutes.map(seconds))
        && filter.most_perks.is_none_or(|most| perks.len() <= most)
}

fn is_trip_right(filter: &TripFilter, run: &Run, trip: &Past, tally: &Tally) -> bool {
    let balance = run.balance();
    let place = trip.destination;
    let same = |wanted: &Option<String>, id: Option<&String>| {
        wanted.as_ref().is_none_or(|wanted| Some(wanted) == id)
    };
    let objective = balance.objectives.get(place.objective);
    let district = balance.town.districts.get(place.district);
    let condition = place.condition;
    let condition = condition.and_then(|index| balance.run.conditions.get(index));
    trip.level + 1 >= filter.from_level
        && same(&filter.objective, objective.map(|item| &item.id))
        && same(&filter.district, district.map(|item| &item.id))
        && same(&filter.condition, condition.map(|item| &item.id))
        && (trip.is_job_done() || !filter.job_done)
        && within(tally.deaths, filter.most_deaths)
        && within(whole(tally.damage_taken), filter.most_damage_taken)
        && within(whole(trip.seconds), filter.most_minutes.map(seconds))
}

/// Kills that count, by enemy and by weapon or gadget.
fn kills(assignment: &Assignment, run: &Run, tally: &Tally) -> u32 {
    let balance = run.balance();
    let right = |enemy: usize| {
        let enemy = balance.enemies.get(enemy).map(|item| &item.id);
        assignment.enemy.is_none() || assignment.enemy.as_ref() == enemy
    };
    let (own_weapon, own_gadget) = (assignment.weapon.as_ref(), assignment.gadget.as_ref());
    let by_weapon = tally.kills.iter().filter(|((_, weapon), _)| {
        let id = balance.weapons.get(*weapon).map(|item| &item.id);
        own_gadget.is_none() && (own_weapon.is_none() || own_weapon == id)
    });
    let by_gadget = tally.gadget_kills.iter().filter(|((_, gadget), _)| {
        let id = balance.gadgets.get(*gadget).map(|item| &item.id);
        own_weapon.is_none() && (own_gadget.is_none() || own_gadget == id)
    });
    by_weapon
        .chain(by_gadget)
        .filter(|((enemy, _), _)| right(*enemy))
        .map(|(_, count)| count)
        .sum()
}

/// How much the player did for the assignment in this run. For assignments within a run or a trip,
/// this is the best try.
pub(crate) fn count(assignment: &Assignment, run: &Run, player: usize) -> u32 {
    if !is_run_right(&assignment.run, run, player) {
        return 0;
    }
    let trips = run.log().iter().filter_map(|trip| {
        let tally = trip.tallies.get(player)?;
        is_trip_right(&assignment.trip, run, trip, tally).then_some((trip, tally))
    });
    let one = |trip: &Past, tally: &Tally| match assignment.measure {
        Measure::Runs => 1,
        Measure::Trips => u32::from(trip.outcome != crate::Outcome::Lost),
        Measure::Jobs => u32::from(trip.is_job_done()),
        Measure::Kills => kills(assignment, run, tally),
        Measure::Streak => tally.best_streak,
        Measure::Deaths => tally.deaths,
        Measure::Damage => whole(tally.damage),
        Measure::DamageTaken => whole(tally.damage_taken),
        Measure::Upgrades => tally.upgrades,
        Measure::Pills => tally.pills,
        Measure::Elites => tally.elites,
        Measure::Urns => tally.urns,
        Measure::Dashes => tally.dashes,
        Measure::Meters => whole(tally.meters),
        Measure::Minutes => whole(trip.seconds) / seconds(1),
        Measure::Bottles => trip.bottles,
    };
    let amounts = trips.map(|(trip, tally)| one(trip, tally));
    let is_best = assignment.within == Scope::Trip
        || matches!(assignment.measure, Measure::Runs | Measure::Streak);
    if is_best {
        amounts.max().unwrap_or(0)
    } else {
        amounts.fold(0, u32::saturating_add)
    }
}
