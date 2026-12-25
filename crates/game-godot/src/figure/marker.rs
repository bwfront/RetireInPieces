//! A ring on the ground in the color of the player, with a tip that shows where they aim.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{Mesh, MeshInstance3D, Node3D, PrismMesh, TorusMesh};
use godot::prelude::*;

use super::motion::{pitched, yawed};
use super::standout::pull_ring;
use crate::stage::flat_material;

/// In the order of the players. Gold and light blue belong to places on the ground.
pub(crate) const PLAYER_COLORS: [Color; 6] = [
    Color::from_rgb(1.0, 1.0, 1.0),
    Color::from_rgb(0.1, 0.45, 1.0),
    Color::from_rgb(1.0, 0.25, 0.6),
    Color::from_rgb(1.0, 0.5, 0.1),
    Color::from_rgb(0.6, 0.3, 1.0),
    Color::from_rgb(0.65, 1.0, 0.2),
];
const RADIUS: f32 = 0.84;
const WIDTH: f32 = 0.1;
/// Behind the color, so that it stands out from light and dark ground.
const RIM: f32 = 0.05;
const HEIGHT: f32 = 0.05;
const TIP: f32 = 0.3;

pub(super) struct Marker {
    node: Gd<Node3D>,
}

pub(crate) fn player_color(index: usize) -> Color {
    let color = PLAYER_COLORS.iter().cycle().nth(index);
    color.copied().unwrap_or(Color::WHITE)
}

impl Marker {
    pub(super) fn new(parent: &mut Gd<Node3D>, index: usize) -> Self {
        let color = player_color(index);
        let mut node = Node3D::new_alloc();
        let mut shadow = flat_material(Color::from_rgba(0.1, 0.04, 0.12, 0.45), true);
        let mut paint = flat_material(color, true);
        paint.set_render_priority(1);
        pull_ring(&mut shadow);
        pull_ring(&mut paint);
        for (material, rim, height) in [(shadow, RIM, 0.0), (paint, 0.0, 0.01)] {
            let mut ring = TorusMesh::new_gd();
            ring.set_inner_radius(RADIUS - WIDTH - rim);
            ring.set_outer_radius(RADIUS + rim);
            ring.set_rings(36);
            ring.set_ring_segments(4);
            let mut tip = PrismMesh::new_gd();
            tip.set_size(Vector3::new(
                f32::mul_add(rim, 3.0, TIP * 1.3),
                f32::mul_add(rim, 2.5, TIP),
                0.01,
            ));
            let ahead = Vector3::new(0.0, height, TIP.mul_add(0.5, RADIUS));
            let level = Basis::from_scale(Vector3::new(1.0, 0.1, 1.0));
            let flat = pitched(std::f32::consts::FRAC_PI_2);
            let shapes = [
                (ring.upcast::<Mesh>(), level, Vector3::UP * height),
                (tip.upcast::<Mesh>(), flat, ahead),
            ];
            for (mesh, turn, place) in shapes {
                let mut shape = MeshInstance3D::new_alloc();
                shape.set_mesh(&mesh);
                shape.set_material_override(&material);
                shape.set_transform(Transform3D::new(turn, place));
                shape.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                node.add_child(&shape);
            }
        }
        parent.add_child(&node);
        Self { node }
    }

    /// `size` is 1 around a pensioner and more where one is about to land.
    pub(super) fn show(&mut self, place: Option<(Vector3, f32, f32)>) {
        self.node.set_visible(place.is_some());
        if let Some((ground, aim, size)) = place {
            let basis = yawed(aim).scaled(Vector3::new(size, 1.0, size));
            let place = Vector3::new(ground.x, HEIGHT, ground.z);
            self.node.set_transform(Transform3D::new(basis, place));
        }
    }
}
