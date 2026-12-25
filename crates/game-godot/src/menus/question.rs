//! "Are you sure?"

use godot::classes::Control;
use godot::prelude::*;

use super::{Command, Cue, Desk, Screen, Step, hint};
use crate::ui::list::{Act, BIG, Entry, List};
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Question {
    /// Leave in the middle of a trip.
    GiveUp,
    /// Quit in the middle of a trip.
    Quit,
}

pub(crate) struct Ask {
    sheet: Sheet,
    question: Question,
    list: List,
    hint: IconText,
}

impl Ask {
    pub(crate) fn new(desk: &Desk<'_>, question: Question) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.62, Vector2::new(0.0, 60.0));
        let page = &mut sheet.page;
        let paper = theme::panel(&theme::paper());
        theme::place(page, &paper, theme::rect(560.0, 260.0, 800.0, 500.0));
        let mut paper = paper.upcast::<Control>();
        let title = match question {
            Question::GiveUp => root.tr("question.give_up"),
            Question::Quit => root.tr("question.quit"),
        };
        let share = desk.balance.run.lost_percent.to_string();
        let text = root.tr("question.give_up.text");
        let text = crate::texts::fill(&text, "n", &share);
        for (kind, size, color, text, top, height) in [
            (Font::Slab, 44, theme::RED, &title, 34.0, 110.0),
            (Font::Text, 30, theme::INK, &text, 160.0, 160.0),
        ] {
            let mut label = theme::label(kind, size, color);
            theme::center(&mut label);
            label.set_text(text);
            theme::place(&mut paper, &label, theme::rect(50.0, top, 700.0, height));
        }
        theme::rule(&mut paper, 50.0, 152.0, 700.0);
        // The harmless answer is selected first.
        let entries = [root.tr("question.stay"), root.tr("question.go")];
        let entries = entries.map(|text| Entry { text, value: None });
        let area = theme::rect(50.0, 344.0, 700.0, 0.0);
        let list = List::new(&mut paper, area, &entries, BIG, 0);
        let hint = hint(page);
        Self {
            sheet,
            question,
            list,
            hint,
        }
    }
}

impl Screen for Ask {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls"), desk.device);
        if nav.back {
            return Step::Back;
        }
        match self.list.update(nav) {
            Some(Act::Chose(0)) => Step::Back,
            Some(Act::Chose(_)) => Step::Go(match self.question {
                Question::GiveUp => Command::GiveUp,
                Question::Quit => Command::Quit,
            }),
            Some(_) => {
                desk.cue = Some(Cue::Move);
                Step::Stay
            }
            None => Step::Stay,
        }
    }
}
