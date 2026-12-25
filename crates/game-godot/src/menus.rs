//! All menus: one [`Screen`] at a time, and the way back.
//!
//! # How to add a screen
//!
//! 1. Write a module in `menus/` with a struct that holds a [`Sheet`](crate::ui::sheet::Sheet)
//!    and the widgets on its page. `shop.rs` shows a grid with tabs, prices, and a 3D model,
//!    `settings.rs` a list with values, `question.rs` the smallest possible screen.
//! 2. Implement [`Screen`] for it. `update` gets what the player does ([`Nav`]) and what the
//!    screen may read and change ([`Desk`]), and says where to go next ([`Step`]). Set
//!    [`Desk::cue`] for the sound, and answer `nav.back` with [`Step::Back`].
//! 3. Add a variant to [`Page`] and an arm to [`open`].
//! 4. Let another screen return [`Step::Open`] with it, usually the main menu: add an entry to
//!    `ENTRIES` in `title.rs`, which has room for nine of them.
//!
//! Screens are built new whenever the player comes back to them, so they never show old numbers.
//! Everything that touches the running game is a [`Command`] and happens in `game.rs`.
//!
//! Texts with buttons in them go into an [`IconText`](crate::ui::text::IconText), and
//! [`hint`] writes the line at the bottom.

mod pause;
mod question;
mod report;
mod settings;
mod shop;
mod title;
mod trip;

use game_data::Balance;
use game_sim::{Ending, Run, Score, Vote};
use godot::classes::Control;
use godot::prelude::*;

pub(crate) use self::pause::Reason;
pub(crate) use self::question::Question;
pub(crate) use self::trip::level_name;
use crate::device::Device;
use crate::options::Options;
use crate::settings::Save;
use crate::ui::nav::Nav;
use crate::ui::text::IconText;
use crate::ui::theme;

/// The result of a run.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RunResult {
    pub(crate) ending: Ending,
    pub(crate) score: Score,
    pub(crate) trips: u8,
}

/// Every screen there is.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Page {
    /// The main menu.
    Title,
    /// What the coffee fund can buy.
    Shop,
    Settings,
    /// Where to go next.
    Trip,
    Pause(Reason),
    Question(Question),
    Report(RunResult),
}

/// What a menu wants from the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    StartRun,
    Vote(Vote),
    /// Back to the trip after a break.
    Continue,
    /// Ends the run, wherever the team is.
    GiveUp,
    ToTitle,
    /// Leaves the game. A run that is still going ends like with [`Command::GiveUp`].
    Quit,
}

/// Where to go after a frame.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Step {
    Stay,
    Back,
    Open(Page),
    Go(Command),
}

/// What a menu sounds like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cue {
    Move,
    Accept,
    Back,
    Refuse,
}

/// What screens may look at and change.
pub(crate) struct Desk<'a> {
    pub(crate) root: &'a Gd<Node3D>,
    pub(crate) balance: &'a Balance,
    /// The current run, if there is one.
    pub(crate) run: Option<&'a Run>,
    pub(crate) save: &'a mut Save,
    /// Changes take effect in the same frame and are saved.
    pub(crate) options: &'a mut Options,
    /// The device whose buttons are shown.
    pub(crate) device: Device,
    /// Pensioners who have died in the background since the main menu appeared.
    pub(crate) used_up: u32,
    /// The sound of this frame.
    pub(crate) cue: Option<Cue>,
}

pub(crate) trait Screen {
    /// Called once per frame.
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step;

    /// What is selected, so that it is selected again when the player comes back.
    fn cursor(&self) -> usize {
        0
    }
}

/// Builds a screen. `cursor` is what was selected last time.
fn open(page: Page, cursor: usize, desk: &Desk<'_>) -> Box<dyn Screen> {
    match page {
        Page::Title => Box::new(title::Title::new(desk, cursor)),
        Page::Shop => Box::new(shop::Shop::new(desk)),
        Page::Settings => Box::new(settings::Settings::new(desk, cursor)),
        Page::Trip => Box::new(trip::Trip::new(desk, cursor)),
        Page::Pause(reason) => Box::new(pause::Pause::new(desk, reason, cursor)),
        Page::Question(question) => Box::new(question::Ask::new(desk, question)),
        Page::Report(result) => Box::new(report::Report::new(desk, &result)),
    }
}

/// The line at the bottom that explains the buttons.
pub(crate) fn hint(page: &mut Gd<Control>) -> IconText {
    let area = theme::rect(60.0, 1008.0, 1800.0, 56.0);
    let mut hint = IconText::new(page, 27, theme::PAPER, area);
    theme::outline_rich(hint.label(), 7);
    hint
}

/// The menus from the first one to the current one.
#[derive(Default)]
pub(crate) struct Menus {
    path: Vec<(Page, usize)>,
    screen: Option<Box<dyn Screen>>,
}

impl Menus {
    pub(crate) const fn is_open(&self) -> bool {
        self.screen.is_some()
    }

    /// Shows a screen with nothing to go back to.
    pub(crate) fn start(&mut self, page: Page, desk: &Desk<'_>) {
        self.path = vec![(page, 0)];
        self.reopen(desk);
    }

    pub(crate) fn close(&mut self) {
        self.path.clear();
        self.screen = None;
    }

    /// Builds the current screen again, for example in another language.
    pub(crate) fn reopen(&mut self, desk: &Desk<'_>) {
        let last = self.path.last();
        // The old screen fades out while the new one appears.
        self.screen = last.map(|(page, cursor)| open(*page, *cursor, desk));
    }

    /// Remembers what is selected.
    fn remember(&mut self) {
        let cursor = self.screen.as_ref().map_or(0, |screen| screen.cursor());
        if let Some((_, last)) = self.path.last_mut() {
            *last = cursor;
        }
    }

    /// The language has changed.
    pub(crate) fn translate(&mut self, desk: &Desk<'_>) {
        self.remember();
        self.reopen(desk);
    }

    pub(crate) fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Option<Command> {
        let step = self.screen.as_mut()?.update(desk, nav);
        match step {
            Step::Stay => {}
            Step::Back => {
                desk.cue = Some(Cue::Back);
                // The first screen has to say itself what lies behind it.
                if self.path.len() > 1 {
                    self.path.pop();
                    self.reopen(desk);
                }
            }
            Step::Open(page) => {
                desk.cue = Some(Cue::Accept);
                self.remember();
                self.path.push((page, 0));
                self.reopen(desk);
            }
            Step::Go(command) => {
                desk.cue = desk.cue.or(Some(Cue::Accept));
                return Some(command);
            }
        }
        None
    }
}
