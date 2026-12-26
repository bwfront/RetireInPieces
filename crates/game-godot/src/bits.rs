//! The small pieces that weapons leave in the air and on the ground.

use game_sim::Vec2;
use godot::prelude::*;

use crate::effects::{Layer, Piece};
use crate::looks::Bit;
use crate::space::{ground, random, yaw};

/// At most this many of each kind.
const MOST: u8 = 160;
/// Feathers are this much slower than everything else.
const DRAG_OF_FEATHERS: f32 = 0.35;
/// Waves that make a full circle.
const WAVES_AROUND: u8 = 6;

pub(crate) struct Bits {
    /// In the order of `Bit::ALL`.
    layers: Vec<Layer>,
}

impl Bits {
    pub(crate) fn new(parent: &mut Gd<Node3D>) -> Option<Self> {
        let layers = Bit::ALL.iter();
        let layers = layers.map(|bit| Layer::new(parent, bit.model(), MOST, false));
        Some(Self {
            layers: layers.collect::<Option<Vec<_>>>()?,
        })
    }

    /// How many pieces appear, from 0 to 1.
    pub(crate) fn set_amount(&mut self, share: f32) {
        for layer in &mut self.layers {
            layer.amount = share;
        }
    }

    /// Around this place, everything except for swings and waves is smaller.
    pub(crate) fn set_calm(&mut self, feet: Vec2) {
        for layer in &mut self.layers {
            layer.calm = Some(feet);
        }
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        for layer in &mut self.layers {
            layer.update(seconds);
        }
    }

    pub(crate) fn add(&mut self, bit: Bit, piece: Piece) {
        if let Some(layer) = self.layers.get_mut(bit as usize) {
            layer.add(piece);
        }
    }

    /// One piece that stays where it is and grows to this size.
    pub(crate) fn pop(&mut self, bit: Bit, position: Vector3, size: f32) {
        let (life, _) = bit.life();
        self.add(bit, Piece::new(position, life, (size * 0.5, size)));
    }

    /// Pieces that fly off, mostly in one direction.
    pub(crate) fn burst(&mut self, bit: Bit, position: Vector3, push: Vec2, count: u8, size: f32) {
        let (life, falls) = bit.life();
        for _ in 0..count {
            let size = size * bit.unit() * random(0.7, 1.3);
            // A feather takes its time, a tooth does not.
            let drag = if bit == Bit::Plume {
                DRAG_OF_FEATHERS
            } else {
                1.0
            };
            let mut piece = Piece::new(position, life * random(0.7, 1.2), (size, size * 0.8));
            piece.velocity = (ground(push * random(0.5, 1.1), 0.0)
                + Vector3::new(
                    random(-3.5, 3.5),
                    if falls {
                        random(2.5, 7.0)
                    } else {
                        random(-0.4, 2.4)
                    },
                    random(-3.5, 3.5),
                ))
                * drag;
            piece.spin =
                Vector3::new(random(-9.0, 9.0), random(-9.0, 9.0), random(-9.0, 9.0)) * drag;
            piece.falls = falls;
            self.add(bit, piece);
        }
    }

    /// Something flat that faces a direction and grows from its origin, like a swing.
    pub(crate) fn sweep(&mut self, bit: Bit, position: Vector3, facing: Vec2, reach: f32) {
        let (life, _) = bit.life();
        let mut piece = Piece::new(position, life, (reach * 0.55, reach));
        piece.turn = Basis::from_axis_angle(Vector3::UP, yaw(facing));
        piece.shows_reach = true;
        self.add(bit, piece);
    }

    /// Waves in all directions.
    pub(crate) fn ring(&mut self, center: Vec2, reach: f32) {
        for index in 0..WAVES_AROUND {
            let angle = std::f32::consts::TAU * f32::from(index) / f32::from(WAVES_AROUND);
            let facing = Vec2::new(angle.cos(), angle.sin());
            self.sweep(Bit::Wave, ground(center, 0.5), facing, reach);
        }
    }

    /// Lightning between two points.
    pub(crate) fn zap(&mut self, from: Vec2, to: Vec2, height: f32) {
        let (life, _) = Bit::Zap.life();
        let mut piece = Piece::new(ground(from, height), life, (1.0, 1.0));
        let length = from.distance(to).max(0.2);
        let facing = Basis::from_axis_angle(Vector3::UP, yaw(to - from));
        // Some bolts are mirrored, so that they do not all look alike.
        let side = if random(0.0, 1.0) < 0.5 { 1.8 } else { -1.8 };
        piece.shows_reach = true;
        piece.turn = facing * Basis::from_scale(Vector3::new(side, 1.8, length));
        self.add(Bit::Zap, piece);
    }
}
