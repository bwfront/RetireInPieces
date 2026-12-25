//! What the run has brought: bottles, experience, assignments, and records, one after the other.

use game_data::Balance;
use game_sim::{Advance, Earnings, Payslip as Pay, Profile, Record, Source};
use godot::classes::Control;
use godot::prelude::*;

use super::super::file::clock;
use super::super::share;
use super::{Cue, Desk, RunResult, SLIP};
use crate::texts::{fill, number};
use crate::ui::goods::Prize;
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const LEFT: f32 = 36.0;
const WIDTH: f32 = SLIP.size.x - 72.0;
/// Assignments that fit, the finished ones first.
const MOST_ORDERS: usize = 5;
const ORDER: f32 = 52.0;
const ORDERS_TOP: f32 = 226.0;
const RECORDS_TOP: f32 = 494.0;

/// How long everything takes.
const COUNTING: f32 = 1.0;
const RISING: f32 = 1.5;
const ORDER_SECONDS: f32 = 0.5;
const RECORD_SECONDS: f32 = 0.35;

/// An assignment on the slip.
struct Line {
    all: Gd<Control>,
    meter: Meter,
    before: f32,
    after: f32,
    stamp: Option<Gd<Control>>,
}

pub(super) struct Payslip {
    bottles: Words,
    collected: u32,
    rank: Words,
    experience: Meter,
    points: Words,
    /// Experience before and after the run.
    career: (u32, u32),
    /// The number of the rank that is shown.
    number: usize,
    lines: Vec<Line>,
    records: Vec<Gd<Control>>,
    /// Assignments and records that are visible.
    written: usize,
    /// What the wallet shows as soon as the bottles are counted.
    wallet: (u32, u32),
    ticks: u32,
    counted: bool,
    done: bool,
}

/// From 0 to 1 while the time passes from `start` on.
fn passed(time: f32, start: f32, seconds: f32) -> f32 {
    ((time - start) / seconds).clamp(0.0, 1.0)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a number on its way to the exact one"
)]
fn between(before: u32, after: u32, share: f32) -> u32 {
    if share >= 1.0 {
        return after;
    }
    let way = after.saturating_sub(before) as f32 * share;
    before.saturating_add(way as u32)
}

/// The number of the rank, its ID, and how far it is to the next one.
fn standing(balance: &Balance, experience: u32) -> (usize, String, f32) {
    let profile = Profile {
        experience,
        ..Profile::default()
    };
    let (number, rank, next) = profile.rank(balance);
    let start = rank.map_or(0, |rank| rank.experience);
    let way = next.map_or(1.0, |next| {
        let all = next.experience.saturating_sub(start);
        share(experience.saturating_sub(start), all)
    });
    let id = rank.map_or_else(String::new, |rank| rank.id.clone());
    (number, id, way)
}

/// The most interesting assignments: finished ones, then those that are nearly finished.
fn interesting(balance: &Balance, earnings: &Earnings) -> Vec<(Advance, u32, bool)> {
    let steps = |id: &str| {
        let mut list = balance.assignments.list.iter();
        list.find(|item| item.id == id).map(|item| &item.steps)
    };
    let finished = |id: &str| {
        let mut awards = earnings.awards.iter();
        awards.any(|award| matches!(&award.source, Source::Assignment { id: own, .. } if own == id))
    };
    let lines = earnings.advances.iter().filter_map(|advance| {
        let steps = steps(&advance.id)?;
        let done = finished(&advance.id);
        let goal = if done {
            let mut reached = steps.iter().rev();
            reached.find(|step| step.goal <= advance.after)
        } else {
            steps.iter().find(|step| step.goal > advance.after)
        };
        Some((advance.clone(), goal?.goal, done))
    });
    let mut lines: Vec<_> = lines.collect();
    lines.sort_by(|a, b| {
        let near = |line: &(Advance, u32, bool)| share(line.0.after, line.1);
        b.2.cmp(&a.2).then(near(b).total_cmp(&near(a)))
    });
    lines.truncate(MOST_ORDERS);
    lines
}

