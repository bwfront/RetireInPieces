//! The upper edge: how far the next level is, the time, the team, and what else could be done.

use game_sim::{Event, Mission, Rank, Stage, World};
use godot::builtin::Side;
use godot::classes::{ColorRect, Control, Panel};
use godot::prelude::*;

use super::{Scene, anchor};
use crate::space::ease;
use crate::texts::{fill, number};
use crate::ui::theme::{self, Font, rect};
use crate::ui::words::Words;

const BAR: f32 = 22.0;
const EDGE: f32 = 5.0;
const MEDAL: f32 = 66.0;
/// The bar runs after the real value.
const SPEED: f32 = 14.0;

/// A number with a picture in front of it.
struct Counter {
    holder: Gd<Control>,
    text: Words,
    shown: Option<u64>,
}

impl Counter {
    /// In a corner. On the right side, the picture comes last.
    fn new(corner: &mut Gd<Control>, sign: &str, place: Vector2, is_right: bool) -> Self {
        let mut holder = Control::new_alloc();
        theme::place(
            corner,
            &holder,
            Rect2::new(place, Vector2::new(210.0, 46.0)),
        );
        let (sign_x, text_x) = if is_right { (164.0, 0.0) } else { (0.0, 54.0) };
        theme::image(&mut holder, sign, rect(sign_x, 0.0, 46.0, 46.0));
        let look = (Font::Slab, 32, theme::PAPER);
        let text = Words::line(&mut holder, look, rect(text_x, 0.0, 154.0, 46.0)).outlined(9);
        Self {
            holder,
            text: if is_right { text.right() } else { text },
            shown: None,
        }
    }

    /// `jumps` is for numbers that rarely change.
    fn show(&mut self, amount: u64, jumps: bool) {
        if self.shown == Some(amount) {
            return;
        }
        if jumps && self.shown.is_some() {
            theme::bounce(&mut self.holder);
        }
        self.shown = Some(amount);
        self.text.set(&number(&self.holder, amount));
    }
}

pub(super) struct Top {
    fill: Gd<ColorRect>,
    /// How much of the bar is filled, and how brightly it shines.
    share: f32,
    shine: f32,
    level: Words,
    medal: Gd<Control>,
    number: u32,
    clock: Words,
    goal: Words,
    lives: Counter,
    kills: Counter,
    bottles: Counter,
    task: Words,
}

fn stripe(page: &mut Gd<Control>, color: Color, height: f32) -> Gd<ColorRect> {
    let mut stripe = ColorRect::new_alloc();
    stripe.set_color(color);
    page.add_child(&stripe);
    stripe.set_anchor(Side::RIGHT, 1.0);
    stripe.set_offset(Side::RIGHT, 0.0);
    stripe.set_offset(Side::BOTTOM, height);
    stripe
}

fn medal(middle: &mut Gd<Control>) -> (Gd<Panel>, Words) {
    let mut style = theme::surface(theme::GOLD, 33);
    style.set_border_width_all(6);
    let medal = theme::panel(&style);
    theme::place(middle, &medal, rect(MEDAL * -0.5, 3.0, MEDAL, MEDAL));
    let mut inside = medal.clone().upcast::<Control>();
    let look = (Font::Slab, 34, theme::INK);
    let level = Words::line(
        &mut inside,
        look,
        rect(6.0, 6.0, MEDAL - 12.0, MEDAL - 14.0),
    );
    (medal, level.centered())
}

fn whole_seconds(left: f32) -> String {
    format!("{:.0}", left.ceil())
}

/// Minutes and seconds.
pub(super) fn clock(seconds: f32) -> String {
    let minutes = (seconds / 60.0).floor();
    let seconds = minutes.mul_add(-60.0, seconds).floor();
    format!("{minutes:.0}:{seconds:02.0}")
}

