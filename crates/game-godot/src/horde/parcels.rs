//! Parcels on their way and on the ground, and the bags special enemies leave behind.

use std::collections::BTreeMap;

use game_data::Attack;
use game_sim::{Delivery, Parcel, World};
use godot::prelude::*;

use super::puppets::{Pose, Puppets, material, puppet};
use crate::space::{ground, mix, upright};

const SIZE: f32 = 1.3;
/// Where a hand or a drone lets go, and how high a thrown parcel flies.
const HAND: f32 = 1.4;
const ARC: f32 = 3.2;
const DRONE: f32 = 2.6;
const BAG_SIZE: f32 = 1.5;
const CHEST_SIZE: f32 = 1.25;
const GOLD: Color = Color::from_rgba(1.0, 0.75, 0.1, 0.35);

pub(super) struct Parcels {
    /// One per model.
    cargo: BTreeMap<String, Puppets>,
    bags: Puppets,
    chests: Puppets,
    age: f32,
}

/// Where a parcel is right now, and how it is turned.
fn place(parcel: &Parcel, waits: bool) -> Transform3D {
    let flown = parcel.flown();
    let turn = parcel.position.x + parcel.position.y;
    let (along, height) = if waits {
        let arc = ARC * 4.0 * flown * (1.0 - flown);
        (flown, HAND.mul_add(1.0 - flown, arc))
    } else {
        // It drops straight down and gets faster.
        ((flown * 2.0).min(1.0), DRONE * flown.mul_add(-flown, 1.0))
    };
    let point = ground(mix(parcel.from, parcel.position, along), height);
    let mut transform = upright(point, flown.mul_add(5.0, turn), SIZE);
    if waits && flown < 1.0 {
        let tumble = Basis::from_axis_angle(Vector3::RIGHT, flown * std::f32::consts::TAU);
        transform.basis = transform.basis * tumble;
    }
    transform
}

impl Parcels {
    pub(super) fn new(parent: &mut Gd<Node3D>, world: &World) -> Option<Self> {
        let material = material("horde")?;
        let mut cargo = BTreeMap::new();
        for enemy in &world.balance().enemies {
            if let Attack::Lob { cargo: model, .. } = &enemy.attack
                && !cargo.contains_key(model)
            {
                let puppets = Puppets::new(parent, &puppet(model)?, &material, true);
                cargo.insert(model.clone(), puppets);
            }
        }
        Some(Self {
            cargo,
            bags: Puppets::new(parent, &puppet("bottle_bag")?, &material, true),
            chests: Puppets::new(parent, &puppet("coffin")?, &material, true),
            age: 0.0,
        })
    }

    pub(super) fn draw(&mut self, world: &World, seconds: f32) {
        self.age += seconds;
        let balance = world.balance();
        // Those that beep blink faster and faster.
        let blink = |parcel: &Parcel| match (parcel.stage, parcel.share()) {
            (Delivery::Fuse(_), Some(share)) => {
                (share * share * 40.0).sin().mul_add(0.5, 0.5).min(1.0)
            }
            _ => 0.0,
        };
        for (model, puppets) in &mut self.cargo {
            let own = world.parcels().iter().filter(|parcel| {
                let cargo = parcel
                    .sender
                    .and_then(|kind| game_sim::cargo(balance, kind));
                cargo == Some(model.as_str())
            });
            let poses = own.map(|parcel| {
                let waits =
                    !matches!(parcel.stage, Delivery::InTheAir(_)) || parcel.share().is_none();
                let state = [0.0, 0.0, 0.0, blink(parcel)];
                Pose::new(place(parcel, waits), Color::TRANSPARENT_BLACK, state)
            });
            puppets.show(&poses.collect::<Vec<_>>());
        }
        let age = self.age;
        let bags = world.bags().iter().map(|bag| {
            let hop = age.mul_add(3.0, bag.position.x).sin().mul_add(0.1, 0.12);
            let place = upright(ground(bag.position, hop), age * 1.4, BAG_SIZE);
            Pose::new(place, GOLD, [0.0; 4])
        });
        self.bags.show(&bags.collect::<Vec<_>>());
        let chests = world.chests().iter().map(|chest| {
            let hop = age.mul_add(4.0, chest.x).sin().abs() * 0.35;
            let place = upright(ground(*chest, hop), age * 1.1, CHEST_SIZE);
            Pose::new(place, GOLD, [0.0; 4])
        });
        self.chests.show(&chests.collect::<Vec<_>>());
    }
}
