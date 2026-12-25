//! Travel brochures next to each other, and a row of care levels above them.

use godot::classes::{Control, Label, Panel, StyleBoxFlat};
use godot::prelude::*;

use crate::ui::many;
use crate::ui::nav::{Nav, cycle};
use crate::ui::theme::{self, Font};

const CARD: Vector2 = Vector2::new(430.0, 540.0);
const GAP: f32 = 34.0;
const TOP: f32 = 398.0;
/// Titles with longer words are smaller, so that no word breaks.
const LONG_WORD: usize = 14;
/// One care level in the row above the cards.
const PIP: Vector2 = Vector2::new(78.0, 46.0);
const PIP_GAP: f32 = 12.0;
const PIP_TOP: f32 = 152.0;
const WIDTH: f32 = 1920.0;

/// What stands on a card, already translated.
pub(crate) struct Card {
    pub(crate) title: GString,
    /// The job there.
    pub(crate) task: GString,
    pub(crate) text: GString,
    /// What is special about it.
    pub(crate) stamp: Option<GString>,
}

struct Shown {
    panel: Gd<Panel>,
    text: Gd<Label>,
    frame: Gd<StyleBoxFlat>,
    tilt: f32,
    /// Follows the selection, from 0 to 1.
    lift: f32,
    place: Vector2,
}

/// A row of care levels above the cards.
struct Dial {
    pips: Vec<(Gd<Panel>, Gd<StyleBoxFlat>)>,
    title: Gd<Label>,
    text: Gd<Label>,
    open: usize,
    level: usize,
}

pub(crate) struct Cards {
    shown: Vec<Shown>,
    dial: Dial,
    selected: usize,
    age: f32,
}

/// What the player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Moved,
    Chose(usize),
}

fn card(page: &mut Gd<Control>, card: &Card, index: usize, place: Vector2) -> Shown {
    let mut frame = theme::paper();
    frame.set_border_color(theme::GOLD);
    let mut panel = theme::panel(&frame);
    panel.set_pivot_offset(CARD * 0.5);
    theme::place(page, &panel, Rect2::new(place, CARD));
    let mut inside = panel.clone().upcast::<Control>();
    let strip = theme::panel(&theme::surface(theme::ORANGE, 4));
    let area = theme::rect(16.0, 16.0, CARD.x - 32.0, 116.0);
    theme::place(&mut inside, &strip, area);
    let words = card.title.to_string();
    let longest = words
        .split([' ', '-'])
        .map(|word| word.chars().count())
        .max();
    let long = longest.unwrap_or(0) > LONG_WORD;
    let mut title = theme::label(Font::Slab, if long { 30 } else { 36 }, theme::PAPER);
    theme::center(&mut title);
    theme::outline(&mut title, 10);
    title.set_text(&card.title);
    theme::place(&mut inside, &title, area.grow(-6.0));
    let mut text = theme::label(Font::Text, 27, theme::INK);
    text.set_text(&card.text);
    let top = if card.task.is_empty() { 152.0 } else { 252.0 };
    let room = theme::rect(32.0, top, CARD.x - 64.0, CARD.y - top - 20.0);
    theme::place(&mut inside, &text, room);
    let mut task = theme::label(Font::Slab, 28, theme::RED);
    task.set_text(&card.task);
    let area = theme::rect(32.0, 146.0, CARD.x - 64.0, 86.0);
    theme::place(&mut inside, &task, area);
    if !card.task.is_empty() {
        theme::rule(&mut inside, 32.0, 240.0, CARD.x - 64.0);
    }
    if let Some(words) = &card.stamp {
        let area = theme::rect(CARD.x - 290.0, CARD.y - 84.0, 280.0, 62.0);
        theme::stamp(&mut inside, words, 26, theme::RED, area);
    }
    Shown {
        panel,
        text,
        frame,
        tilt: if index.is_multiple_of(2) { -1.2 } else { 0.9 },
        lift: 0.0,
        place,
    }
}

/// From harmless green to angry red.
fn heat(level: usize, count: usize) -> Color {
    let share = many(level) / many(count.saturating_sub(1)).max(1.0);
    Color::from_hsv(f64::from((1.0 - share) * 0.31), 0.78, 0.92)
}

impl Dial {
    fn new(page: &mut Gd<Control>, count: usize, open: usize, level: usize) -> Self {
        let mut line = |kind, size, top: f32, height: f32| {
            let mut label = theme::label(kind, size, theme::PAPER);
            theme::center(&mut label);
            theme::outline(&mut label, 10);
            theme::place(page, &label, theme::rect(160.0, top, WIDTH - 320.0, height));
            label
        };
        let title = line(Font::Slab, 40, 208.0, 60.0);
        let text = line(Font::Text, 28, 268.0, 84.0);
        let mut left = (WIDTH - many(count).mul_add(PIP.x + PIP_GAP, -PIP_GAP)) * 0.5;
        let pips = (0..count).map(|index| {
            let mut frame = theme::surface(theme::INK, 8);
            frame.set_border_color(theme::INK);
            let panel = theme::panel(&frame);
            theme::place(page, &panel, theme::rect(left, PIP_TOP, PIP.x, PIP.y));
            left += PIP.x + PIP_GAP;
            let mut number = theme::label(Font::Slab, 24, theme::PAPER);
            theme::center(&mut number);
            theme::outline(&mut number, 7);
            number.set_text(&(index + 1).to_string());
            let mut inside = panel.clone().upcast::<Control>();
            theme::place(&mut inside, &number, Rect2::new(Vector2::ZERO, PIP));
            (panel, frame)
        });
        Self {
            pips: pips.collect(),
            title,
            text,
            open,
            level: level.min(open.saturating_sub(1)),
        }
    }

