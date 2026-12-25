//! Explains the crates close to the player: one panel per crate, in the same order.

use game_sim::{Item, Offer, Vec2, World};
use godot::builtin::Side;
use godot::classes::text_server::AutowrapMode;
use godot::classes::{Control, Label, Panel, StyleBoxFlat};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use crate::texts::fill;
use crate::things::{item_key, offer_near, open_offers};
use crate::wares::class;

/// Crates in this distance are explained.
const NEAR: f32 = 6.0;
const PANELS: usize = 3;
const SIZE: Vector2 = Vector2::new(400.0, 184.0);
const GAP: f32 = 22.0;
/// From the bottom of the screen to the bottom of the panels.
const BOTTOM: f32 = 204.0;

struct Board {
    panel: Gd<Panel>,
    frame: Gd<StyleBoxFlat>,
    /// How rare it is, or what kind of thing.
    class: Gd<Label>,
    name: Gd<Label>,
    effect: Gd<Label>,
    shown: Option<(Item, usize)>,
}

pub(crate) struct Offers {
    boards: Vec<Board>,
}

fn label(size: i32, top: f32, height: f32) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_position(Vector2::new(16.0, top));
    label.set_size(Vector2::new(SIZE.x - 32.0, height));
    label.set_horizontal_alignment(HorizontalAlignment::CENTER);
    label.set_vertical_alignment(VerticalAlignment::CENTER);
    label.set_autowrap_mode(AutowrapMode::WORD_SMART);
    label.add_theme_font_size_override("font_size", size);
    label
}

impl Board {
    fn new(layer: &mut Gd<Control>) -> Self {
        let mut frame = StyleBoxFlat::new_gd();
        frame.set_bg_color(Color::from_rgba(0.12, 0.07, 0.08, 0.88));
        frame.set_corner_radius_all(12);
        frame.set_border_color(Color::from_rgb(1.0, 0.78, 0.1));
        let mut panel = Panel::new_alloc();
        panel.add_theme_stylebox_override("panel", &frame);
        panel.set_visible(false);
        for (side, anchor) in [
            (Side::LEFT, 0.5),
            (Side::RIGHT, 0.5),
            (Side::BOTTOM, 1.0),
            (Side::TOP, 1.0),
        ] {
            panel.set_anchor(side, anchor);
        }
        let class = label(17, 8.0, 24.0);
        let name = label(27, 32.0, 50.0);
        let effect = label(22, 82.0, SIZE.y - 90.0);
        panel.add_child(&class);
        panel.add_child(&name);
        panel.add_child(&effect);
        layer.add_child(&panel);
        Self {
            panel,
            frame,
            class,
            name,
            effect,
            shown: None,
        }
    }

    /// Writes down what the item does for this player.
    fn explain(&mut self, world: &World, local: usize, item: Item) {
        let Some(player) = world.players().get(local) else {
            return;
        };
        let state = match item {
            Item::Upgrade(index) => player.upgrades.iter().filter(|own| **own == index).count(),
            Item::Weapon(_) => player.weapon,
            Item::Gadget(_) => player.arms.gadget,
        };
        if self.shown == Some((item, state)) {
            return;
        }
        self.shown = Some((item, state));
        let Some((key, color)) = item_key(world.balance(), item) else {
            return;
        };
        let name = self.name.tr(&key);
        self.name.set_text(&name);
        self.name.set_modulate(color);
        self.frame.set_border_color(color);
        if let Some(class) = class(world.balance(), item) {
            let text = self.class.tr(&class.key());
            self.class.set_text(&text);
            self.class.set_modulate(color);
        }
        let effect = self.effect.tr(&format!("{key}.effect"));
        let note = match item {
            Item::Upgrade(_) if state > 0 => {
                let text = self.effect.tr("offer.owned");
                Some(fill(&text, "n", &state.to_string()))
            }
            Item::Upgrade(_) => None,
            Item::Weapon(_) | Item::Gadget(_) => {
                let held = if matches!(item, Item::Weapon(_)) {
                    Item::Weapon(player.weapon)
                } else {
                    Item::Gadget(player.arms.gadget)
                };
                let held = item_key(world.balance(), held);
                let held = held.map(|(key, _)| self.effect.tr(&key).to_string());
                let text = self.effect.tr("offer.replaces");
                held.map(|held| fill(&text, "weapon", &held))
            }
        };
        let text = note.map_or_else(|| effect.to_string(), |note| format!("{effect}\n{note}"));
        self.effect.set_text(&text);
    }
}

/// The closest crate of an offer, and how far it is.
fn distance(offer: &Offer, here: Vec2) -> f32 {
    let choices = offer.choices.iter();
    choices.fold(f32::MAX, |least, choice| {
        least.min(choice.position.distance(here))
    })
}

impl Offers {
    pub(crate) fn new(root: &Gd<Node3D>) -> Option<Self> {
        let mut layer = root.try_get_node_as::<Control>("Hud/Markers")?;
        Some(Self {
            boards: (0..PANELS).map(|_| Board::new(&mut layer)).collect(),
        })
    }

    pub(crate) fn draw(&mut self, world: &World, local: usize) {
        let player = world.players().get(local).filter(|p| p.is_alive());
        let running = world.mission().outcome.is_none();
        let offer = player.filter(|_| running).and_then(|player| {
            open_offers(world, local)
                .map(|offer| (offer, distance(offer, player.position)))
                .filter(|(_, distance)| *distance < NEAR)
                .min_by(|(_, a), (_, b)| a.total_cmp(b))
        });
        let mut choices: Vec<_> = offer.iter().flat_map(|(offer, _)| &offer.choices).collect();
        // From left to right, as on the screen.
        choices.sort_by(|a, b| a.position.x.total_cmp(&b.position.x));
        let count = u8::try_from(choices.len()).map_or(0.0, f32::from);
        let mut left = count.mul_add(SIZE.x + GAP, -GAP) * -0.5;
        let close = offer_near(world, local);
        let mut choices = choices.into_iter();
        for board in &mut self.boards {
            let choice = choices.next();
            board.panel.set_visible(choice.is_some());
            let Some(choice) = choice else {
                continue;
            };
            board.explain(world, local, choice.item);
            let chosen = close == Some(choice);
            board.frame.set_border_width_all(if chosen { 7 } else { 2 });
            board.panel.set_modulate(if chosen || close.is_none() {
                Color::WHITE
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.62)
            });
            // The right and lower sides first: a panel cannot be smaller than nothing.
            for (side, offset) in [
                (Side::RIGHT, left + SIZE.x),
                (Side::LEFT, left),
                (Side::BOTTOM, -BOTTOM),
                (Side::TOP, -BOTTOM - SIZE.y),
            ] {
                board.panel.set_offset(side, offset);
            }
            left += SIZE.x + GAP;
        }
    }
}
