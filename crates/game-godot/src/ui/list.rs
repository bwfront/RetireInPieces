//! Entries below each other, like the boxes to tick on a form.

use godot::classes::{Control, Label, Panel, StyleBoxFlat};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use super::many;
use super::nav::{Nav, cycle};
use super::theme::{self, Font};

/// What stands on the right side of an entry.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    /// One of several choices.
    Choice(GString),
    /// A share from 0 to 1, and how it is written.
    Share(f32, GString),
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) text: GString,
    pub(crate) value: Option<Value>,
}

/// What the player did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Act {
    Moved,
    Chose(usize),
    /// Another value, one step to the left (-1) or right (1).
    Changed(usize, i8),
    /// Clicked into the bar of a share.
    Set(usize, f32),
}

/// How an entry looks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    pub(crate) height: f32,
    pub(crate) size: i32,
    /// Where values begin, as a share of the width.
    pub(crate) split: f32,
}

pub(crate) const BIG: Style = Style {
    height: 62.0,
    size: 38,
    split: 1.0,
};
pub(crate) const SMALL: Style = Style {
    height: 54.0,
    size: 27,
    split: 0.52,
};

struct Dial {
    text: Gd<Label>,
    /// The bar and its frame, for shares.
    bar: Option<(Gd<Panel>, Gd<Panel>)>,
    arrows: [Gd<Label>; 2],
}

struct Row {
    back: Gd<Panel>,
    look: Gd<StyleBoxFlat>,
    tick: Gd<Label>,
    text: Gd<Label>,
    dial: Option<Dial>,
}

pub(crate) struct List {
    rows: Vec<Row>,
    selected: usize,
    age: f32,
}

const BAR: f32 = 16.0;

/// The part of a row with the value.
fn dial(row: &mut Gd<Control>, value: &Value, style: Style, width: f32) -> Dial {
    let left = width * style.split;
    let room = width - left;
    let line = |text: &str, align| {
        let mut label = theme::label(Font::Text, style.size, theme::INK);
        label.set_vertical_alignment(VerticalAlignment::CENTER);
        label.set_horizontal_alignment(align);
        label.set_text(text);
        label
    };
    let arrows = ["‹", "›"].map(|text| {
        let mut arrow = line(text, HorizontalAlignment::CENTER);
        theme::write_in(&mut arrow, Font::Slab);
        arrow.add_theme_font_size_override("font_size", style.size * 2);
        arrow
    });
    let [previous, next] = &arrows;
    let full = style.height - 6.0;
    theme::place(row, previous, theme::rect(left, -15.0, 44.0, full));
    theme::place(row, next, theme::rect(width - 48.0, -15.0, 44.0, full));
    let (text, bar) = match value {
        Value::Choice(_) => {
            let text = line("", HorizontalAlignment::CENTER);
            let area = theme::rect(left + 44.0, 0.0, room - 92.0, full);
            theme::place(row, &text, area);
            (text, None)
        }
        Value::Share(..) => {
            let text = line("", HorizontalAlignment::RIGHT);
            theme::place(row, &text, theme::rect(width - 148.0, 0.0, 96.0, full));
            let area = theme::rect(left + 48.0, (full - BAR) * 0.5, room - 204.0, BAR);
            let mut frame = theme::surface(theme::OLD_PAPER, 8);
            frame.set_border_width_all(3);
            let frame = theme::panel(&frame);
            let bar = theme::panel(&theme::surface(theme::ORANGE, 8));
            theme::place(row, &bar, area);
            theme::place(row, &frame, area);
            row.move_child(&bar, frame.get_index());
            (text, Some((bar, frame)))
        }
    };
    Dial { text, bar, arrows }
}