fn record(root: &Gd<Node3D>, record: Record) -> (GString, String) {
    let count = |amount: u32| number(root, u64::from(amount)).to_string();
    match record {
        Record::HighestLevel(level) => (root.tr("file.highest_level"), level.to_string()),
        Record::TeamLevel(level) => (root.tr("file.team_level"), count(level)),
        Record::LongestRun(seconds) => (root.tr("file.longest_run"), clock(seconds)),
        Record::MostKills(amount) => (root.tr("file.most_kills"), count(amount)),
        Record::LongestStreak(amount) => (root.tr("file.longest_streak"), count(amount)),
        Record::MostBottles(amount) => (root.tr("file.most_bottles"), count(amount)),
    }
}

/// Where the bottles come from: "Time 40 + Level 25 + ..."
fn parts(root: &Gd<Node3D>, pay: Pay) -> GString {
    let all = [
        ("report.pay.time", pay.time),
        ("report.pay.level", pay.level),
        ("report.pay.jobs", pay.jobs),
        ("report.pay.win", pay.win),
        ("report.pay.found", pay.found),
        ("report.pay.bonus", pay.bonus),
        ("report.pay.care", pay.care),
        ("report.pay.allowance", pay.allowance),
    ];
    let parts = all.into_iter().filter(|(_, bottles)| *bottles > 0);
    let parts = parts.map(|(key, bottles)| {
        let bottles = number(root, u64::from(bottles)).to_string();
        fill(&root.tr(key), "n", &bottles).to_string()
    });
    let parts: Vec<String> = parts.collect();
    GString::from(parts.join("  +  ").as_str())
}

/// An assignment with its bar, and the stamp for a finished one.
fn order(
    paper: &mut Gd<Control>,
    desk: &Desk<'_>,
    earnings: &Earnings,
    index: usize,
    (advance, goal, done): &(Advance, u32, bool),
) -> Line {
    let root = desk.root;
    let top = many(index).mul_add(ORDER, ORDERS_TOP);
    let mut line = Control::new_alloc();
    theme::place(paper, &line, theme::rect(LEFT, top, WIDTH, ORDER));
    let area = theme::rect(0.0, 0.0, 330.0, ORDER - 6.0);
    Words::line(&mut line, (Font::Text, 26, theme::INK), area)
        .with(&root.tr(&format!("assignment.{}", advance.id)));
    let area = theme::rect(344.0, 12.0, 270.0, 22.0);
    let meter = Meter::new(&mut line, area, theme::ORANGE);
    let area = theme::rect(626.0, 0.0, 190.0, ORDER - 6.0);
    let count = number(root, u64::from(advance.after.min(*goal)));
    let text = format!("{count} / {}", number(root, u64::from(*goal)));
    if *done {
        let mine =
            |source: &Source| matches!(source, Source::Assignment { id, .. } if *id == advance.id);
        let awards = earnings.awards.iter().filter(|award| mine(&award.source));
        let bottles: u32 = awards.map(|award| award.bottles).sum();
        let text = format!("+ {}", Prize::Bottles(bottles).text(root));
        Words::line(&mut line, (Font::Text, 26, theme::GREEN), area).with(&GString::from(&text));
    } else {
        Words::line(&mut line, (Font::Typewriter, 24, theme::INK), area)
            .with(&GString::from(&text));
    }
    let stamp = done.then(|| {
        let area = theme::rect(WIDTH - 168.0, -2.0, 172.0, ORDER - 4.0);
        let mut stamp = theme::stamp(&mut line, &root.tr("orders.done"), 24, theme::GREEN, area);
        stamp.set_visible(false);
        stamp
    });
    line.set_visible(false);
    Line {
        all: line,
        meter,
        before: share(advance.before, *goal),
        after: share(advance.after, *goal),
        stamp,
    }
}

