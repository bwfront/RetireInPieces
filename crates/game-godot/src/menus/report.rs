//! What is left of a run: a form in triplicate.

use game_sim::Ending;
use godot::classes::Control;
use godot::global::HorizontalAlignment;
use godot::prelude::*;

use super::{Command, Desk, RunResult, Screen, Step, hint};
use crate::texts::grouped;
use crate::ui::many;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

/// The stamp comes down after a moment.
const STAMP_SECONDS: f32 = 0.7;

pub(crate) struct Report {
    sheet: Sheet,
    hint: IconText,
    stamp: Gd<Control>,
    age: f32,
}

impl Report {
    pub(crate) fn new(desk: &Desk<'_>, result: &RunResult) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.6, Vector2::new(0.0, 90.0));
        let page = &mut sheet.page;
        let paper = theme::panel(&theme::paper());
        theme::place(page, &paper, theme::rect(500.0, 90.0, 920.0, 880.0));
        let mut paper = paper.upcast::<Control>();
        let (title, text, verdict, color) = match result.ending {
            Ending::Finished => (
                root.tr("report.finished"),
                root.tr("report.finished.text"),
                root.tr("report.finished.stamp"),
                theme::GREEN,
            ),
            Ending::WentHome => (
                root.tr("report.went_home"),
                root.tr("report.went_home.text"),
                root.tr("report.went_home.stamp"),
                theme::GREEN,
            ),
            Ending::Lost => (
                root.tr("report.lost"),
                root.tr("report.lost.text"),
                root.tr("report.lost.stamp"),
                theme::RED,
            ),
            Ending::Deserted => (
                root.tr("report.deserted"),
                root.tr("report.deserted.text"),
                root.tr("report.deserted.stamp"),
                theme::RED,
            ),
        };
        let mut line = |kind, size, color, text: &GString, area: Rect2| {
            let mut label = theme::label(kind, size, color);
            label.set_text(text);
            theme::place(&mut paper, &label, area);
            label
        };
        let area = theme::rect(56.0, 34.0, 700.0, 28.0);
        let form = root.tr("report.form");
        line(Font::Typewriter, 20, theme::FADED_INK, &form, area);
        let area = theme::rect(56.0, 64.0, 808.0, 76.0);
        line(Font::Slab, 46, theme::RED, &title, area);
        let area = theme::rect(56.0, 152.0, 808.0, 110.0);
        line(Font::Text, 30, theme::INK, &text, area);

        let separator = root.tr("number.thousands_separator").to_string();
        let number = |amount: u64| GString::from(grouped(amount, &separator).as_str());
        let score = result.score;
        let euros = number(score.pension_saved).to_string();
        let rows = [
            (root.tr("report.trips"), number(u64::from(result.trips))),
            (root.tr("report.kills"), number(u64::from(score.kills))),
            (root.tr("report.deaths"), number(u64::from(score.deaths))),
            (
                root.tr("report.saved"),
                crate::texts::fill(&root.tr("hud.euros"), "amount", &euros),
            ),
            (root.tr("report.bottles"), number(u64::from(score.bottles))),
            (
                root.tr("report.fund"),
                number(u64::from(desk.progress.profile().bottles)),
            ),
        ];
        for (index, (name, amount)) in rows.iter().enumerate() {
            let top = many(index).mul_add(66.0, 290.0);
            let area = theme::rect(56.0, top, 560.0, 40.0);
            line(Font::Text, 30, theme::INK, name, area);
            let area = theme::rect(516.0, top, 348.0, 40.0);
            let mut amount = line(Font::Typewriter, 34, theme::INK, amount, area);
            amount.set_horizontal_alignment(HorizontalAlignment::RIGHT);
        }
        for index in 0..rows.len() {
            theme::rule(&mut paper, 56.0, many(index).mul_add(66.0, 340.0), 808.0);
        }
        let area = theme::rect(380.0, 722.0, 480.0, 120.0);
        let mut stamp = theme::stamp(&mut paper, &verdict, 46, color, area);
        stamp.set_visible(false);
        let hint = hint(page);
        Self {
            sheet,
            hint,
            stamp,
            age: 0.0,
        }
    }
}

impl Screen for Report {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_report"), desk.device);
        self.age += nav.seconds;
        if self.age > STAMP_SECONDS && !self.stamp.is_visible() {
            self.stamp.set_visible(true);
            theme::slam(&mut self.stamp);
            desk.cue = Some(super::Cue::Accept);
        }
        // Whoever still dashes when the report appears must not skip it.
        let read = self.age > STAMP_SECONDS;
        if read && (nav.confirm || nav.back || nav.click) {
            return Step::Go(Command::ToTitle);
        }
        Step::Stay
    }
}
