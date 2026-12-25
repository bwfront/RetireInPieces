//! The personnel file: the rank, everything that is still to come, and what somebody has done.

use game_sim::{Records, Source, Topic};
use godot::classes::Control;
use godot::prelude::*;

use super::{Cue, Desk, Screen, Step, hint, share};
use crate::names::heir;
use crate::texts::{fill, number};
use crate::ui::goods::Prize;
use crate::ui::grid::{Act, Grid, Layout};
use crate::ui::header::Header;
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const TOP: Rect2 = Rect2::new(Vector2::new(96.0, 172.0), Vector2::new(880.0, 196.0));
const LADDER: Rect2 = Rect2::new(Vector2::new(96.0, 392.0), Vector2::new(856.0, 584.0));
const RUNG: Vector2 = Vector2::new(856.0, 88.0);
const PAPER: Rect2 = Rect2::new(Vector2::new(1016.0, 172.0), Vector2::new(808.0, 804.0));

pub(crate) struct File {
    sheet: Sheet,
    header: Header,
    grid: Grid,
    hint: IconText,
    unseen: bool,
}

/// The rank, and how much is missing until the next one.
fn career(page: &mut Gd<Control>, desk: &Desk<'_>) {
    let root = desk.root;
    let profile = desk.progress.profile();
    let (index, rank, next) = profile.rank(desk.balance);
    let paper = theme::panel(&theme::paper());
    theme::place(page, &paper, TOP);
    let mut paper = paper.upcast::<Control>();
    theme::image(
        &mut paper,
        "sign_rank",
        theme::rect(18.0, 14.0, 168.0, 168.0),
    );
    let name = rank.map_or_else(GString::new, |rank| root.tr(&format!("rank.{}", rank.id)));
    let text = fill(&root.tr("file.rank"), "n", &index.to_string());
    let area = theme::rect(204.0, 14.0, 650.0, 30.0);
    Words::line(&mut paper, (Font::Typewriter, 23, theme::FADED_INK), area).with(&text);
    let area = theme::rect(204.0, 44.0, 650.0, 58.0);
    Words::line(&mut paper, (Font::Slab, 42, theme::RED), area).with(&name);
    let start = rank.map_or(0, |rank| rank.experience);
    let area = theme::rect(204.0, 110.0, 650.0, 30.0);
    let mut meter = Meter::new(&mut paper, area, theme::ORANGE);
    let text = if let Some(next) = next {
        let done = profile.experience.saturating_sub(start);
        let share = share(done, next.experience.saturating_sub(start));
        meter.set(share, share);
        let missing = next.experience.saturating_sub(profile.experience);
        let missing = number(root, u64::from(missing)).to_string();
        let name = root.tr(&format!("rank.{}", next.id)).to_string();
        let text = fill(&root.tr("file.next_rank"), "n", &missing);
        fill(&text, "name", &name)
    } else {
        meter.set(1.0, 1.0);
        root.tr("file.last_rank")
    };
    let area = theme::rect(204.0, 146.0, 650.0, 36.0);
    Words::line(&mut paper, (Font::Text, 25, theme::INK), area).with(&text);
}

/// One rank, with what it brings.
fn rung(cell: &mut Gd<Control>, desk: &Desk<'_>, index: usize) -> Color {
    let root = desk.root;
    let Some(rank) = desk.balance.career.ranks.get(index) else {
        return theme::PAPER;
    };
    let (now, ..) = desk.progress.profile().rank(desk.balance);
    let reached = index < now;
    let area = theme::rect(10.0, 0.0, 74.0, RUNG.y);
    let color = if reached {
        theme::RED
    } else {
        theme::FADED_INK
    };
    Words::line(cell, (Font::Slab, 38, color), area)
        .centered()
        .with(&GString::from((index + 1).to_string().as_str()));
    let area = theme::rect(94.0, 6.0, 330.0, 46.0);
    Words::line(cell, (Font::Slab, 25, theme::INK), area)
        .with(&root.tr(&format!("rank.{}", rank.id)));
    let points = number(root, u64::from(rank.experience)).to_string();
    let area = theme::rect(94.0, 50.0, 330.0, 28.0);
    Words::line(cell, (Font::Typewriter, 20, theme::FADED_INK), area).with(&fill(
        &root.tr("file.points"),
        "n",
        &points,
    ));
    let source = Source::Rank {
        id: rank.id.clone(),
        number: index + 1,
    };
    let mut prizes = Prize::promised(desk.balance, &source);
    prizes.truncate(2);
    let width = 416.0 / many(prizes.len().max(1));
    for (index, prize) in prizes.iter().enumerate() {
        let left = many(index).mul_add(width, 434.0);
        prize.picture(cell, theme::rect(left, 11.0, 66.0, 66.0));
        let area = theme::rect(left + 72.0, 4.0, width - 78.0, RUNG.y - 8.0);
        Words::new(cell, (Font::Text, 21, theme::INK), area)
            .level()
            .with(&prize.text(root));
    }
    if index + 1 == now {
        Color::from_rgb(1.0, 0.87, 0.5)
    } else if reached {
        Color::from_rgb(0.85, 0.89, 0.74)
    } else {
        Color::from_rgb(0.76, 0.71, 0.66)
    }
}

