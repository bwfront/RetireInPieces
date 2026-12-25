//! What can be used or picked up: places, medicine, and the bomb.

use game_sim::{Stage, World};
use godot::classes::{Mesh, TorusMesh};
use godot::prelude::*;

use crate::batch::{Batch, mesh};
use crate::space::{ground, upright};
use crate::stage::flat_material;

pub(crate) struct Things {
    rings: Batch,
    /// Where someone has to wait.
    queues: Batch,
    pills: Batch,
    bombs: Batch,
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

impl Things {
    pub(crate) fn new(root: &mut Gd<Node3D>) -> Option<Self> {
        Some(Self {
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
            pills: Batch::new(root, &mesh("pills")?, 120, true),
            bombs: Batch::new(root, &mesh("bomb")?, 8, true),
            age: 0.0,
        })
    }

    pub(crate) fn draw(&mut self, world: &World, seconds: f32) {
        self.age += seconds;
        let mission = world.mission();
        let pulse = (self.age * 3.0).sin().mul_add(0.05, 1.0);
        let reach = world.balance().mission.use_radius * pulse;
        let open = mission.spots.iter().filter(|spot| mission.is_open(spot));
        self.rings.show(open.map(|spot| {
            let flat = Basis::from_scale(Vector3::new(reach, 0.4, reach));
            Transform3D::new(flat, ground(spot.position, 0.06))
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
    }
}
