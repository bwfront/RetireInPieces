//! What the player carries: weapons with their levels, and upgrades below.

use game_sim::{Armed, Player, World};
use godot::classes::{Control, Panel, StyleBoxFlat, TextureRect};
use godot::prelude::*;

use super::{Scene, anchor};
use crate::draft::{upgrade_picture, weapon_picture};
use crate::ui::gallery::Gallery;
use crate::ui::theme::{self, rect};

const LEFT: f32 = 24.0;
const WEAPONS_TOP: f32 = 96.0;
const WEAPON: f32 = 80.0;
const UPGRADES_TOP: f32 = 188.0;
const UPGRADE: f32 = 54.0;
const GAP: f32 = 8.0;
/// Models leave a lot of room around them.
const PHOTO_MARGIN: f32 = 15.0;
const EMPTY: Color = Color::from_rgba(0.12, 0.07, 0.08, 0.4);
/// Light enough for dark weapons.
const FILLED: Color = Color::from_rgba(0.72, 0.6, 0.55, 0.95);

/// What a slot shows.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Content {
    picture: String,
    level: u8,
    most: u8,
    /// A super weapon.
    is_super: bool,
}

struct Slot {
    view: Gd<Control>,
    frame: Gd<StyleBoxFlat>,
    picture: Gd<TextureRect>,
    pips: Vec<Gd<Panel>>,
    size: f32,
    shown: Option<Content>,
}

impl Slot {
    fn new(corner: &mut Gd<Control>, area: Rect2) -> Self {
        let mut frame = theme::surface(EMPTY, 12);
        frame.set_border_width_all(3);
        frame.set_border_color(EMPTY);
        let panel = theme::panel(&frame);
        theme::place(corner, &panel, area);
        let mut view = panel.upcast::<Control>();
        view.set_pivot_offset(area.size * 0.5);
        Self {
            picture: theme::image(&mut view, "", Rect2::new(Vector2::ZERO, area.size)),
            view,
            frame,
            pips: Vec::new(),
            size: area.size.x,
            shown: None,
        }
    }

    /// Small lights along the lower edge, one per level.
    fn light(&mut self, content: &Content) {
        for mut pip in self.pips.drain(..) {
            pip.queue_free();
        }
        if content.is_super {
            return;
        }
        let count = f32::from(content.most.max(1));
        let pitch = (self.size - 8.0) / count;
        for level in 0..content.most {
            let has = level < content.level;
            let mut style = theme::surface(if has { theme::GOLD } else { theme::DUSK }, 3);
            style.set_border_width_all(2);
            let pip = theme::panel(&style);
            let x = f32::from(level).mul_add(pitch, 4.0);
            let area = rect(x, self.size - 12.0, pitch - 1.0, 9.0);
            theme::place(&mut self.view, &pip, area);
            self.pips.push(pip);
        }
    }

    fn show(&mut self, content: Option<Content>, gallery: &Gallery) {
        if self.shown == content {
            return;
        }
        if let Some(content) = &content {
            // The photos are not ready in the first moments.
            let Some(photo) = gallery.picture(&content.picture) else {
                return;
            };
            let is_photo = theme::picture(&content.picture).is_none();
            let margin = if is_photo { PHOTO_MARGIN } else { -7.0 };
            let area = rect(0.0, -4.0, self.size, self.size).grow(margin);
            self.picture.set_position(area.position);
            self.picture.set_size(area.size);
            self.picture.set_texture(&photo);
            self.light(content);
        }
        self.picture.set_visible(content.is_some());
        let is_super = content.as_ref().is_some_and(|own| own.is_super);
        let (back, border) = match &content {
            Some(_) if is_super => (Color::from_rgba(0.55, 0.3, 0.05, 0.92), theme::GOLD),
            Some(_) => (FILLED, theme::INK),
            None => (EMPTY, EMPTY),
        };
        self.frame.set_bg_color(back);
        self.frame.set_border_color(border);
        if content.is_some() {
            theme::slam(&mut self.view);
        } else {
            for mut pip in self.pips.drain(..) {
                pip.queue_free();
            }
        }
        self.shown = content;
    }
}

pub(super) struct Belt {
    corner: Gd<Control>,
    weapons: Vec<Slot>,
    upgrades: Vec<Slot>,
}

fn weapon(world: &World, own: &Armed) -> Content {
    let stats = world.balance().weapons.get(own.weapon);
    Content {
        picture: weapon_picture(world.balance(), own.weapon),
        level: own.level,
        most: stats.map_or(1, game_data::Weapon::highest_level),
        is_super: own.evolved,
    }
}

/// The upgrades of a player in the order they were found.
fn upgrades(world: &World, player: &Player) -> Vec<Content> {
    let mut found: Vec<usize> = Vec::new();
    for index in &player.upgrades {
        if !found.contains(index) {
            found.push(*index);
        }
    }
    let all = &world.balance().upgrades;
    let content = |index: usize| Content {
        picture: upgrade_picture(world.balance(), index),
        level: player.level_of(index),
        most: all.list.get(index).map_or(1, |own| all.highest_level(own)),
        is_super: false,
    };
    found.into_iter().map(content).collect()
}

/// As many slots in a row as the balance data wants.
fn grow(slots: &mut Vec<Slot>, corner: &mut Gd<Control>, count: usize, (top, size): (f32, f32)) {
    while slots.len() < count {
        let index = u8::try_from(slots.len()).map_or(0.0, f32::from);
        let area = rect(index.mul_add(size + GAP, LEFT), top, size, size);
        slots.push(Slot::new(corner, area));
    }
}

impl Belt {
    pub(super) fn new(page: &mut Gd<Control>) -> Self {
        Self {
            corner: anchor(page, 0.0, 0.0),
            weapons: Vec::new(),
            upgrades: Vec::new(),
        }
    }

    pub(super) fn draw(&mut self, scene: &Scene<'_>) {
        let Some(player) = scene.player() else {
            return;
        };
        let growth = &scene.world.balance().growth;
        let (weapon_row, upgrade_row) = ((WEAPONS_TOP, WEAPON), (UPGRADES_TOP, UPGRADE));
        let corner = &mut self.corner;
        grow(&mut self.weapons, corner, growth.most_weapons, weapon_row);
        // Those who inherit may have more upgrades than fit into a belt.
        let upgrades = upgrades(scene.world, player);
        let count = growth.most_upgrades.max(upgrades.len());
        grow(&mut self.upgrades, corner, count, upgrade_row);
        let armed = player.armed.iter().map(|own| weapon(scene.world, own));
        let rows = [
            (&mut self.weapons, armed.collect::<Vec<_>>()),
            (&mut self.upgrades, upgrades),
        ];
        for (slots, contents) in rows {
            let mut contents = contents.into_iter();
            for slot in slots {
                slot.show(contents.next(), scene.gallery);
            }
        }
    }
}
