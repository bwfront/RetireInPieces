//! The break. Pensioners have a right to it.

use godot::classes::Control;
use godot::prelude::*;

use super::{Command, Cue, Desk, Page, Question, Screen, Step, hint};
use crate::ui::list::{Act, BIG, Entry, List};
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

/// Why the game stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Asked,
    /// The controller is not connected anymore.
    Controller,
    /// Another window is in front.
    Distracted,
}

pub(crate) struct Pause {
    sheet: Sheet,
    list: List,
    hint: IconText,
    /// Whether the team is on a trip, and not between two of them.
    underway: bool,
}

impl Pause {
    pub(crate) fn new(desk: &Desk<'_>, reason: Reason, cursor: usize) -> Self {
        let root = desk.root;
        let underway = desk.run.is_some_and(|run| run.world().is_some());
        let mut sheet = Sheet::new(root, 0.55, Vector2::new(0.0, -70.0));
        let page = &mut sheet.page;
        let paper = theme::panel(&theme::paper());
        theme::place(page, &paper, theme::rect(620.0, 230.0, 680.0, 560.0));
        let mut paper = paper.upcast::<Control>();
        let mut number = theme::label(Font::Typewriter, 20, theme::FADED_INK);
        number.set_text(&root.tr("pause.form"));
        theme::place(&mut paper, &number, theme::rect(34.0, 22.0, 420.0, 26.0));
        let mut title = theme::label(Font::Slab, 60, theme::RED);
        title.set_text(&root.tr("pause.title"));
        theme::place(&mut paper, &title, theme::rect(34.0, 50.0, 620.0, 84.0));
        let mut text = theme::label(Font::Text, 27, theme::INK);
        text.set_text(&match reason {
            Reason::Asked => root.tr("pause.text"),
            Reason::Controller => root.tr("pause.controller"),
            Reason::Distracted => root.tr("pause.distracted"),
        });
        theme::place(&mut paper, &text, theme::rect(34.0, 146.0, 612.0, 90.0));
        theme::rule(&mut paper, 34.0, 140.0, 612.0);
        let leave = if underway {
            root.tr("pause.leave")
        } else {
            root.tr("pause.go_home")
        };
        let entries = [
            root.tr("pause.continue"),
            root.tr("menu.settings"),
            leave,
            root.tr("pause.quit"),
        ];
        let entries = entries.map(|text| Entry { text, value: None });
        let area = theme::rect(26.0, 268.0, 628.0, 0.0);
        let list = List::new(&mut paper, area, &entries, BIG, cursor);
        // What is still worth doing before somebody goes home.
        let slip = theme::rect(1346.0, 250.0, 500.0, 480.0);
        super::orders::slip(page, desk, slip, true);
        let hint = hint(page);
        Self {
            sheet,
            list,
            hint,
            underway,
        }
    }

    /// Back to the trip, or to the choice of the next one.
    const fn resume(&self) -> Step {
        if self.underway {
            Step::Go(Command::Continue)
        } else {
            Step::Back
        }
    }
}

impl Screen for Pause {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls"), desk.device);
        if nav.back || nav.pause {
            desk.cue = Some(Cue::Back);
            return self.resume();
        }
        match self.list.update(nav) {
            Some(Act::Chose(0)) => self.resume(),
            Some(Act::Chose(1)) => Step::Open(Page::Settings),
            // Between trips, going home costs nothing, so nobody has to ask.
            Some(Act::Chose(2)) if self.underway => Step::Open(Page::Question(Question::GiveUp)),
            Some(Act::Chose(2)) => Step::Go(Command::GiveUp),
            Some(Act::Chose(_)) if self.underway => Step::Open(Page::Question(Question::Quit)),
            Some(Act::Chose(_)) => Step::Go(Command::Quit),
            Some(_) => {
                desk.cue = Some(Cue::Move);
                Step::Stay
            }
            None => Step::Stay,
        }
    }

    fn cursor(&self) -> usize {
        self.list.selected()
    }
}
