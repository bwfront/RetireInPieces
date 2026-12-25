//! Pension points: coins that lie around, glitter, and fly to whoever comes close.

use game_sim::{Vec2, World};
use godot::classes::base_material_3d::Feature;
use godot::classes::{CylinderMesh, Mesh, StandardMaterial3D};
use godot::prelude::*;

use crate::batch::{Batch, mesh};
use crate::space::{ground, upright};
use crate::things::ring_mesh;

/// Coins on the ground, and those in the air.
const MOST: i32 = 400;
const HEIGHT: f32 = 0.55;
/// Coins that fly tumble faster.
const TURNS: f32 = 3.4;
const FLYING_TURNS: f32 = 16.0;

/// A kind of coin: from which worth on, its color, its size, and how much it shines.
const KINDS: [(u32, Color, f32, f32); 4] = [
    (0, Color::from_rgb(1.0, 0.5, 0.06), 0.33, 0.25),
    (4, Color::from_rgb(1.0, 0.74, 0.05), 0.43, 0.35),
    (15, Color::from_rgb(0.05, 0.62, 1.0), 0.54, 0.5),
    (60, Color::from_rgb(0.95, 0.12, 0.7), 0.7, 0.7),
];

pub(crate) struct Points {
    /// In the order of `KINDS`.
    coins: Vec<Batch>,
    magnets: Batch,
    rings: Batch,
    age: f32,
}

fn coin(color: Color, size: f32, shine: f32) -> Gd<Mesh> {
    let mut material = StandardMaterial3D::new_gd();
    material.set_albedo(color);
    material.set_metallic(0.3);
    material.set_roughness(0.35);
    material.set_feature(Feature::EMISSION, true);
    material.set_emission(color);
    material.set_emission_energy_multiplier(shine);
    let mut coin = CylinderMesh::new_gd();
    coin.set_top_radius(size);
    coin.set_bottom_radius(size);
    coin.set_height(size * 0.32);
    coin.set_radial_segments(12);
    coin.set_rings(1);
    coin.set_material(&material);
    coin.upcast()
}

/// Which kind of coin this much is worth.
fn kind(worth: u32) -> usize {
    let better = KINDS.iter().skip(1);
    better.take_while(|(from, ..)| worth >= *from).count()
}

impl Points {
    pub(crate) fn new(parent: &mut Gd<Node3D>) -> Option<Self> {
        let coins = KINDS.iter().map(|(_, color, size, shine)| {
            Batch::new(parent, &coin(*color, *size, *shine), MOST, false)
        });
        let ring = ring_mesh(Color::from_rgba(1.0, 0.25, 0.3, 0.9), 0.84);
        Some(Self {
            coins: coins.collect(),
            magnets: Batch::new(parent, &mesh("magnet")?, 24, true),
            rings: Batch::new(parent, &ring, 24, false),
            age: 0.0,
        })
    }

    /// `behind` is how many seconds the picture is behind the simulation.
    pub(crate) fn draw(&mut self, world: &World, behind: f32, seconds: f32) {
        self.age += seconds;
        let speed = world.balance().growth.points.fly_speed;
        for (index, batch) in self.coins.iter_mut().enumerate() {
            let points = world.points().iter();
            let points = points.filter(|point| kind(point.worth) == index);
            batch.show(points.map(|point| {
                let target = point.to.and_then(|index| world.players().get(index));
                let place = target.map_or(point.position, |player| {
                    let way = (player.position - point.position).direction();
                    point.position - way.unwrap_or_default() * (speed * behind)
                });
                coin_at(place, target.is_some(), self.age)
            }));
        }
        let hop = (self.age * 3.0).sin().abs() * 0.3;
        let places = world.magnets().iter();
        self.magnets
            .show(places.map(|place| upright(ground(*place, 0.2 + hop), self.age * 2.0, 1.5)));
        let pulse = (self.age * 5.0).sin().mul_add(0.18, 1.3);
        let flat = Basis::from_scale(Vector3::new(pulse, 0.5, pulse));
        let places = world.magnets().iter();
        self.rings
            .show(places.map(|place| Transform3D::new(flat, ground(*place, 0.08))));
    }
}

/// A coin stands on its edge and turns.
fn coin_at(place: Vec2, is_flying: bool, age: f32) -> Transform3D {
    // Neighbors do not turn in step.
    let phase = place.x.mul_add(1.7, place.y * 2.3);
    let speed = if is_flying { FLYING_TURNS } else { TURNS };
    let hop = if is_flying {
        0.45
    } else {
        age.mul_add(2.6, phase).sin() * 0.09
    };
    let stand = Basis::from_axis_angle(Vector3::RIGHT, std::f32::consts::FRAC_PI_2 * 0.72);
    let turn = Basis::from_axis_angle(Vector3::UP, age.mul_add(speed, phase));
    Transform3D::new(turn * stand, ground(place, HEIGHT + hop))
}

#[cfg(test)]
mod tests {
    use super::kind;

    #[test]
    fn more_points_look_better() {
        let kinds = [1, 3, 4, 14, 15, 60, 5000].map(kind);
        assert_eq!(kinds, [0, 0, 1, 1, 2, 3, 3]);
    }
}
