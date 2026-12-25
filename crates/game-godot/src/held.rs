//! What a weapon does at the end of its barrel: the flash, its light, and the glow while it charges.
//! The body in `figure` moves the weapon itself.

use godot::classes::light_3d::Param;
use godot::classes::{Node3D, OmniLight3D};
use godot::prelude::*;

use crate::batch::model;
use crate::looks::{Bit, Look, look};
use crate::space::random;

const FLASH_SECONDS: f32 = 0.05;
/// How far the light is in front of the barrel, and above it.
const LIGHT: Vector2 = Vector2::new(0.8, 0.5);

pub(crate) struct Held {
    parent: Gd<Node3D>,
    look: &'static Look,
    flash: Option<Gd<Node3D>>,
    glow: Gd<Node3D>,
    light: Gd<OmniLight3D>,
    flash_left: f32,
    /// How the flash of this shot is turned and how big it is.
    shape: (f32, f32),
    age: f32,
}

impl Held {
    /// Without a weapon at first. The parent must not move.
    pub(crate) fn new(parent: &Gd<Node3D>) -> Option<Self> {
        let mut parent = parent.clone();
        let mut glow = model(Bit::Spark.model())?;
        glow.set_visible(false);
        parent.add_child(&glow);
        let mut light = OmniLight3D::new_alloc();
        light.set_param(Param::RANGE, 8.0);
        light.set_param(Param::ENERGY, 0.0);
        parent.add_child(&light);
        Some(Self {
            parent,
            look: look(""),
            flash: None,
            glow,
            light,
            flash_left: 0.0,
            shape: (0.0, 1.0),
            age: 0.0,
        })
    }

    /// Another weapon is in the hands.
    pub(crate) fn hold(&mut self, weapon: &str) {
        if let Some(mut old) = self.flash.take() {
            old.queue_free();
        }
        self.look = look(weapon);
        self.flash_left = 0.0;
        let flash = (self.look.muzzle_size > 0.0).then(|| model(self.look.muzzle.model()));
        self.flash = flash.flatten().map(|mut flash| {
            flash.set_visible(false);
            self.parent.add_child(&flash);
            flash
        });
        self.light.set_color(self.look.light);
    }

    pub(crate) fn fire(&mut self) {
        self.flash_left = FLASH_SECONDS;
        self.shape = (random(0.0, 6.0), self.look.muzzle_size * random(0.75, 1.3));
    }

    /// `muzzle` is the end of the barrel, or `None` when nobody holds the weapon. `charge` goes from
    /// 0 to 1.
    pub(crate) fn update(&mut self, muzzle: Option<Transform3D>, charge: f32, seconds: f32) {
        self.age += seconds;
        self.flash_left -= seconds;
        let lit = self.flash_left > 0.0 && muzzle.is_some();
        let charging = charge > 0.05 && muzzle.is_some();
        self.glow.set_visible(charging);
        if let Some(flash) = &mut self.flash {
            flash.set_visible(lit);
        }
        let glare = if lit { self.look.glare } else { 0.0 };
        let glare = if charging {
            glare.max(charge * 5.0)
        } else {
            glare
        };
        self.light.set_param(Param::ENERGY, glare);
        let Some(muzzle) = muzzle else {
            return;
        };
        let place = |angle: f32, size: f32| {
            let shape = Basis::from_axis_angle(Vector3::BACK, angle)
                * Basis::from_scale(Vector3::splat(size));
            Transform3D::new(muzzle.basis * shape, muzzle.origin)
        };
        if charging {
            let nervous = (self.age * 45.0).sin().mul_add(0.15, 1.0);
            self.glow
                .set_transform(place(self.age * 9.0, charge * 2.2 * nervous));
        }
        if let Some(flash) = self.flash.as_mut().filter(|_| lit) {
            let (angle, size) = self.shape;
            flash.set_transform(place(angle, size));
        }
        let ahead = muzzle.basis * Vector3::BACK * LIGHT.x;
        self.light
            .set_position(muzzle.origin + ahead + Vector3::UP * LIGHT.y);
    }
}
