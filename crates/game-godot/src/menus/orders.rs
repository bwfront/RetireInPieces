//! Assignments of the ministry: what the player works on, and what they get for it.

use game_data::Assignment;
use game_sim::{Source, Topic};
use godot::classes::Control;
use godot::prelude::*;

use super::{Cue, Desk, LOCAL, Screen, Step, hint, share};
use crate::texts::{number, task};
use crate::ui::action::Action;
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

const CARDS: Rect2 = Rect2::new(Vector2::new(96.0, 180.0), Vector2::new(1080.0, 680.0));
const CARD: Vector2 = Vector2::new(1080.0, 216.0);
const PRIZES: f32 = 300.0;
const SWAP: Rect2 = Rect2::new(Vector2::new(96.0, 894.0), Vector2::new(1080.0, 66.0));
const PAPER: Rect2 = Rect2::new(Vector2::new(1220.0, 172.0), Vector2::new(604.0, 804.0));

/// An assignment and how far it is.
struct Order<'a> {
    assignment: &'a Assignment,
    /// The current step, or the last one when everything is done.
    step: usize,
    goal: u32,
    before: u32,
    /// With everything from the current run.
    count: u32,
    done: bool,
}

/// The open assignments and then the long-term ones. During a run, they include what has happened
/// so far.
fn orders<'a>(desk: &Desk<'a>) -> Vec<Order<'a>> {
    let profile = desk.progress.profile();
    let balance = desk.balance;
    let run = desk.run.map(|run| profile.so_far(balance, run, LOCAL));
    let advances = run.unwrap_or_default();
    let orders = profile.orders(balance).into_iter();
    let orders = orders.map(|(assignment, standing)| {
        let advance = advances.iter().find(|item| item.id == assignment.id);
        let last = assignment.steps.len().saturating_sub(1);
        let step = standing.steps.min(last);
        Order {
            assignment,
            step,
            goal: assignment.steps.get(step).map_or(1, |step| step.goal),
            before: standing.count,
            count: advance.map_or(standing.count, |advance| advance.after),
            done: standing.steps > last,
        }
    });
    orders.collect()
}

impl Order<'_> {
    fn title(&self, root: &Gd<Node3D>) -> GString {
        root.tr(&format!("assignment.{}", self.assignment.id))
    }

    /// "120 / 300"
    fn progress(&self, root: &Gd<Node3D>) -> GString {
        let number = |amount: u32| number(root, u64::from(amount));
        let count = if self.done {
            self.count
        } else {
            self.count.min(self.goal)
        };
        GString::from(format!("{} / {}", number(count), number(self.goal)).as_str())
    }

    fn meter(&self, parent: &mut Gd<Control>, area: Rect2) {
        let shares = (share(self.before, self.goal), share(self.count, self.goal));
        Meter::new(parent, area, theme::ORANGE).set(shares.0, shares.1);
    }
}

/// A large card with everything about an open assignment.
fn card(cell: &mut Gd<Control>, desk: &Desk<'_>, order: &Order<'_>) -> Color {
    let root = desk.root;
    let left = 30.0;
    let width = CARD.x - PRIZES - left - 30.0;
    let area = theme::rect(left, 12.0, width, 50.0);
    Words::line(cell, (Font::Slab, 34, theme::RED), area).with(&order.title(root));
    let area = theme::rect(left, 64.0, width, 74.0);
    let text = task(root, order.assignment, order.step);
    Words::new(cell, (Font::Text, 28, theme::INK), area).with(&text);
    order.meter(cell, theme::rect(left, 152.0, width - 220.0, 36.0));
    let area = theme::rect(left + width - 210.0, 148.0, 210.0, 44.0);
    Words::line(cell, (Font::Typewriter, 28, theme::INK), area)
        .right()
        .with(&order.progress(root));
    let source = Source::Assignment {
        id: order.assignment.id.clone(),
        step: order.step,
    };
    let mut prizes = Prize::promised(desk.balance, &source);
    prizes.truncate(2);
    let line = theme::panel(&theme::surface(theme::FADED_INK, 0));
    let start = CARD.x - PRIZES;
    theme::place(cell, &line, theme::rect(start, 18.0, 2.0, CARD.y - 36.0));
    let high = (CARD.y - 24.0) / many(prizes.len().max(1));
    for (index, prize) in prizes.iter().enumerate() {
        let top = many(index).mul_add(high, 12.0);
        let side = (high - 8.0).min(120.0);
        let middle = high.mul_add(0.5, top);
        let area = theme::rect(start + 14.0, side.mul_add(-0.5, middle), side, side);
        prize.picture(cell, area);
        let left = start + side + 24.0;
        let area = theme::rect(left, top, CARD.x - left - 14.0, high);
        Words::new(cell, (Font::Slab, 25, theme::INK), area)
            .level()
            .with(&prize.text(root));
    }
    theme::PAPER
}

