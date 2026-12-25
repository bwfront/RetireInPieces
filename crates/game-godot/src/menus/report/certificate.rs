//! Something the ministry is proud of, in large. It waits until somebody has read it.

use game_sim::Source;
use godot::classes::Control;
use godot::prelude::*;

use super::super::{Desk, LOCAL};
use super::RunResult;
use crate::texts::fill;
use crate::ui::goods::{self, Prize};
use crate::ui::many;
use crate::ui::nav::Nav;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const PAPER: Rect2 = Rect2::new(Vector2::new(480.0, 130.0), Vector2::new(960.0, 800.0));
/// Whoever is still skipping the numbers must not skip this.
const READ_SECONDS: f32 = 0.7;

pub(super) struct Certificate {
    /// What has happened, and its name.
    title: GString,
    name: GString,
    text: GString,
    prizes: Vec<Prize>,
    veil: Option<Gd<Control>>,
    age: f32,
}

/// Everything worth a piece of paper: ranks, a new care level, and assignments that unlock more than
/// bottles.
pub(super) fn certificates(desk: &Desk<'_>, result: &RunResult) -> Vec<Certificate> {
    let root = desk.root;
    let earnings = &result.earnings;
    let new = |title: GString, name: GString, text: GString, prizes| Certificate {
        title,
        name,
        text,
        prizes,
        veil: None,
        age: 0.0,
    };
    let mut all = Vec::new();
    for award in &earnings.awards {
        let prizes = Prize::given(desk.balance, award);
        match &award.source {
            Source::Rank { id, number } => all.push(new(
                fill(&root.tr("report.promoted"), "n", &number.to_string()),
                root.tr(&format!("rank.{id}")),
                root.tr("report.promoted.text"),
                prizes,
            )),
            Source::Assignment { id, .. } => {
                if prizes
                    .iter()
                    .any(|prize| !matches!(prize, Prize::Bottles(_)))
                {
                    all.push(new(
                        root.tr("report.assignment"),
                        root.tr(&format!("assignment.{id}")),
                        root.tr("report.assignment.text"),
                        prizes,
                    ));
                }
            }
        }
    }
    if let Some(level) = earnings.opened_level {
        let care = desk.balance.run.care_levels.get(level.saturating_sub(1));
        let name = care.map(|care| root.tr(&format!("level.{}", care.id)));
        all.push(new(
            root.tr("report.level"),
            name.unwrap_or_default(),
            root.tr("report.level.text"),
            vec![Prize::Level(level)],
        ));
    } else if let Some(level) = earnings.stamp {
        let who = result.past.deeds.get(LOCAL);
        let who = who.map_or_else(String::new, |own| own.character.clone());
        all.push(new(
            fill(&root.tr("report.stamp"), "n", &level.to_string()),
            root.tr(&format!("character.{who}")),
            root.tr("report.stamp.text"),
            vec![Prize::Thing("character", who)],
        ));
    }
    all
}

impl Certificate {
    pub(super) fn show(&mut self, page: &mut Gd<Control>, desk: &Desk<'_>) {
        let mut veil = Control::new_alloc();
        // Wider than the page, for wide windows.
        let everywhere = theme::rect(-1000.0, -1000.0, 3920.0, 3080.0);
        theme::place(page, &veil, Rect2::default());
        let dark = theme::surface(
            Color {
                a: 0.72,
                ..theme::DUSK
            },
            0,
        );
        theme::place(&mut veil, &theme::panel(&dark), everywhere);
        let mut look = theme::paper();
        look.set_border_width_all(12);
        look.set_border_color(theme::GOLD);
        let paper = theme::panel(&look);
        theme::place(&mut veil, &paper, PAPER);
        let mut paper = paper.upcast::<Control>();
        paper.set_pivot_offset(PAPER.size * 0.5);
        paper.set_rotation_degrees(-1.0);
        let width = PAPER.size.x - 120.0;
        for (font, size, color, text, top, height) in [
            (
                Font::Typewriter,
                32,
                theme::FADED_INK,
                &self.title,
                40.0,
                48.0,
            ),
            (Font::Slab, 60, theme::RED, &self.name, 92.0, 96.0),
            (Font::Text, 28, theme::INK, &self.text, 192.0, 76.0),
        ] {
            let area = theme::rect(60.0, top, width, height);
            Words::new(&mut paper, (font, size, color), area)
                .centered()
                .with(text);
        }
        theme::rule(&mut paper, 60.0, 284.0, width);
        let step = width / many(self.prizes.len().max(1));
        for (index, prize) in self.prizes.iter().enumerate() {
            let left = many(index).mul_add(step, 60.0);
            let side = step.min(330.0);
            let picture = theme::rect((step - side).mul_add(0.5, left), 304.0, side, 330.0);
            prize.picture(&mut paper, picture);
            // Things from a shelf also say what they are good for.
            let name = if let Prize::Thing(_, id) = prize {
                let area = theme::rect(left + 8.0, 694.0, step - 16.0, 84.0);
                Words::new(&mut paper, (Font::Text, 24, theme::INK), area)
                    .centered()
                    .with(&goods::effect(desk.root, desk.balance, id));
                48.0
            } else {
                110.0
            };
            let area = theme::rect(left + 8.0, 642.0, step - 16.0, name);
            Words::new(&mut paper, (Font::Slab, 32, theme::INK), area)
                .centered()
                .with(&prize.text(desk.root));
        }
        theme::slam(&mut paper);
        self.veil = Some(veil);
        self.age = 0.0;
    }

    pub(super) fn is_read(&self) -> bool {
        self.age > READ_SECONDS
    }

    pub(super) fn update(&mut self, nav: &Nav) {
        self.age += nav.seconds;
    }
}

impl Drop for Certificate {
    fn drop(&mut self) {
        if let Some(mut veil) = self.veil.take()
            && veil.is_instance_valid()
        {
            veil.queue_free();
        }
    }
}