impl Top {
    pub(super) fn new(page: &mut Gd<Control>) -> Self {
        stripe(page, theme::INK, BAR + EDGE);
        let fill = stripe(page, theme::GOLD, BAR);
        let mut middle = anchor(page, 0.5, 0.0);
        let (medal, level) = medal(&mut middle);
        let look = (Font::Text, 30, theme::PAPER);
        let clock = Words::line(&mut middle, look, rect(-300.0, MEDAL, 600.0, 36.0));
        let look = (Font::Text, 22, theme::GOLD);
        let goal = Words::line(&mut middle, look, rect(-300.0, MEDAL + 34.0, 600.0, 30.0));
        let mut left = anchor(page, 0.0, 0.0);
        let mut right = anchor(page, 1.0, 0.0);
        let (first, second) = (Vector2::new(-234.0, 40.0), Vector2::new(-234.0, 92.0));
        let task = (Font::Text, 26, theme::GOLD);
        Self {
            fill,
            share: 0.0,
            shine: 0.0,
            level,
            medal: medal.upcast(),
            number: 0,
            clock: clock.centered().outlined(9),
            goal: goal.centered().outlined(8),
            lives: Counter::new(&mut left, "sign_life", Vector2::new(24.0, 40.0), false),
            kills: Counter::new(&mut right, "sign_kill", first, true),
            bottles: Counter::new(&mut right, "sign_bottle", second, true),
            task: Words::new(&mut right, task, rect(-444.0, 148.0, 420.0, 70.0))
                .right()
                .outlined(8),
        }
    }

    pub(super) const fn start(&mut self) {
        self.share = 0.0;
        self.number = 0;
        self.lives.shown = None;
        self.kills.shown = None;
        self.bottles.shown = None;
    }

    pub(super) fn react(&mut self, world: &World) {
        for event in world.events() {
            match event {
                Event::PointTaken { .. } => self.shine = self.shine.max(0.35),
                Event::LevelUp { .. } => {
                    // It fills up completely before it starts again.
                    self.share = 1.0;
                    self.shine = 1.0;
                }
                _ => {}
            }
        }
    }

    pub(super) fn draw(&mut self, scene: &Scene<'_>) {
        let world = scene.world;
        let level = world.team_level();
        let part = |points: u32| f64::from(points) / f64::from(level.needed.max(1));
        #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
        let goal = if world.draft().is_some() {
            1.0
        } else {
            part(level.points).min(1.0) as f32
        };
        // It only runs forward. A new level starts from the left.
        if goal < self.share {
            self.share = 0.0;
        }
        self.share = (goal - self.share).mul_add(ease(SPEED, scene.seconds), self.share);
        self.shine = scene.seconds.mul_add(-2.6, self.shine).max(0.0);
        self.fill.set_anchor(Side::RIGHT, self.share);
        self.fill.set_offset(Side::RIGHT, 0.0);
        let color = theme::GOLD.lerp(Color::WHITE, f64::from(self.shine));
        self.fill.set_color(color);
        if self.number != level.number {
            self.number = level.number;
            self.level
                .set(&GString::from(level.number.to_string().as_str()));
            theme::slam(&mut self.medal);
        }
        self.draw_goal(world);
        let score = world.score();
        self.lives.show(world.reserves().into(), true);
        self.kills.show(score.kills.into(), false);
        self.bottles.show(score.bottles.into(), true);
        let task = self.task(world.mission());
        self.task.set(&task);
        self.task.label().set_visible(scene.is_running());
    }

    /// How long until the boss comes. Then only the boss counts.
    fn draw_goal(&mut self, world: &World) {
        let chief = world.chief().map(|chief| chief.rank);
        let text = if chief == Some(Rank::Boss) {
            self.medal.tr("goal.boss")
        } else {
            GString::from(clock(world.time_left().ceil()).as_str())
        };
        self.clock.set(&text);
        let text = self.medal.tr("goal.until");
        self.goal.set(&text);
        // The health bar of a giant needs the place.
        self.goal.label().set_visible(chief.is_none());
    }

    /// Nobody has to do it, but it pays.
    fn task(&self, mission: &Mission) -> GString {
        let root = &self.medal;
        let waiting = mission.sites().find_map(|site| match site.stage {
            Stage::Staying(left) => Some(("task.stay", left)),
            Stage::Fuse(left) => Some(("task.fuse", left)),
            Stage::Open | Stage::Done => None,
        });
        if let Some((key, left)) = waiting {
            return fill(&root.tr(key), "n", &whole_seconds(left));
        }
        if mission.is_done() {
            return root.tr("task.done");
        }
        let task = root.tr(&format!("task.{}", mission.objective.id));
        let all = mission.sites().count();
        let done = mission.sites().filter(|site| site.stage == Stage::Done);
        let task = fill(&root.tr("task.extra"), "task", &task.to_string());
        if all > 1 {
            GString::from(format!("{task} {}/{all}", done.count()).as_str())
        } else {
            task
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn the_clock_shows_minutes_and_seconds() {
        for (seconds, wanted) in [
            (0.0, "0:00"),
            (9.9, "0:09"),
            (60.0, "1:00"),
            (754.6, "12:34"),
        ] {
            assert_eq!(clock(seconds), wanted);
        }
    }
}