/// The long-term ones, small and below each other.
fn career(page: &mut Gd<Control>, desk: &Desk<'_>, orders: &[Order<'_>]) {
    let root = desk.root;
    let paper = theme::panel(&theme::paper());
    theme::place(page, &paper, PAPER);
    let mut paper = paper.upcast::<Control>();
    let area = theme::rect(30.0, 14.0, PAPER.size.x - 60.0, 48.0);
    Words::line(&mut paper, (Font::Slab, 32, theme::RED), area).with(&root.tr("orders.career"));
    let high = ((PAPER.size.y - 78.0) / many(orders.len().max(1))).min(120.0);
    for (index, order) in orders.iter().enumerate() {
        let top = many(index).mul_add(high, 70.0);
        theme::rule(&mut paper, 30.0, top - 4.0, PAPER.size.x - 60.0);
        let area = theme::rect(30.0, top, 390.0, 32.0);
        Words::line(&mut paper, (Font::Text, 25, theme::INK), area).with(&order.title(root));
        let area = theme::rect(30.0, top + 32.0, 390.0, 26.0);
        Words::line(&mut paper, (Font::Text, 20, theme::FADED_INK), area).with(&task(
            root,
            order.assignment,
            order.step,
        ));
        order.meter(&mut paper, theme::rect(30.0, top + 63.0, 390.0, 15.0));
        let steps = order.assignment.steps.len();
        for step in 0..steps {
            let reached = step < order.step || order.done;
            let color = if reached {
                theme::GOLD
            } else {
                theme::OLD_PAPER
            };
            let mut look = theme::surface(color, 12);
            look.set_border_width_all(3);
            let left = many(steps - step).mul_add(-26.0, PAPER.size.x - 26.0);
            let area = theme::rect(left, top + 6.0, 21.0, 21.0);
            theme::place(&mut paper, &theme::panel(&look), area);
        }
        let area = theme::rect(424.0, top + 32.0, PAPER.size.x - 454.0, 50.0);
        let source = Source::Assignment {
            id: order.assignment.id.clone(),
            step: order.step,
        };
        let prize = Prize::promised(desk.balance, &source);
        let text = if order.done {
            root.tr("orders.done")
        } else {
            let prize = prize.first().map(|prize| prize.text(root));
            prize.unwrap_or_default()
        };
        Words::line(&mut paper, (Font::Typewriter, 21, theme::INK), area)
            .right()
            .with(&text);
    }
}

/// A slip of paper with the open assignments, for the pause and the way to the next town.
pub(super) fn slip(page: &mut Gd<Control>, desk: &Desk<'_>, area: Rect2, with_titles: bool) {
    let root = desk.root;
    let mut paper = theme::panel(&theme::paper());
    theme::place(page, &paper, area);
    paper.set_rotation_degrees(-1.0);
    let mut paper = paper.upcast::<Control>();
    let width = area.size.x - 44.0;
    let head = theme::rect(22.0, 8.0, width, 38.0);
    Words::line(&mut paper, (Font::Slab, 24, theme::RED), head).with(&root.tr("orders.title"));
    let mut orders = orders(desk);
    orders.retain(|order| !order.assignment.long_term);
    let high = (area.size.y - 56.0) / many(orders.len().max(1));
    for (index, order) in orders.iter().enumerate() {
        let top = many(index).mul_add(high, 48.0);
        theme::rule(&mut paper, 22.0, top - 1.0, width);
        let name = if with_titles { 34.0 } else { 0.0 };
        if with_titles {
            let area = theme::rect(22.0, top + 4.0, width, name);
            Words::line(&mut paper, (Font::Slab, 24, theme::INK), area).with(&order.title(root));
        }
        let area = theme::rect(22.0, top + name + 3.0, width, high - name - 34.0);
        Words::new(&mut paper, (Font::Text, 23, theme::INK), area)
            .level()
            .with(&task(root, order.assignment, order.step));
        if order.count >= order.goal {
            let area = theme::rect(width - 160.0, top + high - 44.0, 170.0, 38.0);
            theme::stamp(&mut paper, &root.tr("orders.done"), 20, theme::GREEN, area);
        } else {
            let area = theme::rect(width - 158.0, top + high - 34.0, 180.0, 28.0);
            Words::line(&mut paper, (Font::Typewriter, 21, theme::INK), area)
                .right()
                .with(&order.progress(root));
        }
        order.meter(
            &mut paper,
            theme::rect(22.0, top + high - 28.0, width - 190.0, 16.0),
        );
    }
}

