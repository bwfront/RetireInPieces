//! What happens to enemies after their death. Only for the eye: the simulation has forgotten them.

use game_sim::Vec2;
use godot::prelude::*;

use super::looks::{Death, Look};
use super::puppets::Pose;
use crate::effects::Effects;
use crate::space::{ground, random, yaw};

const GRAVITY: f32 = 22.0;
/// Falling over takes this long.
const TOPPLE_SECONDS: f32 = 0.38;
const FLEE_SPEED: f32 = 11.0;
const NONE: Color = Color::TRANSPARENT_BLACK;

/// A dead enemy, or one that runs home to its owner.
pub(super) struct Remains {
    pub(super) kind: usize,
    death: Death,
    place: Vector3,
    velocity: Vector3,
    facing: f32,
    tilt: Basis,
    /// Axis times radians per second.
    spin: Vector3,
    size: f32,
    age: f32,
    life: f32,
    tint: Color,
    /// Seconds until it blows up. It swells until then.
    swells: f32,
    phase: f32,
}

/// What is known about someone at the moment of death.
pub(super) struct Last {
    pub(super) kind: usize,
    pub(super) position: Vec2,
    pub(super) velocity: Vec2,
    pub(super) facing: f32,
    pub(super) size: f32,
    pub(super) phase: f32,
    pub(super) tint: Option<Color>,
    pub(super) swells: f32,
}

impl Remains {
    pub(super) fn new(last: &Last, look: &Look, effects: &mut Effects) -> Self {
        let place = ground(last.position, look.height);
        let push = ground(last.velocity * 0.5, 0.0);
        let mut remains = Self {
            kind: last.kind,
            death: look.death,
            place,
            velocity: push,
            facing: last.facing,
            tilt: Basis::IDENTITY,
            spin: Vector3::ZERO,
            size: last.size,
            age: 0.0,
            life: random(1.6, 2.4),
            tint: last.tint.unwrap_or(NONE),
            swells: last.swells,
            phase: last.phase,
        };
        if last.swells > 0.0 {
            remains.velocity = Vector3::ZERO;
            remains.life = last.swells;
            return remains;
        }
        match look.death {
            Death::Tumble => {
                // Heavy things do not fly as high.
                let lift = random(5.0, 9.0) / last.size.max(1.0);
                remains.velocity += Vector3::new(random(-3.0, 3.0), lift, random(-3.0, 3.0));
                remains.spin =
                    Vector3::new(random(-9.0, 9.0), random(-6.0, 6.0), random(-9.0, 9.0));
                effects.dust(place + Vector3::UP * 0.5, 2, 0.3);
            }
            Death::Topple => {
                // Falls the way the shots pushed, on its back.
                if last.velocity.length() > 1.0 {
                    remains.facing = yaw(last.velocity * -1.0);
                }
                remains.velocity = push + Vector3::UP * 3.0;
            }
            Death::Burst => {
                effects.dust(place, 5, 0.3);
                remains.life = 0.5;
                remains.velocity = push + Vector3::UP * 4.0;
                remains.spin = Vector3::new(random(-14.0, 14.0), 0.0, random(-14.0, 14.0));
            }
            Death::Flee => {
                remains.life = 1.7;
                let away = last.velocity.direction().unwrap_or(Vec2::AHEAD);
                remains.facing = yaw(away);
                remains.velocity = ground(away * FLEE_SPEED, 0.0);
                effects.dust(place + Vector3::UP * 0.2, 4, 0.35);
            }
            Death::Fall => {
                remains.life = 1.3;
                remains.spin = Vector3::new(1.5, random(12.0, 18.0), 0.0);
                effects.dust(place, 3, 0.35);
            }
        }
        remains
    }

    /// Returns whether there is still something to see.
    pub(super) fn update(&mut self, seconds: f32) -> bool {
        self.age += seconds;
        if self.swells > 0.0 {
            return self.age < self.life;
        }
        if self.death == Death::Flee {
            self.phase = seconds.mul_add(4.5, self.phase).fract();
        } else {
            self.velocity.y = GRAVITY.mul_add(-seconds, self.velocity.y);
        }
        self.place += self.velocity * seconds;
        if self.place.y < 0.0 {
            self.place.y = 0.0;
            self.velocity = Vector3::new(
                self.velocity.x * 0.5,
                self.velocity.y.abs() * 0.3,
                self.velocity.z * 0.5,
            );
            self.spin *= 0.5;
        }
        let speed = self.spin.length();
        if speed > 0.01 {
            self.tilt = Basis::from_axis_angle(self.spin / speed, speed * seconds) * self.tilt;
        }
        self.age < self.life
    }

    pub(super) fn pose(&self) -> Pose {
        let facing = Basis::from_axis_angle(Vector3::UP, self.facing);
        let left = ((1.0 - self.age / self.life) * 5.0).clamp(0.001, 1.0);
        let share = (self.age / self.life).clamp(0.0, 1.0);
        if self.swells > 0.0 {
            let size = self.size * (share * share).mul_add(0.5, 1.0);
            let blink = (share * share * 45.0).sin().max(0.0);
            let basis = facing.scaled(Vector3::splat(size));
            let state = [self.phase, 0.0, 1.0, blink];
            return Pose::new(Transform3D::new(basis, self.place), self.tint, state);
        }
        let (tilt, state) = match self.death {
            Death::Topple => {
                let fallen = (self.age / TOPPLE_SECONDS).min(1.0);
                let back = fallen * fallen * std::f32::consts::FRAC_PI_2;
                let tilt = Basis::from_axis_angle(Vector3::LEFT, back);
                // The legs still run for a moment.
                let phase = self.age.mul_add(3.0, self.phase).fract();
                (tilt, [phase, 1.0 - share, 0.0, 0.0])
            }
            Death::Flee => (Basis::IDENTITY, [self.phase, 1.0, 0.0, 0.0]),
            _ => (self.tilt, [self.phase, 0.0, -1.0, 0.0]),
        };
        let basis = (facing * tilt).scaled(Vector3::splat(self.size * left));
        Pose::new(Transform3D::new(basis, self.place), self.tint, state)
    }
}
