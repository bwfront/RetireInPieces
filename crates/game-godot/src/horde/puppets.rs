//! Draws many copies of one model whose limbs a shader moves.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, BaseMaterial3D, Mesh, MultiMesh, MultiMeshInstance3D, Shader, ShaderMaterial,
};
use godot::prelude::*;

use crate::batch::mesh;

/// Numbers per copy: the transform, a color, and what the shader wants to know.
const STRIDE: usize = 20;
const FEWEST: usize = 16;

/// One copy.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub(super) place: Transform3D,
    /// The alpha value is the strength of the color.
    pub(super) tint: Color,
    /// See the shader.
    pub(super) state: [f32; 4],
}

impl Pose {
    pub(super) const fn new(place: Transform3D, tint: Color, state: [f32; 4]) -> Self {
        Self { place, tint, state }
    }

    /// In the order of the buffer of a multimesh: rows first.
    const fn numbers(&self) -> [f32; STRIDE] {
        let Transform3D { basis, origin } = self.place;
        let [a, b, c] = basis.rows;
        let Color {
            r,
            g,
            b: blue,
            a: alpha,
        } = self.tint;
        let [phase, speed, act, hit] = self.state;
        [
            a.x, a.y, a.z, origin.x, b.x, b.y, b.z, origin.y, c.x, c.y, c.z, origin.z, r, g, blue,
            alpha, phase, speed, act, hit,
        ]
    }
}

pub(super) struct Puppets {
    copies: Gd<MultiMesh>,
    capacity: usize,
    numbers: Vec<f32>,
}

/// A material with one of the shaders in `godot/shaders/`.
pub(super) fn material(shader: &str) -> Option<Gd<ShaderMaterial>> {
    let shader = try_load::<Shader>(&format!("res://shaders/{shader}.gdshader")).ok()?;
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(&shader);
    Some(material)
}

/// Joins all surfaces of a model into one, so a whole horde needs a single draw call. Limbs come
/// from the UV maps, and colors from the materials.
pub(super) fn puppet(name: &str) -> Option<Gd<Mesh>> {
    let model = mesh(name)?;
    let mut points = PackedVector3Array::new();
    let mut normals = PackedVector3Array::new();
    let mut surfaces: Vec<Vector2> = Vec::new();
    let (mut limbs, mut colors) = (Vec::new(), Vec::new());
    let mut order: Vec<i32> = Vec::new();
    for index in 0..model.get_surface_count() {
        let arrays = model.surface_get_arrays(index);
        let array = |kind: ArrayType| arrays.get(usize::try_from(kind.ord()).ok()?);
        let vertices = array(ArrayType::VERTEX)?
            .try_to::<PackedVector3Array>()
            .ok()?;
        let limb = array(ArrayType::TEX_UV)?
            .try_to::<PackedVector2Array>()
            .ok()?;
        let joint = array(ArrayType::TEX_UV2)?
            .try_to::<PackedVector2Array>()
            .ok()?;
        let material = model.surface_get_material(index)?;
        let material = material.try_cast::<BaseMaterial3D>().ok()?;
        let paint = material.get_albedo().srgb_to_linear();
        let glow = if material.get_feature(godot::classes::base_material_3d::Feature::EMISSION) {
            material.get_emission_energy_multiplier()
        } else {
            0.0
        };
        let surface = Vector2::new(material.get_roughness(), material.get_metallic());
        let first = i32::try_from(points.len()).ok()?;
        let corners = array(ArrayType::INDEX)?.try_to::<PackedInt32Array>().ok()?;
        order.extend(corners.as_slice().iter().map(|corner| corner + first));
        points.extend_array(&vertices);
        normals.extend_array(
            &array(ArrayType::NORMAL)?
                .try_to::<PackedVector3Array>()
                .ok()?,
        );
        surfaces.extend(std::iter::repeat_n(surface, vertices.len()));
        for (limb, joint) in limb.as_slice().iter().zip(joint.as_slice()) {
            limbs.extend([limb.x.round(), limb.y, joint.x, joint.y]);
            colors.extend([paint.r, paint.g, paint.b, glow]);
        }
    }
    let mut arrays = VarArray::new();
    arrays.resize(usize::try_from(ArrayType::MAX.ord()).ok()?, &Variant::nil());
    let mut set = |kind: ArrayType, value: Variant| {
        if let Ok(index) = usize::try_from(kind.ord()) {
            arrays.set(index, &value);
        }
    };
    set(ArrayType::VERTEX, points.to_variant());
    set(ArrayType::NORMAL, normals.to_variant());
    set(
        ArrayType::TEX_UV,
        PackedVector2Array::from(surfaces).to_variant(),
    );
    set(
        ArrayType::CUSTOM0,
        PackedFloat32Array::from(limbs).to_variant(),
    );
    set(
        ArrayType::CUSTOM1,
        PackedFloat32Array::from(colors).to_variant(),
    );
    set(ArrayType::INDEX, PackedInt32Array::from(order).to_variant());
    let float4 = u64::try_from(ArrayCustomFormat::RGBA_FLOAT.ord()).ok()?;
    let format =
        (float4 << ArrayFormat::CUSTOM0_SHIFT.ord()) | (float4 << ArrayFormat::CUSTOM1_SHIFT.ord());
    let mut joined = ArrayMesh::new_gd();
    joined
        .add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &arrays)
        .flags(ArrayFormat::from_ord(format))
        .done();
    Some(joined.upcast())
}

impl Puppets {
    pub(super) fn new(
        parent: &mut Gd<Node3D>,
        mesh: &Gd<Mesh>,
        material: &Gd<ShaderMaterial>,
        shadow: bool,
    ) -> Self {
        let mut copies = MultiMesh::new_gd();
        copies.set_transform_format(TransformFormat::TRANSFORM_3D);
        copies.set_use_colors(true);
        copies.set_use_custom_data(true);
        copies.set_mesh(mesh);
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&copies);
        node.set_material_override(material);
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
            capacity: 0,
            numbers: Vec::new(),
        }
    }

    /// Replaces all copies.
    pub(super) fn show(&mut self, poses: impl Iterator<Item = Pose>) {
        self.numbers.clear();
        for pose in poses {
            self.numbers.extend(pose.numbers());
        }
        let count = self.numbers.len() / STRIDE;
        if count > self.capacity {
            self.capacity = count.next_power_of_two().max(FEWEST);
            self.copies
                .set_instance_count(i32::try_from(self.capacity).unwrap_or(0));
        }
        if count > 0 {
            // The whole buffer is sent at once, which is much faster than one call per copy.
            self.numbers.resize(self.capacity * STRIDE, 0.0);
            self.copies
                .set_buffer(&PackedFloat32Array::from(self.numbers.as_slice()));
        }
        self.copies
            .set_visible_instance_count(i32::try_from(count).unwrap_or(0));
    }
}