pub(crate) struct Orders {
    sheet: Sheet,
    header: Header,
    grid: Grid,
    swap: Action,
    /// Explains why there is nothing to swap.
    note: Words,
    hint: IconText,
    /// Whether there is an assignment that still counts as unseen.
    unseen: bool,
}

impl Orders {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.7, Vector2::new(0.0, 70.0));
        let header = Header::new(
            &mut sheet,
            &root.tr("orders.title"),
            &root.tr("orders.text"),
            desk.progress.profile().bottles,
        );
        let page = &mut sheet.page;
        let layout = Layout {
            area: CARDS,
            cell: CARD,
            gap: 16.0,
        };
        let mut grid = Grid::new(page, layout);
        grid.select(cursor);
        let mut long = orders(desk);
        long.retain(|order| order.assignment.long_term);
        career(page, desk, &long);
        let swap = Action::new(page, SWAP);
        let note = Words::new(page, (Font::Text, 27, theme::PAPER), SWAP)
            .centered()
            .outlined(8);
        let hint = hint(page);
        let mut orders = Self {
            sheet,
            header,
            grid,
            swap,
            note,
            hint,
            unseen: true,
        };
        orders.fill(desk);
        orders
    }

    fn fill(&mut self, desk: &Desk<'_>) {
        let mut open = orders(desk);
        open.retain(|order| !order.assignment.long_term);
        let news = desk
            .progress
            .profile()
            .news(desk.balance, Topic::Assignments);
        self.grid.fill(open.len(), |cell, index| {
            open.get(index).map_or(theme::PAPER, |order| {
                let color = card(cell, desk, order);
                if news.contains(&order.assignment.id) {
                    theme::badge(cell, Vector2::new(CARD.x - 22.0, 20.0), 50.0);
                }
                color
            })
        });
        let root = desk.root;
        self.note.set(&if open.is_empty() {
            root.tr("orders.none")
        } else if desk.progress.profile().swapped {
            root.tr("orders.swapped")
        } else {
            GString::new()
        });
    }

    /// Hands the selected assignment back for another one.
    fn swap(&mut self, desk: &mut Desk<'_>) -> Option<()> {
        let id = desk.progress.profile().active.get(self.grid.selected());
        let id = id?.clone();
        let balance = desk.balance;
        let done = desk
            .progress
            .change(|profile| profile.postpone(balance, &id));
        self.unseen |= done.is_ok();
        done.ok()
    }
}

impl Screen for Orders {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_orders"), desk.device);
        self.header.update(nav.seconds);
        if nav.back {
            return Step::Back;
        }
        if std::mem::take(&mut self.unseen) {
            let balance = desk.balance;
            desk.progress
                .change(|profile| profile.look_at(balance, Topic::Assignments));
        }
        let profile = desk.progress.profile();
        let possible = !profile.swapped && !profile.active.is_empty();
        let text = possible.then(|| desk.root.tr("orders.swap"));
        self.swap.set(text.as_ref(), desk.device);
        let clicked = self.swap.clicked(nav);
        match self.grid.update(nav) {
            Some(Act::Moved) => desk.cue = Some(Cue::Move),
            // Clicking a card only selects it.
            Some(Act::Chose) if nav.click => desk.cue = Some(Cue::Move),
            Some(Act::Chose) => {
                desk.cue = Some(self.swap(desk).map_or(Cue::Refuse, |()| Cue::Accept));
                self.fill(desk);
            }
            None if clicked || nav.extra => {
                desk.cue = Some(self.swap(desk).map_or(Cue::Refuse, |()| Cue::Accept));
                self.fill(desk);
            }
            None => {}
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.grid.selected()
    }
}
