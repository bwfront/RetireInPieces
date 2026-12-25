//! The row of care levels, from harmless green to angry red.

use godot::classes::{Control, Panel, StyleBoxFlat};
use godot::prelude::*;

use crate::ui::many;
use crate::ui::nav::Nav;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const PIP: Vector2 = Vector2::new(92.0, 58.0);
const GAP: f32 = 14.0;

pub(super) struct Dial {
    pips: Vec<(Gd<Panel>, Gd<StyleBoxFlat>)>,
    open: usize,
    level: usize,
}

pub(super) fn heat(level: usize, count: usize) -> Color {
    let share = many(level) / many(count.saturating_sub(1)).max(1.0);
    Color::from_hsv(f64::from((1.0 - share) * 0.31), 0.78, 0.92)
}

impl Dial {
    /// `count` care levels, of which the first `open` ones can be picked. Whoever goes has finished
    /// the first `stamped` ones already.
    pub(super) fn new(
        page: &mut Gd<Control>,
        top: f32,
        (count, open, stamped): (usize, usize, usize),
        level: usize,
    ) -> Self {
        let width = many(count).mul_add(PIP.x + GAP, -GAP);
        let first = (super::PAGE_WIDTH - width) * 0.5;
        let pips = (0..count).map(|index| {
            let frame = theme::surface(theme::INK, 8);
            let panel = theme::panel(&frame);
            let left = many(index).mul_add(PIP.x + GAP, first);
            theme::place(page, &panel, Rect2::new(Vector2::new(left, top), PIP));
            let mut inside = panel.clone().upcast::<Control>();
            let area = Rect2::new(Vector2::ZERO, PIP);
            if index < open {
                Words::line(&mut inside, (Font::Slab, 30, theme::PAPER), area)
                    .centered()
                    .outlined(8)
                    .with(&GString::from((index + 1).to_string().as_str()));
            } else {
                theme::image(&mut inside, "sign_lock", area.grow(-9.0));
            }
            if index < stamped {
                let area = theme::rect(PIP.x - 30.0, -16.0, 40.0, 40.0);
                theme::image(&mut inside, "sign_record", area);
            }
            (panel, frame)
        });
        Self {
            pips: pips.collect(),
            open,
            level: level.min(open.saturating_sub(1)),
        }
    }

    /// Counted from 0.
    pub(super) const fn level(&self) -> usize {
        self.level
    }

    /// Whether the mouse has clicked a level.
    pub(super) fn update(&mut self, nav: &Nav, steps: i8, active: bool) -> bool {
        let last = self.open.saturating_sub(1);
        match steps {
            0 => {}
            1.. => self.level = (self.level + 1).min(last),
            _ => self.level = self.level.saturating_sub(1),
        }
        let count = self.pips.len();
        let mut clicked = false;
        for (index, (panel, frame)) in self.pips.iter_mut().enumerate() {
            let open = index < self.open;
            let area = panel.get_global_rect().grow(6.0);
            if nav.click && open && area.contains_point(nav.mouse) {
                self.level = index;
                clicked = true;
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
            frame.set_border_width_all(if chosen { 7 } else { 3 });
            frame.set_border_color(match (chosen, active) {
                (true, true) => theme::GOLD,
                (true, false) => theme::PAPER,
                _ => theme::INK,
            });
        }
        clicked
    }
}
