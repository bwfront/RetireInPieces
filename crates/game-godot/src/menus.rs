//! All menus: one [`Screen`] at a time, and the way back.
//!
//! # How to add a screen
//!
//! 1. Write a module in `menus/` with a struct that holds a [`Sheet`](crate::ui::sheet::Sheet)
//!    and the widgets on its page. `shop.rs` shows a grid with prices and a paper about the
//!    selected thing, `settings.rs` a list with values, `question.rs` the smallest possible screen.
//! 2. Implement [`Screen`] for it. `update` gets what the player does ([`Nav`]) and what the
//!    screen may read and change ([`Desk`]), and says where to go next ([`Step`]). Set
//!    [`Desk::cue`] for the sound, and answer `nav.back` with [`Step::Back`].
//! 3. Add a variant to [`Page`] and an arm to [`open`].
//! 4. Let another screen return [`Step::Open`] with it, usually the retirement home: add an entry
//!    to `ENTRIES` in `home.rs`, which has room for seven of them.
//!
//! Screens are built new whenever the player comes back to them, so they never show old numbers.
//! Everything that touches the running game is a [`Command`] and happens in `game.rs`.
//!
//! Texts with buttons in them go into an [`IconText`], and
//! [`hint`] writes the line at the bottom.

mod care;
mod file;
mod home;
mod orders;
mod pause;
mod personnel;
mod question;
mod report;
mod settings;
mod shop;
mod start;
mod tiles;
mod title;

use game_data::Balance;
use game_sim::Run;
use godot::classes::Control;
use godot::prelude::*;

pub(crate) use self::pause::Reason;
pub(crate) use self::question::Question;
pub(crate) use self::report::RunResult;
use crate::device::Device;
use crate::options::Options;
use crate::progress::Progress;
use crate::ui::nav::Nav;
use crate::ui::text::IconText;
use crate::ui::theme;

/// The player at this computer.
const LOCAL: usize = 0;

/// Every screen there is.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Page {
    /// The main menu: play, settings, quit.
    Title,
    /// Everything between two runs.
    Home,
    /// What the coffee fund can buy.
    Shop,
    Settings,
    /// Where to go, under which circumstances, and on which care level.
    Start,
    Pause(Reason),
    Question(Question),
    /// What the last run has brought: [`Desk::result`].
    Report,
    /// Characters (0), the weapon locker (1), and the gravestone (2).
    Personnel(usize),
    /// The perks.
    Care,
    Orders,
    /// The rank and the records.
    File,
}

/// What a menu wants from the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    /// Goes where the player was last, or wants to go now.
    StartRun,
    /// Back to the run after a break.
    Continue,
    /// Ends the run, wherever the team is.
    GiveUp,
    /// Back to the retirement home after a run.
    ToHome,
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
    /// Bottles change hands.
    Buy,
    /// Something is counted or written down.
    Count,
    /// Something good has happened.
    Reward,
    /// Something very good has happened.
    Fanfare,
}

/// What screens may look at and change.
pub(crate) struct Desk<'a> {
    pub(crate) root: &'a Gd<Node3D>,
    pub(crate) balance: &'a Balance,
    /// The current run, if there is one.
    pub(crate) run: Option<&'a Run>,
    /// What the last run has brought.
    pub(crate) result: Option<&'a RunResult>,
    pub(crate) progress: &'a mut Progress,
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
        Page::Home => Box::new(home::Home::new(desk, cursor)),
        Page::Shop => Box::new(shop::Shop::new(desk, cursor)),
        Page::Settings => Box::new(settings::Settings::new(desk, cursor)),
        Page::Start => Box::new(start::Start::new(desk)),
        Page::Pause(reason) => Box::new(pause::Pause::new(desk, reason, cursor)),
        Page::Question(question) => Box::new(question::Ask::new(desk, question)),
        Page::Report => match desk.result {
            Some(result) => Box::new(report::Report::new(desk, result, cursor)),
            None => Box::new(title::Title::new(desk, 0)),
        },
        Page::Personnel(tab) => {
            // A fresh screen has no cursor yet.
            let cursor = if cursor == 0 { tab } else { cursor };
            Box::new(personnel::Personnel::new(desk, cursor))
        }
        Page::Care => Box::new(care::Care::new(desk, cursor)),
        Page::Orders => Box::new(orders::Orders::new(desk, cursor)),
        Page::File => Box::new(file::File::new(desk)),
    }
}

/// How much of a goal is reached, from 0 to 1.
fn share(count: u32, goal: u32) -> f32 {
    let share = f64::from(count.min(goal)) / f64::from(goal.max(1));
    #[expect(clippy::cast_possible_truncation, reason = "between 0 and 1")]
    let share = share as f32;
    share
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

    /// Shows the last of these screens. The ones before it are the way back.
    pub(crate) fn start(&mut self, path: &[Page], desk: &Desk<'_>) {
        self.path = path.iter().map(|page| (*page, 0)).collect();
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
