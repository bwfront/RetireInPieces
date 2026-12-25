//! A cell with something to buy, to choose, or to dream of.

use godot::classes::Control;
use godot::prelude::*;

use crate::device::Device;
use crate::texts::{fill, number};
use crate::ui::goods;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// Comes along on the next run.
    Chosen,
    /// Belongs to the player.
    Owned,
    /// Could belong to the player right now.
    Affordable,
    TooExpensive,
    /// Has to be earned first.
    Locked,
}

pub(super) struct Tile<'a> {
    pub(super) kind: &'a str,
    pub(super) id: &'a str,
    pub(super) title: GString,
    /// The price or the state in a few words. May contain signs in braces.
    pub(super) tag: GString,
    pub(super) look: Look,
    /// A strip in the color of a rarity.
    pub(super) strip: Option<Color>,
    pub(super) is_new: bool,
}

/// "350" and a bottle.
pub(super) fn price(root: &Gd<Node3D>, bottles: u32) -> GString {
    let bottles = number(root, u64::from(bottles)).to_string();
    fill(&root.tr("price.tag"), "n", &bottles)
}

/// How many bottles are still missing.
pub(super) fn missing(root: &Gd<Node3D>, bottles: u32) -> GString {
    let bottles = number(root, u64::from(bottles)).to_string();
    fill(&root.tr("price.missing"), "n", &bottles)
}

/// What the button does, with the price in it.
pub(super) fn buy(root: &Gd<Node3D>, key: &str, bottles: u32) -> GString {
    let bottles = number(root, u64::from(bottles)).to_string();
    fill(&root.tr(key), "n", &bottles)
}

impl Look {
    pub(super) const fn color(self) -> Color {
        match self {
            Self::Chosen => Color::from_rgb(1.0, 0.87, 0.5),
            Self::Owned => Color::from_rgb(0.85, 0.89, 0.74),
            Self::Affordable => theme::PAPER,
            Self::TooExpensive => Color::from_rgb(0.76, 0.71, 0.66),
            Self::Locked => Color::from_rgb(0.58, 0.53, 0.51),
        }
    }
}

impl Tile<'_> {
    /// Draws the picture, the name, and the tag into a cell, and returns the color of the cell.
    pub(super) fn paint(&self, cell: &mut Gd<Control>, size: Vector2) -> Color {
        const TAG: f32 = 34.0;
        const TITLE: f32 = 50.0;
        let high = size.y - TAG - TITLE - 10.0;
        let mut frame = Control::new_alloc();
        theme::place(cell, &frame, Rect2::new(Vector2::ZERO, size));
        let area = theme::rect(10.0, 6.0, size.x - 20.0, high);
        goods::picture(&mut frame, area, self.kind, self.id);
        if let Some(color) = self.strip {
            let strip = theme::panel(&theme::surface(color, 5));
            theme::place(cell, &strip, theme::rect(8.0, 5.0, size.x - 16.0, 9.0));
        }
        if self.look == Look::Locked {
            // Only the outline of what is to come.
            frame.set_modulate(Color::from_rgba(0.16, 0.12, 0.14, 0.72));
            let lock = high * 0.5;
            let place = Vector2::new(size.x - lock, high.mul_add(1.1, -lock)) * 0.5;
            let area = Rect2::new(place, Vector2::splat(lock));
            theme::image(cell, "sign_lock", area);
        } else if self.look == Look::TooExpensive {
            frame.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.72));
        }
        let area = theme::rect(8.0, high + 6.0, size.x - 16.0, TITLE);
        Words::new(cell, (Font::Text, 22, theme::INK), area)
            .centered()
            .with(&self.title);
        let area = theme::rect(4.0, size.y - TAG - 4.0, size.x - 8.0, TAG);
        let mut tag = IconText::new(cell, 21, theme::INK, area);
        // Signs look the same on every device.
        tag.set(&self.tag, Device::Keyboard);
        if self.is_new {
            theme::badge(cell, Vector2::new(size.x - 14.0, 23.0), 46.0);
        }
        self.look.color()
    }
}
