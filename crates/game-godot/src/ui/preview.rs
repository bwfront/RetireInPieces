//! A 3D model inside a menu.

use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::viewport::Msaa;
use godot::classes::{
    Camera3D, Control, DirectionalLight3D, Environment, Image, MeshInstance3D, Node, SubViewport,
    TextureRect,
};
use godot::prelude::*;

use super::theme;
use crate::batch::model;

const TURNS_PER_SECOND: f32 = 0.13;
const FOV: f32 = 30.0;
/// The camera looks down a little.
const TILT: f32 = 0.32;
/// Pictures are rendered with twice as many pixels, for large screens.
const DENSITY: f32 = 2.0;

/// Shows one model at a time.
pub(crate) struct Preview {
    view: Gd<SubViewport>,
    /// The size of the picture as width / height.
    shape: f32,
    camera: Gd<Camera3D>,
    table: Gd<Node3D>,
    shown: String,
    age: f32,
}

/// The box around everything visible in a model.
pub(super) fn bounds(node: &Gd<Node>, place: Transform3D) -> Option<Aabb> {
    let own = node.clone().try_cast::<Node3D>();
    let place = own.map_or(place, |own| place * own.get_transform());
    let mesh = node.clone().try_cast::<MeshInstance3D>().ok();
    let mesh = mesh.map(|mesh| place * mesh.get_aabb());
    node.get_children()
        .iter_shared()
        .filter_map(|child| bounds(&child, place))
        .chain(mesh)
        .reduce(Aabb::merge)
}

impl Preview {
    pub(crate) fn new(parent: &mut Gd<Control>, area: Rect2) -> Self {
        let mut view = SubViewport::new_alloc();
        view.set_size((area.size * DENSITY).to_vector2i());
        view.set_use_own_world_3d(true);
        view.set_transparent_background(true);
        view.set_msaa_3d(Msaa::MSAA_4X);
        let mut environment = Environment::new_gd();
        environment.set_background(BgMode::COLOR);
        environment.set_bg_color(Color::TRANSPARENT_BLACK);
        environment.set_ambient_source(AmbientSource::COLOR);
        environment.set_ambient_light_color(Color::from_rgb(1.0, 0.9, 0.82));
        environment.set_ambient_light_energy(0.75);
        environment.set_tonemapper(ToneMapper::ACES);
        environment.set_tonemap_white(6.0);
        let mut camera = Camera3D::new_alloc();
        camera.set_fov(FOV);
        camera.set_environment(&environment);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_rotation(Vector3::new(-0.8, 0.6, 0.0));
        sun.set_color(Color::from_rgb(1.0, 0.86, 0.68));
        let table = Node3D::new_alloc();
        view.add_child(&camera);
        view.add_child(&sun);
        view.add_child(&table);
        parent.add_child(&view);
        let mut picture = TextureRect::new_alloc();
        picture.set_expand_mode(ExpandMode::IGNORE_SIZE);
        picture.set_stretch_mode(StretchMode::KEEP_ASPECT_CENTERED);
        if let Some(texture) = view.get_texture() {
            picture.set_texture(&texture);
        }
        theme::place(parent, &picture, area);
        Self {
            view,
            shape: area.size.x / area.size.y,
            camera,
            table,
            shown: String::new(),
            age: 0.0,
        }
    }

    /// A picture that is rendered only once.
    pub(crate) fn still(parent: &mut Gd<Control>, area: Rect2, name: &str) {
        let mut preview = Self::new(parent, area);
        preview.show(Some(name));
        preview.view.set_update_mode(UpdateMode::ONCE);
    }

    /// Renders although nobody looks.
    pub(super) fn keep_going(&mut self) {
        self.view.set_update_mode(UpdateMode::ALWAYS);
    }

    /// What the picture looks like now, with smaller versions for small places.
    pub(super) fn photo(&self) -> Option<Gd<Image>> {
        let mut image = self.view.get_texture()?.get_image()?;
        image.generate_mipmaps();
        Some(image)
    }

    /// Shows a model from `godot/assets/models/`, or nothing.
    pub(crate) fn show(&mut self, name: Option<&str>) {
        let name = name.unwrap_or_default();
        if self.shown == name {
            return;
        }
        name.clone_into(&mut self.shown);
        self.age = 0.0;
        for mut old in self.table.get_children().iter_shared() {
            old.queue_free();
            self.table.remove_child(&old);
        }
        let Some(mut goods) = (!name.is_empty()).then(|| model(name)).flatten() else {
            return;
        };
        let place = goods.clone().upcast::<Node>();
        let area = bounds(&place, Transform3D::IDENTITY).unwrap_or_default();
        let middle = area.center();
        let place = goods.get_position() - middle;
        goods.set_position(place);
        self.table.add_child(&goods);
        // Models turn, so their depth needs as much room as their width.
        let wide = area.size.x.hypot(area.size.z) * 0.5;
        let high = (wide * TILT).mul_add(0.6, area.size.y * 0.5);
        let reach = high.max(wide / self.shape);
        let distance = (reach / (FOV.to_radians() * 0.5).tan()).mul_add(1.05, wide * 0.4);
        let (sin, cos) = TILT.sin_cos();
        let from = Vector3::new(0.0, sin, cos) * distance;
        self.camera.set_transform(Transform3D::new(
            Basis::from_axis_angle(Vector3::RIGHT, -TILT),
            from,
        ));
        self.camera.set_near(distance * 0.05);
        self.turn();
    }

    fn turn(&mut self) {
        let angle = (self.age * TURNS_PER_SECOND).mul_add(std::f32::consts::TAU, 0.6);
        self.table.set_rotation(Vector3::new(0.0, angle, 0.0));
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        self.age += seconds;
        self.turn();
    }
}
