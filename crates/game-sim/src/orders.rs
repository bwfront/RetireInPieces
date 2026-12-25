//! Finds out how much a run did for an assignment.

use game_data::{Assignment, Balance, Finish, Measure, RunFilter, Scope};

use crate::tally::whole;
use crate::{Deeds, Ending, Past};

/// How many seconds a filter allows.
const fn seconds(minutes: u32) -> u32 {
    minutes * 60 // not-balance: seconds per minute
}

/// Whether there is no limit, or the amount stays below it.
fn within(amount: u32, limit: Option<u32>) -> bool {
    limit.is_none_or(|limit| amount <= limit)
}

fn is_right(filter: &RunFilter, past: &Past, deeds: &Deeds) -> bool {
    let wanted = filter.ending.map(|ending| match ending {
        Finish::Finished => Ending::Finished,
        Finish::Lost => Ending::Lost,
    });
    let evolved = |id: &String| {
        let mut own = deeds.weapons.iter();
        own.any(|own| own.evolved && own.weapon == *id)
    };
    wanted.is_none_or(|wanted| past.ending == wanted)
        && past.level + 1 >= filter.from_level
        && (filter.district.as_ref()).is_none_or(|id| past.district == *id)
        && (filter.condition.is_none() || filter.condition == past.condition)
        && (filter.character.as_ref()).is_none_or(|id| deeds.character == *id)
        && filter.evolved.as_ref().is_none_or(evolved)
        && past.deeds.len() >= filter.fewest_players
        && within(deeds.tally.deaths, filter.most_deaths)
        && within(whole(deeds.tally.damage_taken), filter.most_damage_taken)
        && within(whole(past.seconds), filter.most_minutes.map(seconds))
        && (filter.most_weapons).is_none_or(|most| deeds.weapons.len() <= most)
}

/// How much the player did for the assignment in this run.
pub(crate) fn count(assignment: &Assignment, past: &Past, player: usize) -> u32 {
    let Some(deeds) = past.deeds.get(player) else {
        return 0;
    };
    if !is_right(&assignment.run, past, deeds) {
        return 0;
    }
    let tally = &deeds.tally;
    let many = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    match assignment.measure {
        Measure::Runs => 1,
        Measure::Jobs => {
            let jobs = past.jobs.iter();
            let wanted = assignment.objective.as_ref();
            many(jobs.filter(|id| wanted.is_none_or(|w| w == *id)).count())
        }
        Measure::Kills => {
            let same = |wanted: &Option<String>, id: &String| {
                wanted.as_ref().is_none_or(|wanted| wanted == id)
            };
            let kills = deeds.kills.iter().filter(|kills| {
                same(&assignment.enemy, &kills.enemy)
                    && same(&assignment.weapon, &kills.weapon)
                    && same(&assignment.gadget, &kills.gadget)
            });
            kills.map(|kills| kills.count).sum()
        }
        Measure::Streak => tally.best_streak,
        Measure::Deaths => tally.deaths,
        Measure::Damage => whole(tally.damage),
        Measure::DamageTaken => whole(tally.damage_taken),
        Measure::Upgrades => tally.upgrades,
        Measure::Pills => tally.pills,
        Measure::Elites => tally.elites,
        Measure::Dashes => tally.dashes,
        Measure::Meters => whole(tally.meters),
        Measure::Minutes => whole(past.seconds) / seconds(1),
        Measure::Bottles => past.score.bottles,
        Measure::Level => past.team_level,
        Measure::Evolutions => many(deeds.weapons.iter().filter(|own| own.evolved).count()),
    }
}

/// Whether the assignment counts every run, or only the best one.
pub(crate) const fn adds_up(assignment: &Assignment) -> bool {
    matches!(assignment.within, Scope::Career)
        && !matches!(assignment.measure, Measure::Streak | Measure::Level)
}

/// Deposit bottles for a run, line by line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Payslip {
    pub time: u32,
    pub level: u32,
    pub jobs: u32,
    pub win: u32,
    /// Found in the town.
    pub found: u32,
    /// For the care level and the condition.
    pub bonus: u32,
    /// From the care plan.
    pub care: u32,
    /// What the ministry added because there was so little.
    pub allowance: u32,
}

impl Payslip {
    pub const fn total(&self) -> u32 {
        let work = self.time + self.level + self.jobs + self.win + self.found;
        work + self.bonus + self.care + self.allowance
    }

    pub(crate) fn new(balance: &Balance, past: &Past, player: usize) -> Self {
        let pay = &balance.career.pay;
        let jobs = u32::try_from(past.jobs.len()).unwrap_or(u32::MAX);
        let mut slip = Self {
            time: whole(past.seconds) * pay.minute / seconds(1),
            level: past.team_level.saturating_sub(1).saturating_mul(pay.level),
            jobs: jobs.saturating_mul(pay.job),
            win: if past.ending == Ending::Finished {
                pay.win
            } else {
                0
            },
            found: past.score.bottles,
            ..Self::default()
        };
        let extra = crate::run::bonus(balance, past.condition.as_deref(), past.level);
        slip.bonus = percent(slip.total(), extra);
        let care = past
            .deeds
            .get(player)
            .map_or(0.0, |own| own.bottles_percent);
        slip.care = percent(slip.total(), whole(care));
        slip.allowance = pay.least.saturating_sub(slip.total());
        slip
    }
}

/// So many percent of an amount.
fn percent(amount: u32, percent: u32) -> u32 {
    let share = u64::from(amount) * u64::from(percent) / 100; // not-balance: percent
    u32::try_from(share).unwrap_or(u32::MAX)
}