impl Payslip {
    pub(super) fn new(paper: &mut Gd<Control>, desk: &Desk<'_>, result: &RunResult) -> Self {
        let root = desk.root;
        let earnings = &result.earnings;
        theme::image(paper, "sign_bottle", theme::rect(24.0, 12.0, 92.0, 92.0));
        let area = theme::rect(118.0, 8.0, 250.0, 96.0);
        let bottles = Words::line(paper, (Font::Slab, 66, theme::GREEN), area);
        let area = theme::rect(382.0, 14.0, WIDTH - 346.0, 48.0);
        Words::line(paper, (Font::Text, 30, theme::INK), area).with(&root.tr("report.bottles"));
        let area = theme::rect(382.0, 56.0, WIDTH - 346.0, 48.0);
        Words::line(paper, (Font::Text, 24, theme::FADED_INK), area)
            .with(&parts(root, earnings.pay));
        theme::rule(paper, LEFT, 110.0, WIDTH);
        theme::image(paper, "sign_rank", theme::rect(24.0, 118.0, 92.0, 92.0));
        let area = theme::rect(124.0, 118.0, 610.0, 48.0);
        let rank = Words::line(paper, (Font::Slab, 32, theme::RED), area);
        let area = theme::rect(746.0, 118.0, WIDTH - 710.0, 48.0);
        let points = Words::line(paper, (Font::Typewriter, 26, theme::INK), area).right();
        let area = theme::rect(124.0, 172.0, WIDTH - 88.0, 30.0);
        let experience = Meter::new(paper, area, theme::ORANGE);
        theme::rule(paper, LEFT, 216.0, WIDTH);
        let lines = interesting(desk.balance, earnings);
        let lines = lines.iter().enumerate();
        let lines = lines.map(|(index, line)| order(paper, desk, earnings, index, line));
        let lines: Vec<Line> = lines.collect();
        let records = earnings.records.iter().enumerate().map(|(index, own)| {
            let left = many(index % 3).mul_add(WIDTH / 3.0, LEFT);
            let top = many(index / 3).mul_add(46.0, RECORDS_TOP);
            let mut chip = Control::new_alloc();
            theme::place(paper, &chip, theme::rect(left, top, WIDTH / 3.0, 44.0));
            chip.set_pivot_offset(Vector2::new(WIDTH / 6.0, 22.0));
            theme::image(&mut chip, "sign_record", theme::rect(0.0, 0.0, 42.0, 42.0));
            let (name, amount) = record(root, *own);
            let area = theme::rect(48.0, 0.0, WIDTH / 3.0 - 60.0, 44.0);
            Words::line(&mut chip, (Font::Text, 23, theme::RED), area)
                .with(&GString::from(format!("{name}: {amount}").as_str()));
            chip.set_visible(false);
            chip
        });
        let records: Vec<_> = records.collect();
        theme::rule(paper, LEFT, 588.0, WIDTH);
        let before = &result.before;
        let mut slip = Self {
            bottles,
            collected: earnings.pay.total(),
            rank,
            experience,
            points,
            career: (
                before.experience,
                before.experience.saturating_add(earnings.experience),
            ),
            number: before.rank(desk.balance).0,
            lines,
            records,
            written: 0,
            wallet: (
                before.bottles.saturating_add(earnings.pay.total()),
                before.bottles.saturating_add(earnings.all_bottles()),
            ),
            ticks: 0,
            counted: false,
            done: false,
        };
        slip.count(desk, 0.0, 0.0);
        slip
    }

    pub(super) const fn is_done(&self) -> bool {
        self.done
    }

    /// What is in the wallet, as soon as the bottles are counted.
    pub(super) fn paid(&self) -> Option<u32> {
        let (collected, all) = self.wallet;
        let everything = self.written >= self.lines.len();
        self.counted
            .then_some(if everything { all } else { collected })
    }

    /// Bottles and experience on their way. Returns whether somebody was promoted.
    fn count(&mut self, desk: &Desk<'_>, bottles: f32, career: f32) -> bool {
        let root = desk.root;
        let collected = number(root, u64::from(between(0, self.collected, bottles)));
        self.bottles
            .set(&GString::from(format!("+{collected}").as_str()));
        let (before, after) = self.career;
        let now = between(before, after, career);
        let (number, id, way) = standing(desk.balance, now);
        let name = root.tr(&format!("rank.{id}")).to_string();
        let text = fill(&root.tr("career.rank"), "n", &number.to_string());
        self.rank.set(&fill(&text, "name", &name));
        let (first, _, start) = standing(desk.balance, before);
        self.experience
            .set(if first == number { start } else { 0.0 }, way);
        let gained = crate::texts::number(root, u64::from(now - before)).to_string();
        self.points
            .set(&fill(&root.tr("report.experience"), "n", &gained));
        std::mem::replace(&mut self.number, number) != number
    }

