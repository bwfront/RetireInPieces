//! What kind of thing lies on a crate, and the color that says so everywhere.

use game_data::{Balance, Rarity};
use game_sim::Item;
use godot::classes::{CylinderMesh, Mesh, MeshInstance3D, Node3D, StandardMaterial3D};
use godot::prelude::*;

use crate::batch::model;
use crate::stage::flat_material;
use crate::things::ring_mesh;

/// Where the weapon models have their middle, and how high a ware floats.
const MIDDLE: Vector3 = Vector3::new(0.0, 0.95, 0.75);
const FLOATING: f32 = 1.45;
const RING: f32 = 1.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Upgrade(Rarity),
    Weapon,
    Gadget,
    /// Money instead of anything useful.
    Bottles,
    /// Other crates.
    Reroll,
}

pub(crate) fn class(balance: &Balance, item: Item) -> Option<Class> {
    match item {
        Item::Upgrade(index) => {
            let upgrade = balance.upgrades.list.get(index)?;
            Some(Class::Upgrade(upgrade.rarity))
        }
        Item::Weapon(_) => Some(Class::Weapon),
        Item::Gadget(_) => Some(Class::Gadget),
        Item::Bottles(_) => Some(Class::Bottles),
        Item::Reroll => Some(Class::Reroll),
    }
}

impl Class {
    pub(crate) const fn color(self) -> Color {
        match self {
            Self::Upgrade(Rarity::Common) => Color::from_rgb(1.0, 1.0, 1.0),
            Self::Upgrade(Rarity::Rare) => Color::from_rgb(0.42, 0.78, 1.0),
            Self::Upgrade(Rarity::Legendary) => Color::from_rgb(1.0, 0.66, 0.08),
            Self::Weapon => Color::from_rgb(1.0, 0.45, 0.32),
            Self::Gadget => Color::from_rgb(0.5, 0.92, 0.55),
            Self::Bottles => Color::from_rgb(0.86, 0.86, 0.36),
            Self::Reroll => Color::from_rgb(0.84, 0.66, 1.0),
        }
    }

    /// What it is called. The name of the last two says it already.
    pub(crate) fn key(self) -> Option<String> {
        match self {
            Self::Upgrade(rarity) => Some(format!("rarity.{}", rarity.id())),
            Self::Weapon => Some("ware.weapon".to_owned()),
            Self::Gadget => Some("ware.gadget".to_owned()),
            Self::Bottles | Self::Reroll => None,
        }
    }

    /// The better, the higher the light above the crate.
    const fn beam(self) -> f32 {
        match self {
            Self::Upgrade(Rarity::Common) | Self::Bottles | Self::Reroll => 0.0,
            Self::Upgrade(Rarity::Legendary) => 9.0,
            Self::Upgrade(Rarity::Rare) | Self::Weapon | Self::Gadget => 3.4,
        }
    }
}

/// The ring and the light around a crate, and the weapon or gadget above it.
pub(crate) struct Display {
    parent: Gd<Node3D>,
    paint: Gd<StandardMaterial3D>,
    glow: Gd<StandardMaterial3D>,
    beam: Gd<MeshInstance3D>,
    ware: Option<Gd<Node3D>>,
    /// Gadgets stand on their origin, weapons float around their middle.
    middle: Vector3,
    size: f32,
}

fn beam_mesh() -> Gd<Mesh> {
    let mut beam = CylinderMesh::new_gd();
    beam.set_top_radius(0.42);
    beam.set_bottom_radius(0.75);
    beam.set_height(1.0);
    beam.set_cap_top(false);
    beam.set_cap_bottom(false);
    beam.upcast()
}

impl Display {
    pub(crate) fn new(parent: &Gd<Node3D>) -> Self {
        let mut parent = parent.clone();
        let paint = flat_material(Color::WHITE, true);
        let glow = flat_material(Color::WHITE, true);
        let mut ring = MeshInstance3D::new_alloc();
        ring.set_mesh(&ring_mesh(Color::WHITE, 0.9));
        ring.set_material_override(&paint);
        ring.set_scale(Vector3::new(RING, 0.6, RING));
        ring.set_position(Vector3::new(0.0, 0.08, 0.0));
        parent.add_child(&ring);
        let mut beam = MeshInstance3D::new_alloc();
        beam.set_mesh(&beam_mesh());
        beam.set_material_override(&glow);
        parent.add_child(&beam);
        Self {
            parent,
            paint,
            glow,
            beam,
            ware: None,
            middle: Vector3::ZERO,
            size: 1.0,
        }
    }

    /// Shows another item.
    pub(crate) fn put(&mut self, balance: &Balance, item: Item) {
        if let Some(mut old) = self.ware.take() {
            old.queue_free();
        }
        let Some(class) = class(balance, item) else {
            return;
        };
        let color = class.color();
        self.paint.set_albedo(color);
        self.glow
            .set_albedo(Color::from_rgba(color.r, color.g, color.b, 0.2));
        let height = class.beam();
        self.beam.set_visible(height > 0.0);
        self.beam.set_scale(Vector3::new(1.0, height.max(0.1), 1.0));
        self.beam.set_position(Vector3::new(0.0, height * 0.5, 0.0));
        let name = match item {
            Item::Upgrade(_) | Item::Bottles(_) | Item::Reroll => None,
            Item::Weapon(index) => {
                self.middle = MIDDLE;
                self.size = 1.15;
                let weapon = balance.weapons.get(index);
                weapon.map(|weapon| format!("weapon_{}", weapon.id))
            }
            Item::Gadget(index) => {
                self.middle = Vector3::new(0.0, 0.3, 0.0);
                let gadget = balance.gadgets.get(index);
                // Seven meters of chairs do not fit on a crate.
                let wide = gadget.is_some_and(|gadget| gadget.wall_length > 0.0);
                self.size = if wide { 0.26 } else { 1.25 };
                gadget.map(|gadget| format!("gadget_{}", gadget.id))
            }
        };
        self.ware = name.and_then(|name| model(&name));
        if let Some(ware) = &self.ware {
            self.parent.add_child(ware);
        }
    }

    pub(crate) fn turn(&mut self, age: f32) {
        if let Some(ware) = &mut self.ware {
            let basis = Basis::from_axis_angle(Vector3::UP, age * 1.3)
                * Basis::from_scale(Vector3::splat(self.size));
            let height = (age * 2.0).sin().mul_add(0.08, FLOATING);
            let origin = Vector3::new(0.0, height, 0.0) - basis * self.middle;
            ware.set_transform(Transform3D::new(basis, origin));
        }
    }
}
