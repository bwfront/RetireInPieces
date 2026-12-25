//! Explains the crates close to the player: one panel per crate, in the same order.

use game_sim::{Choice, Item, Offer, Vec2, World};
use godot::builtin::Side;
use godot::classes::text_server::AutowrapMode;
use godot::classes::{Control, Label, Panel, StyleBoxFlat};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use crate::texts::fill;
use crate::things::{item_effect, item_key, offer_near, open_offers};

/// Crates in this distance are explained.
const NEAR: f32 = 6.0;
/// Six fit in one offer: four things to choose from, bottles, and a swap.
const PANELS: usize = 6;
const SIZE: Vector2 = Vector2::new(400.0, 158.0);
const GAP: f32 = 22.0;
/// Two rows are smaller, so that the pensioner stays visible above them.
const SMALL: f32 = 0.85;
/// From the bottom of the screen to the bottom of the panels.
const BOTTOM: f32 = 204.0;

struct Board {
    panel: Gd<Panel>,
    frame: Gd<StyleBoxFlat>,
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
        let name = label(27, 8.0, 50.0);
        let effect = label(22, 58.0, SIZE.y - 66.0);
        panel.add_child(&name);
        panel.add_child(&effect);
        layer.add_child(&panel);
        Self {
            panel,
            frame,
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
            Item::Bottles(_) | Item::Reroll => 0,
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
        let effect = item_effect(&self.effect.tr(&format!("{key}.effect")), item);
        let note = match item {
            Item::Upgrade(_) if state > 0 => {
                let text = self.effect.tr("offer.owned");
                Some(fill(&text, "n", &state.to_string()))
            }
            Item::Upgrade(_) | Item::Bottles(_) | Item::Reroll => None,
            Item::Weapon(_) => {
                let held = item_key(world.balance(), Item::Weapon(player.weapon));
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
        // From left to right, as on the screen. What the care plan adds has a row of its own below.
        let is_extra = |choice: &Choice| matches!(choice.item, Item::Bottles(_) | Item::Reroll);
        choices.sort_by(|a, b| {
            let rows = is_extra(a).cmp(&is_extra(b));
            rows.then(a.position.x.total_cmp(&b.position.x))
        });
        let extras = choices.iter().filter(|choice| is_extra(choice)).count();
        let fit = if extras > 0 { SMALL } else { 1.0 };
        let size = SIZE * fit;
        let middle = |count: usize| {
            let count = u8::try_from(count).map_or(0.0, f32::from);
            count.mul_add(size.x + GAP, -GAP) * -0.5
        };
        let (mut first, mut second) = (middle(choices.len() - extras), middle(extras));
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
            board.frame.set_border_width_all(if chosen { 6 } else { 0 });
            board.panel.set_modulate(if chosen || close.is_none() {
                Color::WHITE
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.62)
            });
            let raised = if extras > 0 && !is_extra(choice) {
                size.y + GAP
            } else {
                0.0
            };
            let left = if is_extra(choice) {
                &mut second
            } else {
                &mut first
            };
            let top = -BOTTOM - size.y - raised;
            board.panel.set_scale(Vector2::splat(fit));
            // The right and lower sides first: a panel cannot be smaller than nothing.
            for (side, offset) in [
                (Side::RIGHT, *left + SIZE.x),
                (Side::LEFT, *left),
                (Side::BOTTOM, top + SIZE.y),
                (Side::TOP, top),
            ] {
                board.panel.set_offset(side, offset);
            }
            *left += size.x + GAP;
        }
    }
}
