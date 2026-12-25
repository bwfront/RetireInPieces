//! Draws many copies of one model at once.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{Mesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node, PackedScene};
use godot::prelude::*;

pub(crate) struct Batch {
    copies: Gd<MultiMesh>,
    capacity: i32,
    used: i32,
}

impl Batch {
    pub(crate) fn new(
        parent: &mut Gd<Node3D>,
        mesh: &Gd<Mesh>,
        capacity: i32,
        shadow: bool,
    ) -> Self {
        let mut copies = MultiMesh::new_gd();
        copies.set_transform_format(TransformFormat::TRANSFORM_3D);
        copies.set_mesh(mesh);
        copies.set_instance_count(capacity);
        copies.set_visible_instance_count(0);
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&copies);
        // The copies are everywhere, so culling the batch as a whole only causes pop-in.
        node.set_custom_aabb(Aabb::new(
            Vector3::new(-300.0, -10.0, -300.0),
            Vector3::new(600.0, 120.0, 600.0),
        ));
        if !shadow {
            node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        }
        parent.add_child(&node);
        Self {
            copies,
            capacity,
            used: 0,
        }
    }

    /// Replaces all copies. Those beyond the capacity are left out.
    pub(crate) fn show(&mut self, places: impl Iterator<Item = Transform3D>) {
        self.used = 0;
        for place in places {
            if self.used == self.capacity {
                break;
            }
            self.copies.set_instance_transform(self.used, place);
            self.used += 1;
        }
        self.copies.set_visible_instance_count(self.used);
    }
}

/// Loads a generated model as a scene.
pub(crate) fn model(name: &str) -> Option<Gd<Node3D>> {
    let path = format!("res://assets/models/{name}.glb");
    let scene = try_load::<PackedScene>(&path).ok()?;
    scene.try_instantiate_as::<Node3D>()
}

/// Loads the mesh of a generated model.
pub(crate) fn mesh(name: &str) -> Option<Gd<Mesh>> {
    fn find(node: &Gd<Node>) -> Option<Gd<Mesh>> {
        if let Ok(instance) = node.clone().try_cast::<MeshInstance3D>() {
            return instance.get_mesh();
        }
        node.get_children()
            .iter_shared()
            .find_map(|child| find(&child))
    }
    let node = model(name)?.upcast::<Node>();
    let mesh = find(&node);
    node.free();
    mesh
}
