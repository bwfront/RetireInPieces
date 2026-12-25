//! What is left of a run: a form in triplicate, and everything it has brought.
//!
//! The report fills itself in, one thing after the other. A press finishes that at once, but nothing
//! is ever left out: certificates wait until somebody has read them.

mod certificate;
mod payslip;

use game_sim::{Earnings, Ending, Past, Profile, Ware};
use godot::classes::Control;
use godot::prelude::*;

use self::certificate::{Certificate, certificates};
use self::payslip::Payslip;
use super::{Command, Cue, Desk, LOCAL, Page, Screen, Step, hint};
use crate::names::heir;
use crate::texts::{fill, number};
use crate::ui::header::Header;
use crate::ui::list::{Act, Entry, List, Style};
use crate::ui::many;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const FORM: Rect2 = Rect2::new(Vector2::new(96.0, 172.0), Vector2::new(640.0, 804.0));
/// Four of them have to fit below the payslip.
const CHOICES: Style = Style {
    height: 51.0,
    size: 32,
    split: 1.0,
};
const SLIP: Rect2 = Rect2::new(Vector2::new(772.0, 172.0), Vector2::new(1052.0, 804.0));
const WIDTH: f32 = FORM.size.x - 72.0;
/// The lines of the form appear at this pace, and then the stamp hits it.
const LINE_SECONDS: f32 = 0.16;
/// Whoever still dashes when the report appears must not skip it.
const READY_SECONDS: f32 = 0.5;
/// How many of the dead are named.
const NAMED: u32 = 3;

/// The result of a run.
#[derive(Clone, Debug)]
pub(crate) struct RunResult {
    pub(crate) past: Past,
    pub(crate) earnings: Earnings,
    /// The player before the run.
    pub(crate) before: Profile,
}

pub(crate) struct Report {
    sheet: Sheet,
    header: Header,
    lines: Vec<Gd<Control>>,
    stamp: Gd<Control>,
    payslip: Payslip,
    /// What is still to come, the next one last.
    certificates: Vec<Certificate>,
    shown: Option<Certificate>,
    list: List,
    choices: Vec<Step>,
    hint: IconText,
    age: f32,
    /// Lines that are visible, and whether the stamp has hit.
    written: usize,
    stamped: bool,
}

impl RunResult {
    /// Heirs that the player at this computer has used up.
    fn deaths(&self) -> u32 {
        self.past.deeds.get(LOCAL).map_or(0, |own| own.tally.deaths)
    }

    /// Whole seconds of the run.
    fn seconds(&self) -> u32 {
        let time = std::time::Duration::try_from_secs_f32(self.past.seconds);
        let seconds = time.map_or(0, |time| time.as_secs());
        u32::try_from(seconds).unwrap_or(u32::MAX)
    }
}

/// "Suburb, level 3"
fn place(desk: &Desk<'_>, result: &RunResult) -> GString {
    let past = &result.past;
    let name = desk.root.tr(&format!("district.{}", past.district));
    let text = desk.root.tr("report.where");
    let text = fill(&text, "name", &name.to_string());
    fill(&text, "n", &(past.level + 1).to_string())
}