    /// Fills in everything until this moment, or simply everything.
    pub(super) fn write(&mut self, desk: &Desk<'_>, time: f32, all: bool) -> Option<Cue> {
        if self.done {
            return None;
        }
        let time = if all { f32::MAX } else { time };
        let mut cue = None;
        let bottles = passed(time, 0.0, COUNTING);
        let career = passed(time, COUNTING, RISING);
        let promoted = self.count(desk, bottles, career);
        // The numbers rattle while they run.
        let ticks = between(0, 12, bottles) + between(0, 14, career);
        if std::mem::replace(&mut self.ticks, ticks) != ticks {
            cue = Some(Cue::Count);
        }
        if bottles >= 1.0 && !self.counted {
            self.counted = true;
            cue = Some(Cue::Buy);
        }
        if promoted {
            cue = Some(Cue::Reward);
            theme::slam(&mut self.rank.label().clone().upcast());
        }
        let mut start = COUNTING + RISING + 0.2;
        for (index, line) in self.lines.iter_mut().enumerate() {
            let share = passed(time, start, ORDER_SECONDS * 0.7);
            if share > 0.0 {
                line.all.set_visible(true);
                let now = (line.after - line.before).mul_add(share, line.before);
                line.meter.set(line.before, now);
            }
            if share >= 1.0 && self.written <= index {
                self.written = index + 1;
                if let Some(stamp) = &mut line.stamp {
                    stamp.set_visible(true);
                    if !all {
                        theme::slam(stamp);
                    }
                    cue = Some(Cue::Accept);
                } else {
                    cue = Some(Cue::Count);
                }
            }
            start += ORDER_SECONDS;
        }
        for (index, chip) in self.records.iter_mut().enumerate() {
            let number = self.lines.len() + index;
            if time > start && self.written <= number {
                self.written = number + 1;
                chip.set_visible(true);
                if !all {
                    theme::slam(chip);
                }
                cue = Some(Cue::Accept);
            }
            start += RECORD_SECONDS;
        }
        self.done = time > start;
        cue
    }
}

#[cfg(test)]
mod tests {
    use game_data::Balance;
    use game_sim::{Advance, Award, Earnings, Source};

    use super::{between, interesting, standing};

    #[test]
    fn numbers_arrive_where_they_should() {
        assert_eq!(between(10, 20, 0.0), 10);
        assert_eq!(between(10, 20, 0.5), 15);
        assert_eq!(between(10, u32::MAX, 1.0), u32::MAX);
    }

    #[test]
    fn finished_assignments_come_first() -> Result<(), game_data::DataError> {
        let balance = Balance::builtin()?;
        let advance = |id: &str, after| Advance {
            id: id.to_owned(),
            before: 0,
            after,
        };
        let award = Award {
            source: Source::Assignment {
                id: "hospital_regular".to_owned(),
                step: 0,
            },
            bottles: 20,
            unlock: None,
            epitaph: None,
        };
        let earnings = Earnings {
            advances: vec![
                advance("pest_control", 40),
                advance("scooter_scrap", 1499),
                advance("hospital_regular", 12),
                advance("unknown", 1),
            ],
            awards: vec![award],
            ..Earnings::default()
        };
        let lines = interesting(&balance, &earnings);
        let ids: Vec<&str> = lines.iter().map(|(own, ..)| own.id.as_str()).collect();
        assert_eq!(ids, ["hospital_regular", "scooter_scrap", "pest_control"]);
        assert!(
            lines
                .first()
                .is_some_and(|(_, goal, done)| *done && *goal == 6)
        );
        Ok(())
    }

    #[test]
    fn the_bar_starts_over_with_every_rank() -> Result<(), game_data::DataError> {
        let balance = Balance::builtin()?;
        let second = balance
            .career
            .ranks
            .get(1)
            .map_or(0, |rank| rank.experience);
        let (number, _, way) = standing(&balance, second - 1);
        assert!(number == 1 && way > 0.9);
        let (number, _, way) = standing(&balance, second);
        assert!(number == 2 && way < 0.01);
        assert!((standing(&balance, u32::MAX).2 - 1.0).abs() < 0.001);
        Ok(())
    }
}
