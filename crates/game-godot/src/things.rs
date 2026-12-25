//! What can be used or picked up: places, upgrades, urns, the bomb, and the bus.

use game_data::Balance;
use game_sim::{Bus, Choice, Item, Offer, Outcome, Stage, Vec2, World};
use godot::classes::base_material_3d::BillboardMode;
use godot::classes::{Label3D, Mesh, TorusMesh};
use godot::prelude::*;

use crate::batch::{Batch, mesh, model};
use crate::space::{ground, upright, yaw};
use crate::stage::flat_material;
use crate::texts::{fill, fill_amounts};
use crate::wares::{Display, class};

/// Upgrades shown at the same time.
const MOST_SIGNS: usize = 24;
const CRATE_SIZE: f32 = 0.85;
/// The bus becomes visible this many seconds before it arrives.
const DRIVE_SECONDS: f32 = 5.0;
const ROOF_HEIGHT: f32 = 3.15;

/// A crate with the name of an upgrade above it. `offers.rs` explains what it does.
struct Sign {
    node: Gd<Node3D>,
    name: Gd<Label3D>,
    display: Display,
    shown: Option<Item>,
}

pub(crate) struct Things {
    signs: Vec<Sign>,
    rings: Batch,
    /// Where someone has to wait.
    queues: Batch,
    urns: Batch,
    pills: Batch,
    bombs: Batch,
    bus: Gd<Node3D>,
    /// Seconds since the bus drove off with the team.
    gone: f32,
    age: f32,
}

pub(crate) fn ring_mesh(color: Color, inner: f32) -> Gd<Mesh> {
    let mut ring = TorusMesh::new_gd();
    ring.set_inner_radius(inner);
    ring.set_outer_radius(1.0);
    ring.set_rings(40);
    ring.set_ring_segments(4);
    ring.set_material(&flat_material(color, true));
    ring.upcast()
}

fn label(size: i32, height: f32, color: Color) -> Gd<Label3D> {
    let mut label = Label3D::new_alloc();
    label.set_billboard_mode(BillboardMode::ENABLED);
    label.set_draw_flag(
        godot::classes::label_3d::DrawFlags::DISABLE_DEPTH_TEST,
        true,
    );
    label.set_font_size(size);
    label.set_outline_size(size / 2);
    label.set_pixel_size(0.009);
    label.set_modulate(color);
    label.set_width(320.0);
    label.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
    label.set_position(Vector3::new(0.0, height, 0.0));
    label
}

impl Sign {
    fn new(root: &mut Gd<Node3D>) -> Option<Self> {
        let mut node = Node3D::new_alloc();
        let mut goods = model("crate")?;
        goods.set_scale(Vector3::splat(CRATE_SIZE));
        node.add_child(&goods);
        let mut name = label(42, 2.3, Color::from_rgb(1.0, 0.78, 0.1));
        name.set_vertical_alignment(godot::global::VerticalAlignment::BOTTOM);
        node.add_child(&name);
        node.set_visible(false);
        root.add_child(&node);
        Some(Self {
            display: Display::new(&node),
            node,
            name,
            shown: None,
        })
    }

    fn show(&mut self, world: &World, choice: Option<&Choice>, close: bool, age: f32) {
        self.node.set_visible(choice.is_some());
        let Some(choice) = choice else {
            return;
        };
        let bounce = age.mul_add(3.0, choice.position.x).sin().abs() * 0.18;
        self.node.set_transform(upright(
            ground(choice.position, bounce),
            (age * 1.5).sin() * 0.3,
            if close { 1.3 } else { 1.0 },
        ));
        self.display.turn(age);
        if self.shown == Some(choice.item) {
            return;
        }
        self.shown = Some(choice.item);
        self.display.put(world.balance(), choice.item);
        if let Some((key, color)) = item_key(world.balance(), choice.item) {
            self.name.set_text(&key);
            self.name.set_modulate(color);
        }
    }
}

/// Puts the amounts into the text that explains an item.
pub(crate) fn item_effect(balance: &Balance, text: &GString, item: Item) -> GString {
    match item {
        Item::Bottles(bottles) => fill(text, "n", &bottles.to_string()),
        Item::Upgrade(index) => {
            let upgrade = balance.upgrades.list.get(index);
            upgrade.map_or_else(
                || text.clone(),
                |upgrade| fill_amounts(text, &balance.upgrade_numbers(upgrade)),
            )
        }
        Item::Weapon(_) | Item::Gadget(_) | Item::Reroll => text.clone(),
    }
}

/// The translation key for the name of an item, and its color.
pub(crate) fn item_key(balance: &Balance, item: Item) -> Option<(String, Color)> {
    let color = class(balance, item)?.color();
    let key = match item {
        Item::Upgrade(index) => format!("upgrade.{}", balance.upgrades.list.get(index)?.id),
        Item::Weapon(index) => format!("weapon.{}", balance.weapons.get(index)?.id),
        Item::Gadget(index) => format!("gadget.{}", balance.gadgets.get(index)?.id),
        Item::Bottles(_) => "offer.bottles".to_owned(),
        Item::Reroll => "offer.reroll".to_owned(),
    };
    Some((key, color))
}