/// Title, text, and stamp.
fn verdict(root: &Gd<Node3D>, ending: Ending) -> (GString, GString, GString, Color) {
    match ending {
        Ending::Finished => (
            root.tr("report.finished"),
            root.tr("report.finished.text"),
            root.tr("report.finished.stamp"),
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
    }
}

/// Who will be missed, at least by the tax office.
fn obituary(root: &Gd<Node3D>, result: &RunResult) -> GString {
    let deaths = result.deaths();
    if deaths == 0 {
        return root.tr("report.nobody_died");
    }
    let own = result.past.deeds.get(LOCAL);
    let who = own.map_or("", |own| own.character.as_str());
    let dead = (0..deaths.min(NAMED)).map(|index| heir(who, index));
    let names = dead.collect::<Vec<_>>().join(", ");
    let more = deaths.saturating_sub(NAMED);
    if more == 0 {
        return fill(&root.tr("report.mourning"), "names", &names);
    }
    let key = "report.mourning_more";
    let text = root.tr_n(key, key, i32::try_from(more).unwrap_or(i32::MAX));
    let text = fill(&text, "names", &names);
    fill(&text, "n", &number(root, u64::from(more)).to_string())
}

/// The form on the left. Returns its lines and the stamp, all of them still invisible.
fn form(
    page: &mut Gd<Control>,
    desk: &Desk<'_>,
    result: &RunResult,
) -> (Vec<Gd<Control>>, Gd<Control>) {
    let root = desk.root;
    let mut paper = theme::panel(&theme::paper());
    theme::place(page, &paper, FORM);
    paper.set_rotation_degrees(-0.5);
    let mut paper = paper.upcast::<Control>();
    let area = theme::rect(36.0, 18.0, WIDTH, 30.0);
    Words::line(&mut paper, (Font::Typewriter, 21, theme::FADED_INK), area)
        .with(&root.tr("report.form"));
    let count = |amount: u32| number(root, u64::from(amount));
    let score = result.past.score;
    let place = place(desk, result);
    let euros = number(root, score.pension_saved).to_string();
    let rows = [
        (root.tr("report.place"), place),
        (
            root.tr("report.time"),
            GString::from(super::file::clock(result.seconds()).as_str()),
        ),
        (root.tr("report.team_level"), count(result.past.team_level)),
        (root.tr("report.kills"), count(score.kills)),
        (root.tr("report.deaths"), count(score.deaths)),
        (
            root.tr("report.saved"),
            fill(&root.tr("hud.euros"), "amount", &euros),
        ),
    ];
    let mut lines = Vec::new();
    let mut hidden = |mut line: Gd<Control>| {
        line.set_visible(false);
        lines.push(line);
    };
    for (index, (name, amount)) in rows.iter().enumerate() {
        let top = many(index).mul_add(54.0, 58.0);
        let mut line = Control::new_alloc();
        theme::place(&mut paper, &line, theme::rect(36.0, top, WIDTH, 52.0));
        let area = theme::rect(0.0, 0.0, 290.0, 48.0);
        Words::line(&mut line, (Font::Text, 28, theme::INK), area).with(name);
        let area = theme::rect(296.0, 0.0, WIDTH - 296.0, 48.0);
        Words::line(&mut line, (Font::Typewriter, 30, theme::INK), area)
            .right()
            .with(amount);
        theme::rule(&mut line, 0.0, 48.0, WIDTH);
        hidden(line);
    }
    let mut line = Control::new_alloc();
    theme::place(&mut paper, &line, theme::rect(36.0, 388.0, WIDTH, 240.0));
    theme::image(&mut line, "sign_grave", theme::rect(0.0, 6.0, 90.0, 90.0));
    let area = theme::rect(108.0, 0.0, WIDTH - 108.0, 110.0);
    Words::new(&mut line, (Font::Text, 26, theme::INK), area)
        .level()
        .with(&obituary(root, result));
    let grave = result.before.grave_text(desk.balance);
    if let Some(id) = grave.filter(|_| result.deaths() > 0) {
        let words = root.tr(&format!("epitaph.{id}")).to_string();
        let text = fill(&root.tr("prize.epitaph"), "text", &words);
        let area = theme::rect(0.0, 118.0, WIDTH, 84.0);
        Words::new(&mut line, (Font::Typewriter, 25, theme::FADED_INK), area)
            .centered()
            .with(&text);
    }
    hidden(line);
    let (_, _, verdict, color) = verdict(root, result.past.ending);
    let area = theme::rect(76.0, 628.0, 488.0, 126.0);
    let mut stamp = theme::stamp(&mut paper, &verdict, 52, color, area);
    stamp.set_visible(false);
    (lines, stamp)
}

/// Where something for sale can be bought.
const fn counter(ware: Ware) -> Page {
    match ware {
        Ware::Character => Page::Personnel(0),
        Ware::Weapon => Page::Personnel(1),
        Ware::Perk => Page::Care,
        Ware::Upgrade => Page::Shop,
        Ware::Gadget => Page::Personnel(2),
        Ware::District => Page::Start,
    }
}

/// What to do next: the texts and where they lead.
fn choices(desk: &Desk<'_>) -> (Vec<Entry>, Vec<Step>) {
    let root = desk.root;
    let profile = desk.progress.profile();
    let mut all = vec![(root.tr("report.again"), Step::Go(Command::StartRun))];
    if let Some(article) = profile.temptation(desk.balance) {
        let kind = match article.ware {
            Ware::Character => "character",
            Ware::Weapon => "weapon",
            Ware::Perk => "perk",
            Ware::Upgrade => "upgrade",
            Ware::Gadget => "gadget",
            Ware::District => "district",
        };
        let name = root.tr(&format!("{kind}.{}", article.id)).to_string();
        let missing = article.price.saturating_sub(profile.bottles);
        let text = if missing == 0 {
            root.tr("report.affordable")
        } else {
            let missing = number(root, u64::from(missing)).to_string();
            fill(&root.tr("report.save_up"), "n", &missing)
        };
        let text = fill(&text, "name", &name);
        all.push((text, Step::Open(counter(article.ware))));
    }
    all.push((root.tr("report.elsewhere"), Step::Open(Page::Start)));
    all.push((root.tr("report.home"), Step::Go(Command::ToTitle)));
    let entry = |text| Entry { text, value: None };
    let (texts, steps): (Vec<_>, Vec<_>) = all.into_iter().unzip();
    (texts.into_iter().map(entry).collect(), steps)
}

impl Report {
    /// `cursor` is 0 for a fresh report. It is higher when somebody comes back from the shop, and
    /// then they have seen everything already.
    pub(crate) fn new(desk: &Desk<'_>, result: &RunResult, cursor: usize) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.66, Vector2::new(0.0, 90.0));
        let (title, text, ..) = verdict(root, result.past.ending);
        let fresh = cursor == 0;
        let bottles = if fresh {
            result.before.bottles
        } else {
            desk.progress.profile().bottles
        };
        let header = Header::new(&mut sheet, &title, &text, bottles);
        let page = &mut sheet.page;
        let (lines, stamp) = form(page, desk, result);
        let mut paper = theme::panel(&theme::paper());
        theme::place(page, &paper, SLIP);
        paper.set_rotation_degrees(0.3);
        let mut paper = paper.upcast::<Control>();
        let payslip = Payslip::new(&mut paper, desk, result);
        let (entries, choices) = choices(desk);
        let area = theme::rect(30.0, 594.0, SLIP.size.x - 60.0, 0.0);
        let selected = cursor.saturating_sub(1);
        let list = List::new(&mut paper, area, &entries, CHOICES, selected);
        let hint = hint(page);
        let mut certificates = if fresh {
            certificates(desk, result)
        } else {
            Vec::new()
        };
        certificates.reverse();
        let mut report = Self {
            sheet,
            header,
            lines,
            stamp,
            payslip,
            certificates,
            shown: None,
            list,
            choices,
            hint,
            age: 0.0,
            written: 0,
            stamped: false,
        };
        if !fresh {
            report.write(desk, true);
        }
        report
    }

    /// Whether everything on both papers is filled in.
    const fn is_written(&self) -> bool {
        self.stamped && self.payslip.is_done()
    }

    /// Fills in the papers as far as the time has come, or completely.
    fn write(&mut self, desk: &Desk<'_>, all: bool) -> Option<Cue> {
        let mut cue = None;
        for (index, line) in self.lines.iter_mut().enumerate().skip(self.written) {
            if all || self.age > many(index).mul_add(LINE_SECONDS, 0.25) {
                line.set_visible(true);
                self.written = index + 1;
                cue = Some(Cue::Count);
            }
        }
        let time = many(self.lines.len()).mul_add(LINE_SECONDS, 0.45);
        if !self.stamped && (all || self.age > time) {
            self.stamped = true;
            self.stamp.set_visible(true);
            if !all {
                theme::slam(&mut self.stamp);
            }
            cue = Some(Cue::Accept);
        }
        let paid = self.payslip.write(desk, self.age - time - 0.35, all);
        if let Some(bottles) = self.payslip.paid() {
            self.header.pay(bottles);
        }
        paid.or(cue)
    }
}

impl Screen for Report {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.age += nav.seconds;
        self.header.update(nav.seconds);
        let pressed = nav.confirm || nav.back || nav.click;
        let writing = !self.is_written();
        let reading = self.shown.is_some() || !self.certificates.is_empty();
        let hint = if writing || reading {
            desk.root.tr("menu.controls_report")
        } else {
            desk.root.tr("menu.controls_first")
        };
        self.hint.set(&hint, desk.device);
        if writing {
            let all = pressed && self.age > READY_SECONDS;
            desk.cue = self.write(desk, all);
            return Step::Stay;
        }
        if let Some(shown) = &mut self.shown {
            shown.update(nav);
            if pressed && shown.is_read() {
                self.shown = None;
                desk.cue = Some(Cue::Accept);
            }
            return Step::Stay;
        }
        if let Some(mut next) = self.certificates.pop() {
            next.show(&mut self.sheet.page, desk);
            self.shown = Some(next);
            desk.cue = Some(Cue::Fanfare);
            return Step::Stay;
        }
        match self.list.update(nav) {
            Some(Act::Chose(index)) => self.choices.get(index).copied().unwrap_or(Step::Stay),
            Some(_) => {
                desk.cue = Some(Cue::Move);
                Step::Stay
            }
            None if nav.back => Step::Go(Command::ToTitle),
            None => Step::Stay,
        }
    }

    fn cursor(&self) -> usize {
        self.list.selected() + 1
    }
}