    fn update(&mut self, nav: &Nav) {
        let last = self.open.saturating_sub(1);
        if nav.y < 0 {
            self.level = (self.level + 1).min(last);
        } else if nav.y > 0 {
            self.level = self.level.saturating_sub(1);
        }
        let count = self.pips.len();
        for (index, (panel, frame)) in self.pips.iter_mut().enumerate() {
            let open = index < self.open;
            let area = panel.get_global_rect().grow(6.0);
            if nav.click && open && area.contains_point(nav.mouse) {
                self.level = index;
            }
            let color = heat(index, count);
            frame.set_bg_color(if index <= self.level {
                color
            } else if open {
                color.darkened(0.55)
            } else {
                Color::from_rgb(0.3, 0.26, 0.29)
            });
            let chosen = index == self.level;
            frame.set_border_width_all(if chosen { 6 } else { 3 });
            frame.set_border_color(if chosen { theme::PAPER } else { theme::INK });
            let faded = if open { 1.0 } else { 0.55 };
            panel.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, faded));
        }
        self.title
            .set_modulate(heat(self.level, count).lightened(0.25));
    }
}

impl Cards {
    /// `count` care levels, of which the first `open` ones can be picked.
    pub(crate) fn new(
        page: &mut Gd<Control>,
        cards: &[Card],
        selected: usize,
        (count, open, level): (usize, usize, usize),
    ) -> Self {
        let width = many(cards.len()).mul_add(CARD.x + GAP, -GAP);
        let first = (WIDTH - width) * 0.5;
        let shown = cards.iter().enumerate().map(|(index, content)| {
            let left = many(index).mul_add(CARD.x + GAP, first);
            card(page, content, index, Vector2::new(left, TOP))
        });
        let mut cards = Self {
            shown: shown.collect(),
            dial: Dial::new(page, count, open, level),
            selected: selected.min(cards.len().saturating_sub(1)),
            age: 0.0,
        };
        cards.draw(1.0);
        cards
    }

    /// The care level, counted from 0.
    pub(crate) const fn level(&self) -> usize {
        self.dial.level
    }

    pub(crate) const fn selected(&self) -> usize {
        self.selected
    }

    pub(crate) fn describe_level(&mut self, title: &GString, text: &GString) {
        self.dial.title.set_text(title);
        self.dial.text.set_text(text);
    }

    pub(crate) fn set_text(&mut self, card: usize, text: &GString) {
        if let Some(card) = self.shown.get_mut(card) {
            card.text.set_text(text);
        }
    }

    pub(crate) fn update(&mut self, nav: &Nav) -> Option<Act> {
        self.age += nav.seconds;
        let before = (self.selected, self.level());
        self.selected = cycle(self.selected, nav.x, self.shown.len());
        let mut cards = self.shown.iter();
        let on = |card: &Shown| card.panel.get_global_rect().contains_point(nav.mouse);
        let pointed = cards.position(on);
        if let Some(index) = pointed.filter(|_| nav.mouse_moved || nav.click) {
            self.selected = index;
        }
        self.dial.update(nav);
        self.draw(crate::space::ease(16.0, nav.seconds));
        if nav.confirm || (nav.click && pointed.is_some()) {
            return Some(Act::Chose(self.selected));
        }
        (before != (self.selected, self.level())).then_some(Act::Moved)
    }

    /// The selected card comes closer and lies straight.
    fn draw(&mut self, share: f32) {
        let pulse = (self.age * 4.0).sin() * 0.006;
        for (index, card) in self.shown.iter_mut().enumerate() {
            let chosen = index == self.selected;
            let wanted = if chosen { 1.0 } else { 0.0 };
            card.lift = (wanted - card.lift).mul_add(share, card.lift);
            let size = card.lift.mul_add(0.09 + pulse, 0.94);
            card.panel.set_scale(Vector2::splat(size));
            let shift = Vector2::new(0.0, card.lift * -10.0);
            card.panel.set_position(card.place + shift);
            card.panel
                .set_rotation_degrees(card.tilt * (1.0 - card.lift));
            let resting = Color::from_rgb(0.74, 0.69, 0.68);
            card.panel
                .set_modulate(resting.lerp(Color::WHITE, f64::from(card.lift)));
            card.frame.set_border_width_all(if chosen { 9 } else { 0 });
            card.panel.set_z_index(i32::from(chosen));
        }
    }
}
