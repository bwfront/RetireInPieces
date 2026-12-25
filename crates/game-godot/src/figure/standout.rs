//! Keeps the pensioners visible, whatever is above, in front of, or around them: they are drawn on
//! top of everything, with an outline in their color.

use godot::classes::base_material_3d::{Flags, StencilCompare, StencilFlags, StencilMode};
use godot::classes::{MeshInstance3D, Shader, ShaderMaterial, StandardMaterial3D};
use godot::prelude::*;

/// So much closer to the camera than they are, as a share of the distance. Trees do not get this
/// close. Whatever belongs to the same person keeps its order.
const NEARNESS: f32 = 0.5;
/// The ring on the ground is on top of everything, too, but below the feet.
const RING_NEARNESS: f32 = 0.56;
/// The outline and the dark rim around it, in meters. Both come after the warnings on the ground.
const OUTLINE: (f32, i32) = (0.07, 3);
const RIM: (f32, i32) = (0.12, 2);
const DARK: Color = Color::from_rgb(0.1, 0.04, 0.12);
/// What the outline must not cover has this number in the stencil buffer.
const PERSON: i32 = 1;

fn pull(material: &mut Gd<StandardMaterial3D>, nearness: f32) {
    material.set_flag(Flags::USE_Z_CLIP_SCALE, nearness < 1.0);
    material.set_z_clip_scale(nearness);
}

/// Draws a color on top of what [`stand_out`] draws, or where it belongs.
pub(super) fn pull_paint(material: &mut Gd<StandardMaterial3D>, stands_out: bool) {
    pull(material, if stands_out { NEARNESS } else { 1.0 });
}

pub(super) fn pull_ring(material: &mut Gd<StandardMaterial3D>) {
    pull(material, RING_NEARNESS);
}

/// The same part once more, `width` larger on all sides.
fn outline(
    shader: &Gd<Shader>,
    part: Aabb,
    color: Color,
    (width, order): (f32, i32),
) -> Gd<ShaderMaterial> {
    let half = part.size * 0.5;
    let half = half.coord_max(Vector3::splat(0.001));
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(shader);
    material.set_render_priority(order);
    let values = [
        ("color", color.to_variant()),
        ("width", width.to_variant()),
        ("middle", part.center().to_variant()),
        ("half_size", half.to_variant()),
        ("nearness", NEARNESS.to_variant()),
    ];
    for (name, value) in values {
        material.set_shader_parameter(name, &value);
    }
    material
}

/// Every surface gets its own material, because the models share theirs with everybody else.
pub(super) fn stand_out(meshes: Vec<Gd<MeshInstance3D>>, color: Color) {
    let Ok(shader) = try_load::<Shader>("res://shaders/outline.gdshader") else {
        return;
    };
    for mut mesh in meshes {
        let part = mesh.get_aabb();
        let mut rim = outline(&shader, part, DARK, RIM);
        rim.set_next_pass(&outline(&shader, part, color, OUTLINE));
        for surface in 0..mesh.get_surface_override_material_count() {
            let material = mesh.get_active_material(surface);
            let copy = material.map(|material| material.duplicate_resource());
            let copy = copy.and_then(|copy| copy.try_cast::<StandardMaterial3D>().ok());
            let Some(mut material) = copy else {
                continue;
            };
            material.set_stencil_mode(StencilMode::CUSTOM);
            material.set_stencil_flags(StencilFlags::WRITE.ord());
            material.set_stencil_compare(StencilCompare::ALWAYS);
            material.set_stencil_reference(PERSON);
            material.set_next_pass(&rim);
            pull(&mut material, NEARNESS);
            mesh.set_surface_override_material(surface, &material);
        }
    }
}

/// The dead are part of the landscape.
pub(super) fn blend_in(meshes: Vec<Gd<MeshInstance3D>>) {
    for mut mesh in meshes {
        for surface in 0..mesh.get_surface_override_material_count() {
            mesh.set_surface_override_material(surface, Gd::null_arg());
        }
    }
}
