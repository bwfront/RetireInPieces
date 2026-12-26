//! A bar that shows how far something is, and how much of it is new.

use godot::classes::{Control, Panel};
use godot::prelude::*;

use super::theme;

pub(crate) struct Meter {
    size: Vector2,
    fill: Gd<Panel>,
    gain: Gd<Panel>,
}

impl Meter {
    pub(crate) fn new(parent: &mut Gd<Control>, area: Rect2, color: Color) -> Self {
        let round = |color| theme::surface(color, 7);
        let mut back = theme::panel(&round(theme::OLD_PAPER)).upcast::<Control>();
        theme::place(parent, &back, area);
        let own = Rect2::new(Vector2::ZERO, area.size);
        let gain = theme::panel(&round(theme::GOLD));
        theme::place(&mut back, &gain, own);
        let fill = theme::panel(&round(color));
        theme::place(&mut back, &fill, own);
        let mut frame = round(theme::OLD_PAPER);
        frame.set_draw_center(false);
        frame.set_border_width_all(3);
        theme::place(&mut back, &theme::panel(&frame), own);
        let mut meter = Self {
            size: area.size,
            fill,
            gain,
        };
        meter.set(0.0, 0.0);
        meter
    }

    /// Shares from 0 to 1: what was there before, and what is there now.
    pub(crate) fn set(&mut self, before: f32, now: f32) {
        for (panel, share) in [(&mut self.fill, before), (&mut self.gain, now)] {
            let share = share.clamp(0.0, 1.0);
            panel.set_visible(share > 0.0);
            // Round ends need a little room.
            let width = (self.size.x * share).max(12.0);
            panel.set_size(Vector2::new(width, self.size.y));
        }
    }
}