/// The upgrades a player can still take, one offer after the other.
pub(crate) fn open_offers(world: &World, local: usize) -> impl Iterator<Item = &Offer> {
    let open = move |offer: &&Offer| offer.taken.get(local) == Some(&false);
    world.offers().iter().filter(open)
}

/// The upgrade the player would take with the button.
pub(crate) fn offer_near(world: &World, local: usize) -> Option<&Choice> {
    let player = world.players().get(local).filter(|p| p.is_alive())?;
    let reach = world.balance().mission.pickup_radius;
    world
        .offers()
        .iter()
        .find_map(|offer| offer.within(local, player.position, reach))
}

impl Things {
    pub(crate) fn new(root: &mut Gd<Node3D>) -> Option<Self> {
        let mut bus = model("bus")?;
        bus.set_visible(false);
        root.add_child(&bus);
        Some(Self {
            signs: (0..MOST_SIGNS)
                .map(|_| Sign::new(root))
                .collect::<Option<Vec<_>>>()?,
            rings: Batch::new(
                root,
                &ring_mesh(Color::from_rgba(1.0, 0.85, 0.2, 0.85), 0.9),
                32,
                false,
            ),
            queues: Batch::new(
                root,
                &ring_mesh(Color::from_rgba(0.25, 0.75, 1.0, 0.9), 0.9),
                8,
                false,
            ),
            urns: Batch::new(root, &mesh("urn")?, 32, true),
            pills: Batch::new(root, &mesh("pills")?, 120, true),
            bombs: Batch::new(root, &mesh("bomb")?, 8, true),
            bus,
            gone: 0.0,
            age: 0.0,
        })
    }

    pub(crate) fn draw(&mut self, world: &World, local: usize, seconds: f32) {
        self.age += seconds;
        let close = offer_near(world, local);
        let mut choices = open_offers(world, local).flat_map(|offer| &offer.choices);
        for sign in &mut self.signs {
            let choice = choices.next();
            sign.show(world, choice, close.is_some() && choice == close, self.age);
        }
        let mission = world.mission();
        let pulse = (self.age * 3.0).sin().mul_add(0.05, 1.0);
        let reach = world.balance().mission.use_radius * pulse;
        let open = mission.spots.iter().filter(|spot| mission.is_open(spot));
        self.rings.show(open.map(|spot| {
            let flat = Basis::from_scale(Vector3::new(reach, 0.4, reach));
            Transform3D::new(flat, ground(spot.position, 0.06))
        }));
        let own = world.urns().iter();
        self.urns.show(own.map(|urn| {
            let bounce = (self.age * 3.0).sin().abs() * 0.25;
            upright(ground(urn.position, bounce), self.age, 1.6)
        }));
        self.pills.show(world.pills().iter().map(|place| {
            let bounce = (self.age * 3.0).sin().abs() * 0.2;
            // The cross always faces the camera.
            upright(ground(*place, bounce), (self.age * 2.0).sin() * 0.25, 2.0)
        }));
        let stay = mission.objective.stay_radius * pulse.mul_add(0.3, 0.7);
        let waiting = |spot: &&game_sim::Spot| matches!(spot.stage, Stage::Staying(_));
        self.queues
            .show(mission.sites().filter(waiting).map(|spot| {
                let flat = Basis::from_scale(Vector3::new(stay, 0.5, stay));
                Transform3D::new(flat, ground(spot.position, 0.07))
            }));
        let ticking = |spot: &&game_sim::Spot| matches!(spot.stage, Stage::Fuse(_));
        self.bombs.show(mission.sites().filter(ticking).map(|spot| {
            let nervous = (self.age * 12.0).sin().mul_add(0.08, 1.7);
            upright(ground(spot.position, 0.0), 0.0, nervous)
        }));
        self.drive(world, seconds);
    }

    /// A place on the roof of the bus and the direction of the bus, once it has left with the team.
    pub(crate) fn roof(&self, index: usize) -> Option<(Vector3, f32)> {
        let row = u8::try_from(index).map_or(0.0, f32::from);
        let place = Vector3::new(0.0, ROOF_HEIGHT, row.mul_add(-1.5, 3.8));
        let bus = self.bus.get_transform();
        (self.gone > 0.0).then(|| (bus * place, self.bus.get_rotation().y))
    }

    /// The bus brakes at the stop and later drives on.
    fn drive(&mut self, world: &World, seconds: f32) {
        let mission = world.mission();
        let escaped = matches!(mission.outcome, Some(Outcome::Escaped { .. }));
        let distance = match mission.bus {
            Bus::Coming(left) if left < DRIVE_SECONDS => Some(left * left * -3.5),
            Bus::Waiting(_) if escaped => {
                self.gone += seconds;
                Some(self.gone * self.gone * 3.0)
            }
            Bus::Waiting(_) => Some(0.0),
            Bus::Away | Bus::Coming(_) => None,
        };
        self.bus.set_visible(distance.is_some());
        let heading: Vec2 = world.town().bus_heading();
        let place = world.town().bus_place(&world.balance().mission.bus);
        let shiver = (self.age * 40.0).sin() * 0.012;
        self.bus.set_transform(upright(
            ground(place + heading * distance.unwrap_or(0.0), shiver),
            yaw(heading),
            1.0,
        ));
    }
}
