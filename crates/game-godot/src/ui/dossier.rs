//! The paper with everything about the selected thing, and what can be done with it.
//!
//! The screen paints it: [`Dossier::clear`] hands over an empty sheet.

use godot::classes::Control;
use godot::prelude::*;

use super::action::Action;
use super::nav::Nav;
use super::theme;
use crate::device::Device;

const EDGE: f32 = 28.0;
const BUTTON: f32 = 62.0;

pub(crate) struct Dossier {
    paper: Gd<Control>,
    sheet: Gd<Control>,
    /// For the confirm button, and for the one next to it.
    actions: [Action; 2],
    texts: [Option<GString>; 2],
}

impl Dossier {
    pub(crate) fn new(page: &mut Gd<Control>, area: Rect2) -> Self {
        let paper = theme::panel(&theme::paper());
        theme::place(page, &paper, area);
        let mut paper = paper.upcast::<Control>();
        let sheet = Control::new_alloc();
        theme::place(&mut paper, &sheet, Rect2::new(Vector2::ZERO, area.size));
        let width = EDGE.mul_add(-2.0, area.size.x);
        let mut button = |from_below: f32| {
            let top = from_below.mul_add(-BUTTON - 10.0, area.size.y) - 14.0;
            Action::new(&mut paper, theme::rect(EDGE, top, width, BUTTON))
        };
        let actions = [button(1.0), button(2.0)];
        Self {
            paper,
            sheet,
            actions,
            texts: [None, None],
        }
    }

    /// Throws away everything on the paper and returns the empty sheet.
    pub(crate) fn clear(&mut self) -> Gd<Control> {
        self.sheet.queue_free();
        let area = Rect2::new(Vector2::ZERO, self.paper.get_size());
        let sheet = Control::new_alloc();
        theme::place(&mut self.paper, &sheet, area);
        self.paper.move_child(&sheet, 0);
        self.sheet = sheet;
        self.sheet.clone()
    }

    /// Something on the paper has just become better.
    pub(crate) fn bounce(&mut self) {
        theme::bounce(&mut self.paper);
    }

    /// What the confirm button does, and the one next to it. `None` hides the button.
    pub(crate) fn offer(&mut self, confirm: Option<GString>, extra: Option<GString>) {
        self.texts = [confirm, extra];
    }

    /// Whether the player wants the first and the second thing.
    pub(crate) fn update(&mut self, nav: &Nav, device: Device) -> (bool, bool) {
        let [first, second] = &mut self.actions;
        let [confirm, extra] = &self.texts;
        first.set(confirm.as_ref(), device);
        second.set(extra.as_ref(), device);
        (
            first.clicked(nav) || nav.confirm,
            second.clicked(nav) || nav.extra,
        )
    }
}
