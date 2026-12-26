//! Short-lived things that only look good: sparks, wrecks, fireballs, and stains.

use game_sim::Vec2;
use godot::prelude::*;

use crate::batch::{Batch, mesh};
use crate::space::{ground, random};

const GRAVITY: f32 = 22.0;
/// How small pieces are right at the feet of the player, and how far that reaches.
const CALM_SIZE: f32 = 0.35;
const CALM_REACH: f32 = 3.2;

/// How large a piece is at this distance from the feet of the player: nobody should lose sight of
/// themselves behind their own sparks.
fn calmed(distance: f32) -> f32 {
    let share = (distance / CALM_REACH).min(1.0);
    (1.0 - CALM_SIZE).mul_add(share * share, CALM_SIZE)
}

/// One flying or fading piece.
#[derive(Clone)]
pub(crate) struct Piece {
    pub(crate) position: Vector3,
    pub(crate) velocity: Vector3,
    pub(crate) turn: Basis,
    /// Axis times radians per second.
    pub(crate) spin: Vector3,
    pub(crate) life: f32,
    /// Size at the start and at the end of its life.
    pub(crate) size: (f32, f32),
    pub(crate) falls: bool,
    /// Its size tells something, so it is the same everywhere.
    pub(crate) shows_reach: bool,
    age: f32,
}

impl Piece {
    pub(crate) fn new(position: Vector3, life: f32, size: (f32, f32)) -> Self {
        Self {
            position,
            velocity: Vector3::ZERO,
            turn: Basis::from_axis_angle(Vector3::UP, random(0.0, std::f32::consts::TAU)),
            spin: Vector3::ZERO,
            life,
            size,
            falls: false,
            shows_reach: false,
            age: 0.0,
        }
    }

    fn update(&mut self, seconds: f32) -> bool {
        self.age += seconds;
        if self.falls {
            self.velocity.y = GRAVITY.mul_add(-seconds, self.velocity.y);
        }
        self.position += self.velocity * seconds;
        if self.falls && self.position.y < 0.15 {
            self.position.y = 0.15;
            self.velocity = Vector3::new(
                self.velocity.x * 0.55,
                self.velocity.y.abs() * 0.35,
                self.velocity.z * 0.55,
            );
            self.spin *= 0.5;
        }
        let speed = self.spin.length();
        if speed > 0.01 {
            self.turn = Basis::from_axis_angle(self.spin / speed, speed * seconds) * self.turn;
        }
        self.age < self.life
    }

    fn place(&self, calm: Option<Vec2>) -> Transform3D {
        let share = self.age / self.life;
        // Grow fast, then vanish in the last quarter.
        let grown = 1.0 - (1.0 - share).powi(3);
        let fade = ((1.0 - share) * 4.0).min(1.0);
        let size = (self.size.1 - self.size.0).mul_add(grown, self.size.0) * fade;
        let here = Vec2::new(self.position.x, -self.position.z);
        let calm = calm.filter(|_| !self.shows_reach);
        let size = size * calm.map_or(1.0, |feet| calmed(feet.distance(here)));
        Transform3D::new(
            self.turn.scaled(Vector3::splat(size.max(0.001))),
            self.position,
        )
    }
}

pub(crate) struct Layer {
    batch: Batch,
    pieces: Vec<Piece>,
    limit: usize,
    /// How many of the new pieces appear at all, from 0 to 1.
    pub(crate) amount: f32,
    /// Where the local player stands, if pieces are smaller there.
    pub(crate) calm: Option<Vec2>,
}

impl Layer {
    pub(crate) fn new(
        parent: &mut Gd<Node3D>,
        model: &str,
        limit: u8,
        shadow: bool,
    ) -> Option<Self> {
        Some(Self {
            batch: Batch::new(parent, &mesh(model)?, i32::from(limit), shadow),
            pieces: Vec::new(),
            limit: usize::from(limit),
            amount: 1.0,
            calm: None,
        })
    }

    /// Adds a piece. The oldest one makes room when there are too many.
    pub(crate) fn add(&mut self, piece: Piece) {
        if self.amount < 1.0 && random(0.0, 1.0) >= self.amount {
            return;
        }
        if self.pieces.len() >= self.limit {
            self.pieces.remove(0);
        }
        self.pieces.push(piece);
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        self.pieces.retain_mut(|piece| piece.update(seconds));
        let calm = self.calm;
        self.batch
            .show(self.pieces.iter().map(|piece| piece.place(calm)));
    }
}

pub(crate) struct Effects {
    pub(crate) sparks: Layer,
    pub(crate) blasts: Layer,
    pub(crate) puffs: Layer,
    pub(crate) stains: Layer,
}

impl Effects {
    pub(crate) fn new(parent: &mut Gd<Node3D>) -> Option<Self> {
        Some(Self {
            sparks: Layer::new(parent, "flash", 120, false)?,
            blasts: Layer::new(parent, "blast", 24, false)?,
            puffs: Layer::new(parent, "puff_light", 80, false)?,
            stains: Layer::new(parent, "splat", 30, false)?,
        })
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        for layer in [
            &mut self.sparks,
            &mut self.blasts,
            &mut self.puffs,
            &mut self.stains,
        ] {
            layer.update(seconds);
        }
    }

    /// Fireballs and stains always appear: they show what is dangerous.
    pub(crate) const fn set_amount(&mut self, share: f32) {
        self.sparks.amount = share;
        self.puffs.amount = share;
    }

    /// A fireball.
    pub(crate) fn blast(&mut self, position: Vec2, radius: f32, life: f32) {
        let size = radius / 2.4;
        let piece = Piece::new(ground(position, 0.0), life, (size * 0.3, size));
        self.blasts.add(piece);
        self.dust(ground(position, 1.0), 5, 0.6);
    }

    /// Small clouds drifting apart.
    pub(crate) fn dust(&mut self, position: Vector3, count: u8, size: f32) {
        for _ in 0..count {
            let mut piece = Piece::new(position, random(0.35, 0.7), (size * 0.4, size));
            piece.velocity = Vector3::new(random(-2.5, 2.5), random(0.4, 2.0), random(-2.5, 2.5));
            self.puffs.add(piece);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CALM_REACH, calmed};

    #[test]
    fn it_is_calm_around_the_feet() {
        assert!(calmed(0.0) < 0.5);
        assert!(calmed(1.0) < calmed(2.0));
        assert!((calmed(CALM_REACH) - 1.0).abs() < 1.0e-5);
        assert!((calmed(100.0) - 1.0).abs() < 1.0e-5);
    }
}
