//! One card: what it looks like and how it moves.

use godot::classes::control::MouseFilter;
use godot::classes::{Control, Panel, StyleBoxFlat, TextureRect};
use godot::prelude::*;

use super::looks::{Light, Looks};
use super::words::{Face, Partner, Pips};
use crate::space::ease;
use crate::ui::gallery::Gallery;
use crate::ui::theme::{self, Font, rect};
use crate::ui::words::Words;

pub(super) const SIZE: Vector2 = Vector2::new(430.0, 640.0);
const PIP: f32 = 27.0;
const PIP_GAP: f32 = 9.0;
/// Flying in takes this long, and every card starts a little later than the one before.
const IN_SECONDS: f32 = 0.24;
const DELAY: f32 = 0.045;
/// Where cards come from and where they fall.
const BELOW: f32 = 900.0;
const PHOTO_MARGIN: f32 = 62.0;
/// How far the selected card stands out.
const LIFT: f32 = 26.0;

/// What happens to a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fate {
    Waiting,
    Taken,
    Left,
}

pub(super) struct CardView {
    view: Gd<Control>,
    /// Where it rests on the page.
    area: Rect2,
    index: u8,
    light: Light,
    /// Covers everything with white for a moment.
    flash: Gd<Panel>,
    picture: Gd<TextureRect>,
    /// The levels this card brings.
    fresh: Vec<Gd<StyleBoxFlat>>,
    color: Color,
    key: Gd<TextureRect>,
    /// 1 is selected, 0 is not, with everything in between.
    chosen: f32,
    glory: f32,
    age: f32,
    /// Seconds since the choice.
    gone: f32,
}

/// Slows down at the end and goes a little too far.
fn overshoot(share: f32) -> f32 {
    let left = share - 1.0;
    let too_far = 1.4_f32;
    left.powi(2)
        .mul_add((too_far + 1.0).mul_add(left, too_far), 1.0)
}

fn pips(
    parent: &mut Gd<Control>,
    pips: Pips,
    color: Color,
    place: Vector2,
) -> Vec<Gd<StyleBoxFlat>> {
    let count = f32::from(pips.most);
    let mut x = PIP.mul_add(-0.5, (count - 1.0).mul_add(-(PIP + PIP_GAP) * 0.5, place.x));
    let mut fresh = Vec::new();
    for level in 1..=pips.most {
        let is_old = level <= pips.before;
        let mut style = theme::surface(if is_old { theme::INK } else { theme::OLD_PAPER }, 14);
        style.set_border_width_all(4);
        theme::place(parent, &theme::panel(&style), rect(x, place.y, PIP, PIP));
        if !is_old && level <= pips.after {
            style.set_bg_color(color);
            fresh.push(style);
        }
        x += PIP + PIP_GAP;
    }
    fresh
}

/// What this card becomes a super weapon with, at the bottom.
fn partner(view: &mut Gd<Control>, gallery: &Gallery, partner: &Partner, width: f32) {
    let strip = rect(22.0, 560.0, width - 44.0, 58.0);
    let paint = if partner.is_there {
        theme::GOLD
    } else {
        theme::OLD_PAPER
    };
    theme::place(view, &theme::panel(&theme::surface(paint, 14)), strip);
    let mut small = theme::image(view, "", rect(28.0, 562.0, 54.0, 54.0));
    if let Some(photo) = gallery.picture(&partner.picture) {
        small.set_texture(&photo);
    }
    let look = (Font::Text, 23, theme::INK);
    Words::new(view, look, rect(88.0, 562.0, 308.0, 54.0))
        .level()
        .set(&partner.text);
}

/// "NEW" on the upper right corner.
fn sticker(view: &mut Gd<Control>, width: f32) {
    let tag = rect(width - 128.0, -14.0, 146.0, 54.0);
    let mut style = theme::surface(theme::RED, 10);
    style.set_border_width_all(4);
    let sticker = theme::panel(&style);
    theme::place(view, &sticker, tag);
    let mut sticker = sticker.upcast::<Control>();
    let text = sticker.tr("draft.new");
    let look = (Font::Slab, 30, theme::PAPER);
    Words::line(&mut sticker, look, rect(8.0, 0.0, 130.0, 54.0))
        .centered()
        .set(&text);
    sticker.set_pivot_offset(tag.size * 0.5);
    sticker.set_rotation_degrees(9.0);
}