/// "12:34", or with hours in front.
pub(super) fn clock(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Everything that was counted, in two blocks: the best and the sum.
fn lines(root: &Gd<Node3D>, records: &Records) -> [Vec<(&'static str, GString)>; 2] {
    let count = |amount: u32| number(root, u64::from(amount));
    let level = if records.highest_level > 0 {
        GString::from(records.highest_level.to_string().as_str())
    } else {
        root.tr("file.none")
    };
    let fastest = records.fastest_run.map(clock);
    let fastest = fastest.map_or_else(|| root.tr("file.none"), |time| GString::from(&time));
    let saved = number(root, records.pension_saved).to_string();
    [
        vec![
            ("file.highest_level", level),
            ("file.fastest_run", fastest),
            ("file.most_kills", count(records.most_kills)),
            ("file.longest_streak", count(records.longest_streak)),
            ("file.most_bottles", count(records.most_bottles)),
        ],
        vec![
            ("file.runs", count(records.runs)),
            ("file.finished", count(records.finished)),
            ("file.went_home", count(records.went_home)),
            ("file.lost", count(records.lost)),
            ("file.jobs", count(records.jobs)),
            ("file.kills", count(records.kills)),
            ("file.deaths", count(records.deaths)),
            ("file.bottles", count(records.bottles)),
            ("file.meters", {
                let meters = count(records.meters).to_string();
                fill(&root.tr("hud.meters"), "n", &meters)
            }),
            ("file.time", GString::from(clock(records.seconds).as_str())),
            ("file.saved", fill(&root.tr("hud.euros"), "amount", &saved)),
        ],
    ]
}

fn statistics(page: &mut Gd<Control>, desk: &Desk<'_>) {
    let root = desk.root;
    let profile = desk.progress.profile();
    let mut paper = theme::panel(&theme::paper());
    theme::place(page, &paper, PAPER);
    paper.set_rotation_degrees(0.4);
    let mut paper = paper.upcast::<Control>();
    let duty = profile.on_duty(desk.balance);
    let who = duty.map_or("", |(character, _)| character.id.as_str());
    let name = heir(who, 0);
    let area = theme::rect(36.0, 14.0, 736.0, 28.0);
    Words::line(&mut paper, (Font::Typewriter, 21, theme::FADED_INK), area)
        .with(&root.tr("file.form"));
    let area = theme::rect(36.0, 42.0, 736.0, 54.0);
    Words::line(&mut paper, (Font::Slab, 38, theme::RED), area).with(&GString::from(&name));
    let mut top = 104.0;
    let titles = ["file.records", "file.sums"];
    for (title, lines) in titles.iter().zip(lines(root, &profile.records)) {
        let area = theme::rect(36.0, top, 736.0, 36.0);
        Words::line(&mut paper, (Font::Slab, 25, theme::INK), area).with(&root.tr(*title));
        top += 38.0;
        for (key, amount) in lines {
            theme::rule(&mut paper, 36.0, top, 736.0);
            let area = theme::rect(36.0, top + 2.0, 500.0, 34.0);
            Words::line(&mut paper, (Font::Text, 24, theme::INK), area).with(&root.tr(key));
            let area = theme::rect(540.0, top + 2.0, 232.0, 34.0);
            Words::line(&mut paper, (Font::Typewriter, 25, theme::INK), area)
                .right()
                .with(&amount);
            top += 36.5;
        }
        top += 12.0;
    }
}

impl File {
    pub(crate) fn new(desk: &Desk<'_>) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.7, Vector2::new(0.0, 70.0));
        let profile = desk.progress.profile();
        let header = Header::new(
            &mut sheet,
            &root.tr("file.title"),
            &root.tr("file.text"),
            profile.bottles,
        );
        let page = &mut sheet.page;
        career(page, desk);
        statistics(page, desk);
        let layout = Layout {
            area: LADDER,
            cell: RUNG,
            gap: 10.0,
        };
        let mut grid = Grid::new(page, layout);
        let (number, ..) = profile.rank(desk.balance);
        // The next rank is what the player wants to see, and what comes after it.
        let count = desk.balance.career.ranks.len();
        grid.select((number + 2).min(count));
        grid.fill(count, |cell, index| rung(cell, desk, index));
        grid.select(number);
        let hint = hint(page);
        Self {
            sheet,
            header,
            grid,
            hint,
            unseen: true,
        }
    }
}

impl Screen for File {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_file"), desk.device);
        self.header.update(nav.seconds);
        if nav.back {
            return Step::Back;
        }
        if std::mem::take(&mut self.unseen) {
            let balance = desk.balance;
            desk.progress
                .change(|profile| profile.look_at(balance, Topic::Rank));
        }
        if self.grid.update(nav) == Some(Act::Moved) {
            desk.cue = Some(Cue::Move);
        }
        Step::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn times_are_easy_to_read() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(754), "12:34");
        assert_eq!(clock(3 * 3600 + 5), "3:00:05");
    }
}
