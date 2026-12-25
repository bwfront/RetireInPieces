//! The weapon in the hands: recoil, muzzle flash, swings, and the glow while it charges.

use game_data::Weapon;
use game_sim::Player;
use godot::classes::light_3d::Param;
use godot::classes::{Node3D, OmniLight3D};
use godot::prelude::*;

use crate::batch::model;
use crate::figure::BARREL_HEIGHT;
use crate::looks::{Bit, Look, look};
use crate::space::{ease, random};

const FLASH_SECONDS: f32 = 0.045;
/// How fast the weapon returns to its place.
const RETURN_SPEED: f32 = 13.0;
const SWING_SECONDS: f32 = 0.16;
/// How far a swing or a throw turns the weapon to each side, in radians.
const SWING_ANGLE: f32 = 1.7;
/// Where the barrel ends in the model, in meters.
const BARREL_END: f32 = 1.38;

struct Item {
    id: String,
    node: Gd<Node3D>,
    flash: Option<Gd<Node3D>>,
    look: &'static Look,
    /// Moves with the arm instead of kicking back.
    swings: bool,
}

pub(crate) struct Held {
    parent: Gd<Node3D>,
    item: Option<Item>,
    glow: Gd<Node3D>,
    light: Gd<OmniLight3D>,
    flash_left: f32,
    /// Meters the weapon still sits too far back.
    back: f32,
    /// From 1, right after the swing began, to 0.
    swing: f32,
    /// Every other swing comes from the left.
    left: bool,
    charge: f32,
    age: f32,
}

impl Held {
    pub(crate) fn new(parent: &Gd<Node3D>) -> Option<Self> {
        let mut parent = parent.clone();
        let mut glow = model(Bit::Spark.model())?;
        glow.set_position(Vector3::new(0.0, BARREL_HEIGHT, BARREL_END));
        glow.set_visible(false);
        parent.add_child(&glow);
        let mut light = OmniLight3D::new_alloc();
        light.set_position(Vector3::new(0.0, 1.5, 2.2));
        light.set_param(Param::RANGE, 8.0);
        light.set_param(Param::ENERGY, 0.0);
        parent.add_child(&light);
        Some(Self {
            parent,
            item: None,
            glow,
            light,
            flash_left: 0.0,
            back: 0.0,
            swing: 0.0,
            left: false,
            charge: 0.0,
            age: 0.0,
        })
    }

    /// Puts another weapon into the hands.
    fn hold(&mut self, weapon: &Weapon) {
        if self.item.as_ref().is_some_and(|item| item.id == weapon.id) {
            return;
        }
        if let Some(mut old) = self.item.take() {
            if let Some(mut flash) = old.flash {
                flash.queue_free();
            }
            old.node.queue_free();
        }
        let look = look(&weapon.id);
        let Some(node) = model(&format!("weapon_{}", weapon.id)) else {
            return;
        };
        self.parent.add_child(&node);
        let flash = (look.muzzle_size > 0.0).then(|| model(look.muzzle.model()));
        let flash = flash.flatten().map(|mut flash| {
            flash.set_position(Vector3::new(0.0, BARREL_HEIGHT, BARREL_END));
            flash.set_visible(false);
            self.parent.add_child(&flash);
            flash
        });
        self.light.set_color(look.light);
        self.item = Some(Item {
            id: weapon.id.clone(),
            node,
            flash,
            look,
            swings: look.recoil <= 0.0,
        });
    }

    pub(crate) fn advance(&mut self, player: &Player) {
        self.hold(&player.loadout.weapon);
        self.charge = player.arms.charge;
    }

    pub(crate) fn fire(&mut self) {
        let Some(item) = &mut self.item else {
            return;
        };
        self.flash_left = FLASH_SECONDS;
        self.back = self.back.max(item.look.recoil);
        if item.swings {
            self.swing = 1.0;
            self.left = !self.left;
        }
        if let Some(flash) = &mut item.flash {
            flash.set_rotation(Vector3::new(0.0, 0.0, random(0.0, 6.0)));
            flash.set_scale(Vector3::splat(item.look.muzzle_size * random(0.75, 1.3)));
        }
    }

    /// How far the shot pushes the whole body back, in radians.
    pub(crate) fn lean(&self) -> f32 {
        self.back * -0.4
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        self.age += seconds;
        self.back *= 1.0 - ease(RETURN_SPEED, seconds);
        self.swing = (self.swing - seconds / SWING_SECONDS).max(0.0);
        self.flash_left -= seconds;
        let lit = self.flash_left > 0.0;
        let charging = self.charge > 0.05;
        self.glow.set_visible(charging);
        if charging {
            let nervous = (self.age * 45.0).sin().mul_add(0.15, 1.0);
            self.glow
                .set_scale(Vector3::splat(self.charge * 2.2 * nervous));
            self.glow
                .set_rotation(Vector3::new(0.0, 0.0, self.age * 9.0));
        }
        let Some(item) = &mut self.item else {
            return;
        };
        if let Some(flash) = &mut item.flash {
            flash.set_visible(lit);
        }
        let glare = if lit { item.look.glare } else { 0.0 };
        self.light
            .set_param(Param::ENERGY, glare.max(self.charge * 5.0));
        // A swing starts far out on one side and slows down on the other.
        let side = if self.left { 1.0 } else { -1.0 };
        let turn = if self.swing > 0.0 {
            side * SWING_ANGLE * self.swing.mul_add(2.0, -1.0)
        } else {
            0.0
        };
        let shiver = self.charge * random(-0.03, 0.03);
        let basis = Basis::from_euler(
            EulerOrder::YXZ,
            Vector3::new(self.back * -0.5, turn + shiver, 0.0),
        );
        item.node.set_transform(Transform3D::new(
            basis,
            Vector3::new(shiver, self.back * 0.15, -self.back),
        ));
    }
}