/// Dark enough for text on paper.
fn shade(color: Color) -> Color {
    color.darkened(0.45)
}

impl CardView {
    pub(super) fn new(
        page: &mut Gd<Control>,
        looks: &Looks,
        gallery: &Gallery,
        face: &Face,
        (index, area): (u8, Rect2),
    ) -> Self {
        let mut view = Control::new_alloc();
        view.set_mouse_filter(MouseFilter::IGNORE);
        theme::place(page, &view, area);
        view.set_pivot_offset(area.size * 0.5);
        let whole = Rect2::new(Vector2::ZERO, area.size);
        let light = looks.glow(&mut view, whole, face.color);
        let mut paper = theme::paper();
        paper.set_corner_radius_all(26);
        paper.set_border_width_all(10);
        paper.set_border_color(face.color);
        let is_super = face.glory > 2;
        if is_super {
            paper.set_bg_color(Color::from_rgb(1.0, 0.93, 0.7));
        }
        theme::place(&mut view, &theme::panel(&paper), whole);
        let window = rect(22.0, 22.0, area.size.x - 44.0, 286.0);
        let mut dusk = theme::surface(face.color.lerp(theme::PAPER, 0.45).darkened(0.1), 16);
        dusk.set_border_width_all(4);
        dusk.set_border_color(shade(face.color));
        theme::place(&mut view, &theme::panel(&dusk), window);
        // Models leave a lot of room around them.
        let is_photo = theme::picture(&face.picture).is_none();
        let margin = if is_photo { PHOTO_MARGIN } else { -14.0 };
        let mut picture = theme::image(&mut view, "", window.grow(margin));
        if let Some(photo) = gallery.picture(&face.picture) {
            picture.set_texture(&photo);
        }
        picture.set_pivot_offset(window.size * 0.5 + Vector2::splat(margin));
        let middle = area.size.x * 0.5;
        let room = area.size.x - 56.0;
        // What kind of thing it is, on a tag between the picture and the text.
        let tag = rect(middle - 120.0, 290.0, 240.0, 38.0);
        let mut style = theme::surface(face.color, 19);
        style.set_border_width_all(4);
        theme::place(&mut view, &theme::panel(&style), tag);
        let look = (Font::Text, 23, theme::INK);
        Words::line(&mut view, look, tag.grow(-6.0))
            .centered()
            .set(&face.kind);
        Words::new(
            &mut view,
            (Font::Slab, 38, theme::INK),
            rect(28.0, 334.0, room, 90.0),
        )
        .centered()
        .set(&face.title);
        let place = Vector2::new(middle, 432.0);
        let fresh = face
            .pips
            .map_or_else(Vec::new, |own| pips(&mut view, own, face.color, place));
        Words::new(
            &mut view,
            (Font::Text, 34, shade(theme::RED)),
            rect(28.0, 470.0, room, 86.0),
        )
        .centered()
        .set(&face.effect);
        if let Some(own) = &face.partner {
            partner(&mut view, gallery, own, area.size.x);
        }
        if face.glory > 0 {
            let power = f32::from(face.glory) * 0.16;
            looks.sheen(&mut view, whole.grow(-10.0), power);
        }
        if face.is_new {
            sticker(&mut view, area.size.x);
        }
        let mut white = theme::surface(Color::WHITE, 26);
        white.set_border_width_all(0);
        let mut flash = theme::panel(&white);
        flash.set_modulate(Color::TRANSPARENT_WHITE);
        theme::place(&mut view, &flash, whole);
        let key = rect(middle - 27.0, area.size.y + 14.0, 54.0, 54.0);
        let key = theme::image(&mut view, &format!("key_{}", index + 1), key);
        let mut card = Self {
            view,
            area,
            index,
            light,
            flash,
            picture,
            fresh,
            color: face.color,
            key,
            chosen: 0.0,
            glory: f32::from(face.glory),
            age: 0.0,
            gone: 0.0,
        };
        card.update(0.0, false, Fate::Waiting);
        card
    }

