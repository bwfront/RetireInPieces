//! What stays on the ground and hurts whoever stands in it.

use crate::Vec2;
use crate::impact::Field;
use crate::targets::Force;
use crate::world::World;

#[derive(Debug, Clone)]
pub struct Puddle {
    pub position: Vec2,
    pub radius: f32,
    /// Seconds until it is dry, and how long it lasts altogether.
    pub left: f32,
    pub seconds: f32,
    /// The damage is per second.
    pub(crate) force: Force,
    /// Seconds until it hurts again.
    delay: f32,
}

impl Puddle {
    pub(crate) const fn new(position: Vec2, radius: f32, force: Force) -> Self {
        Self {
            position,
            radius,
            left: 0.0,
            seconds: 0.0,
            force,
            delay: 0.0,
        }
    }

    pub(crate) const fn lasting(self, seconds: f32) -> Self {
        Self {
            left: seconds,
            seconds,
            ..self
        }
    }

    /// Adds it to the world. Pouring onto the same spot refills the old one.
    pub(crate) fn pour(self, world: &mut World) {
        let same = |old: &&mut Self| {
            old.force.owner == self.force.owner
                && old.position.distance(self.position) < self.radius * 0.5
        };
        if let Some(old) = world.puddles.iter_mut().find(same) {
            old.left = old.left.max(self.left);
            old.seconds = old.seconds.max(self.seconds);
            old.radius = old.radius.max(self.radius);
            old.force.damage = old.force.damage.max(self.force.damage);
        } else {
            world.puddles.push(self);
        }
    }
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    let interval = world.balance.mechanics.puddle_interval;
    let mut puddles = std::mem::take(&mut world.puddles);
    Field::with(world, |field| {
        puddles.retain_mut(|puddle| {
            puddle.left -= seconds;
            puddle.delay -= seconds;
            if puddle.delay <= 0.0 {
                puddle.delay += interval;
                let force = Force {
                    damage: puddle.force.damage * interval,
                    stun: 0.0,
                    ..puddle.force
                };
                for (id, _) in field.targets.standing_in(puddle.position, puddle.radius) {
                    field.targets.strike(id, Vec2::ZERO, &force);
                }
            }
            puddle.left > 0.0
        });
    });
    world.puddles = puddles;
}