impl List {
    /// `area` is the upper left corner and the width; the height follows from the entries.
    pub(crate) fn new(
        page: &mut Gd<Control>,
        area: Rect2,
        entries: &[Entry],
        style: Style,
        selected: usize,
    ) -> Self {
        let width = area.size.x;
        let rows = entries.iter().enumerate().map(|(index, entry)| {
            let look = theme::surface(theme::PAPER, 6);
            let back = theme::panel(&look);
            let mut row = back.clone().upcast::<Control>();
            let top = many(index).mul_add(style.height, area.position.y);
            let full = style.height - 6.0;
            theme::place(page, &back, theme::rect(area.position.x, top, width, full));
            let side = full * 0.56;
            let mut frame = theme::surface(theme::PAPER, 3);
            frame.set_border_width_all(4);
            let square = theme::rect(16.0, (full - side) * 0.5, side, side);
            theme::place(&mut row, &theme::panel(&frame), square);
            let mut tick = theme::label(Font::Slab, style.size, theme::RED);
            theme::center(&mut tick);
            tick.set_text("X");
            let around = square.grow(12.0);
            theme::place(&mut row, &tick, around);
            tick.set_pivot_offset(around.size * 0.5);
            tick.set_rotation_degrees(9.0);
            let kind = if style.split < 1.0 {
                Font::Text
            } else {
                Font::Slab
            };
            let mut text = theme::label(kind, style.size, theme::INK);
            text.set_vertical_alignment(VerticalAlignment::CENTER);
            text.set_text(&entry.text);
            let start = side + 34.0;
            let room = width.mul_add(style.split, -start);
            theme::place(&mut row, &text, theme::rect(start, 0.0, room, full));
            let dial = entry.value.as_ref().map(|value| {
                let mut dial = dial(&mut row, value, style, width);
                dial.show(value);
                dial
            });
            Row {
                back,
                look,
                tick,
                text,
                dial,
            }
        });
        let rows: Vec<_> = rows.collect();
        let selected = selected.min(rows.len().saturating_sub(1));
        let mut list = Self {
            rows,
            selected,
            age: 0.0,
        };
        list.draw();
        list
    }

    pub(crate) const fn selected(&self) -> usize {
        self.selected
    }

    pub(crate) fn set_value(&mut self, index: usize, value: &Value) {
        let row = self.rows.get_mut(index);
        if let Some(dial) = row.and_then(|row| row.dial.as_mut()) {
            dial.show(value);
        }
    }

    pub(crate) fn update(&mut self, nav: &Nav) -> Option<Act> {
        self.age += nav.seconds;
        let before = self.selected;
        self.selected = cycle(self.selected, nav.y, self.rows.len());
        let pointed = self
            .rows
            .iter()
            .position(|row| row.back.get_global_rect().contains_point(nav.mouse));
        if let Some(index) = pointed.filter(|_| nav.mouse_moved || nav.click) {
            self.selected = index;
        }
        self.draw();
        let row = self.rows.get(self.selected)?;
        if let Some(dial) = &row.dial {
            if nav.click && pointed.is_some() {
                return dial.clicked(self.selected, nav.mouse);
            }
            if nav.x != 0 {
                return Some(Act::Changed(self.selected, nav.x));
            }
        }
        if nav.confirm || (nav.click && pointed.is_some()) {
            return Some(Act::Chose(self.selected));
        }
        (before != self.selected).then_some(Act::Moved)
    }

    fn draw(&mut self) {
        let pulse = (self.age * 5.0).sin().mul_add(0.06, 0.94);
        for (index, row) in self.rows.iter_mut().enumerate() {
            let chosen = index == self.selected;
            row.look.set_bg_color(if chosen {
                Color {
                    a: pulse,
                    ..theme::GOLD
                }
            } else {
                Color {
                    a: 0.0,
                    ..theme::PAPER
                }
            });
            row.tick.set_visible(chosen);
            let shade = if chosen { 1.0 } else { 0.82 };
            row.text
                .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, shade));
            if let Some(dial) = &mut row.dial {
                for arrow in &mut dial.arrows {
                    arrow.set_visible(chosen);
                }
            }
        }
    }
}

impl Dial {
    fn show(&mut self, value: &Value) {
        match value {
            Value::Choice(text) => self.text.set_text(text),
            Value::Share(share, text) => {
                self.text.set_text(text);
                if let Some((bar, frame)) = &mut self.bar {
                    let full = frame.get_size();
                    let width = (full.x * share.clamp(0.0, 1.0)).max(BAR);
                    bar.set_size(Vector2::new(width, full.y));
                    bar.set_visible(*share > 0.0);
                }
            }
        }
    }

    fn clicked(&self, index: usize, mouse: Vector2) -> Option<Act> {
        if let Some((_, frame)) = &self.bar {
            let area = frame.get_global_rect();
            if area.grow(14.0).contains_point(mouse) {
                let share = (mouse.x - area.position.x) / area.size.x;
                return Some(Act::Set(index, share.clamp(0.0, 1.0)));
            }
        }
        let [previous, next] = &self.arrows;
        let hits = |arrow: &Gd<Label>| arrow.get_global_rect().grow(8.0).contains_point(mouse);
        if hits(previous) {
            Some(Act::Changed(index, -1))
        } else if hits(next) || self.text.get_global_rect().contains_point(mouse) {
            Some(Act::Changed(index, 1))
        } else {
            None
        }
    }
}