    /// Where the mouse can hit it.
    pub(super) const fn area(&self) -> Rect2 {
        self.area
    }

    pub(super) fn show_key(&mut self, shows: bool) {
        self.key.set_visible(shows);
    }

    /// New cards appear in the same place.
    pub(super) fn remove(&mut self) {
        self.view.queue_free();
    }

    pub(super) fn update(&mut self, seconds: f32, is_selected: bool, fate: Fate) {
        self.age += seconds;
        if fate != Fate::Waiting {
            self.gone += seconds;
        }
        let goal = if is_selected { 1.0 } else { 0.0 };
        self.chosen = (goal - self.chosen).mul_add(ease(22.0, seconds), self.chosen);
        let started = f32::from(self.index).mul_add(-DELAY, self.age);
        let share = (started / IN_SECONDS).clamp(0.0, 1.0);
        let way = 1.0 - overshoot(share);
        let side = f32::from(self.index) - 1.0;
        let sway = self.age.mul_add(2.2, f32::from(self.index)).sin();
        let mut shift = Vector2::new(
            0.0,
            way.mul_add(BELOW, sway.mul_add(4.0, -LIFT * self.chosen)),
        );
        let mut turn = way.mul_add(side.mul_add(0.25, 0.12), sway * 0.008 * (1.0 - self.chosen));
        let mut scale = self.chosen.mul_add(0.12, 0.94);
        let mut shown = 1.0;
        let mut white = 0.0_f32;
        let mut power = (self.age * 5.0).sin().mul_add(
            0.08,
            self.chosen.mul_add(0.55, self.glory.mul_add(0.16, 0.12)),
        );
        match fate {
            Fate::Waiting => {}
            Fate::Taken => {
                let share = (self.gone / 0.32).min(1.0);
                scale = overshoot(share.min(1.0)).mul_add(0.16, scale);
                white = (1.0 - self.gone / 0.16).max(0.0);
                shown = (1.0 - share).mul_add(2.2, 0.0).min(1.0);
                power = 1.6 * (1.0 - share);
            }
            Fate::Left => {
                shift.y = (self.gone * self.gone).mul_add(6500.0, shift.y);
                turn = (self.gone * 0.7).mul_add(if side < 0.5 { -1.0 } else { 1.0 }, turn);
                shown = self.gone.mul_add(-4.0, 1.0).max(0.0);
            }
        }
        // Whatever is not selected steps back.
        let bright = self.chosen.mul_add(0.38, 0.62);
        self.view.set_position(self.area.position + shift);
        self.view.set_rotation(turn);
        self.view.set_scale(Vector2::splat(scale));
        self.view
            .set_modulate(Color::from_rgba(bright, bright, bright, shown));
        self.view.set_z_index(i32::from(self.chosen > 0.5));
        self.flash
            .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, white));
        self.light.set("power", power);
        let hop = (self.age * 3.4).sin().mul_add(0.035, 1.0);
        let grown = (hop - 1.0).mul_add(self.chosen, 1.0) * self.chosen.mul_add(0.1, 0.92);
        self.picture.set_scale(Vector2::splat(grown));
        // The new levels blink.
        let blink = (self.age * 11.0).sin().mul_add(0.5, 0.5);
        for pip in &mut self.fresh {
            pip.set_bg_color(self.color.lerp(Color::WHITE, blink.into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::overshoot;

    #[test]
    fn cards_arrive_where_they_belong() {
        assert!(overshoot(0.0).abs() < 1.0e-5);
        assert!((overshoot(1.0) - 1.0).abs() < 1.0e-5);
        assert!((1..10_u8).any(|step| overshoot(f32::from(step) / 10.0) > 1.0));
    }
}
