//! What a button does with the selected thing. Can be clicked as well.

use godot::classes::{Control, Panel, StyleBoxFlat};
use godot::prelude::*;

use super::nav::Nav;
use super::text::IconText;
use super::theme;
use crate::device::Device;

pub(crate) struct Action {
    panel: Gd<Panel>,
    look: Gd<StyleBoxFlat>,
    text: IconText,
}

impl Action {
    pub(crate) fn new(parent: &mut Gd<Control>, area: Rect2) -> Self {
        let mut look = theme::surface(theme::GOLD, 10);
        look.set_border_width_all(4);
        let panel = theme::panel(&look);
        theme::place(parent, &panel, area);
        let mut inside = panel.clone().upcast::<Control>();
        let room = Rect2::new(Vector2::ZERO, area.size);
        let text = IconText::new(&mut inside, 30, theme::INK, room);
        Self { panel, look, text }
    }

    /// Shows what happens, with the button in braces, or hides everything without a text.
    pub(crate) fn set(&mut self, text: Option<&GString>, device: Device) {
        self.panel.set_visible(text.is_some());
        if let Some(text) = text {
            self.text.set(text, device);
        }
    }

    /// Whether the mouse has just clicked it. Call it once per frame.
    pub(crate) fn clicked(&mut self, nav: &Nav) -> bool {
        let shown = self.panel.is_visible_in_tree();
        let pointed = shown && self.panel.get_global_rect().contains_point(nav.mouse);
        self.look.set_bg_color(if pointed {
            theme::GOLD.lightened(0.35)
        } else {
            theme::GOLD
        });
        pointed && nav.click
    }
}
