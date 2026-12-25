//! A pensioner in a menu: stands on a pedestal, plays the fool, and can be turned around.

use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::texture_rect::ExpandMode;
use godot::classes::viewport::Msaa;
use godot::classes::{
    Camera3D, Control, CylinderMesh, DirectionalLight3D, Environment, MeshInstance3D, OmniLight3D,
    SubViewport, TextureRect,
};
use godot::prelude::*;

use super::nav::Nav;
use super::preview::bounds;
use super::theme;
use crate::batch::model;
use crate::figure::preview::Preview;
use crate::space::ease;
use crate::stage::flat_material;

/// Pictures are rendered with twice as many pixels, for large screens.
const DENSITY: f32 = 2.0;
/// Half of the height that the camera sees at the distance of 1 meter.
const SPREAD: f32 = 0.2126;
/// Room for weapons that are thrown up in joy, in pixels above the area.
const HEADROOM: f32 = 200.0;
/// Turns per second of a stick at its limit, and per pixel of the mouse. In radians.
const STICK_SPEED: f32 = 4.2;
const MOUSE_SPEED: f32 = 0.011;
/// Where somebody looks when nobody turns them.
const RESTING: f32 = 0.55;

/// The most room a thing on the pedestal takes: across and in height, in meters.
const EXHIBIT: Vector2 = Vector2::new(1.9, 1.7);
/// Radians per second.
const EXHIBIT_TURN: f32 = 0.7;
const HOP: f32 = 0.35;
const HOP_SECONDS: f32 = 0.35;

pub(crate) struct Podium {
    view: Gd<SubViewport>,
    picture: Gd<TextureRect>,
    stand: Gd<Node3D>,
    preview: Option<Preview>,
    /// The name of a model on the pedestal instead of somebody, and the node around it.
    exhibit: Option<(String, Gd<Node3D>)>,
    /// Seconds since the exhibit was put there or chosen: then it hops.
    hop: f32,
    yaw: f32,
    wanted: f32,
    held: bool,
}

/// What the camera looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    /// Everything, with the pedestal.
    Full,
    /// Head and shoulders.
    Portrait,
}

fn light(color: Color, energy: f32, (tilt, turn): (f32, f32)) -> Gd<DirectionalLight3D> {
    let mut light = DirectionalLight3D::new_alloc();
    light.set_rotation(Vector3::new(tilt, turn, 0.0));
    light.set_color(color);
    light.set_param(godot::classes::light_3d::Param::ENERGY, energy);
    light
}

fn disc(radius: f32, height: f32, top: f32, color: Color) -> Gd<MeshInstance3D> {
    let mut mesh = CylinderMesh::new_gd();
    mesh.set_top_radius(radius);
    mesh.set_bottom_radius(radius * 1.04);
    mesh.set_height(height);
    mesh.set_radial_segments(64);
    mesh.set_material(&flat_material(color, false));
    let mut disc = MeshInstance3D::new_alloc();
    disc.set_mesh(&mesh);
    disc.set_position(Vector3::new(0.0, height.mul_add(-0.5, top), 0.0));
    disc
}

/// Light, camera, and pedestal.
/// `headroom` is relative to the height of the picture below it.
fn studio(view: &mut Gd<SubViewport>, shot: Shot, headroom: f32) -> Gd<Node3D> {
    let mut environment = Environment::new_gd();
    environment.set_background(BgMode::COLOR);
    environment.set_bg_color(Color::TRANSPARENT_BLACK);
    environment.set_ambient_source(AmbientSource::COLOR);
    environment.set_ambient_light_color(Color::from_rgb(0.86, 0.74, 0.86));
    environment.set_ambient_light_energy(0.62);
    environment.set_tonemapper(ToneMapper::ACES);
    environment.set_tonemap_white(6.0);
    let mut camera = Camera3D::new_alloc();
    let spread = SPREAD * (1.0 + headroom);
    camera.set_fov((2.0 * spread.atan()).to_degrees());
    camera.set_environment(&environment);
    let (from, to) = match shot {
        Shot::Full => (Vector3::new(0.0, 2.1, 8.0), Vector3::new(0.0, 1.0, 0.0)),
        Shot::Portrait => (Vector3::new(0.0, 1.8, 2.95), Vector3::new(0.0, 1.55, 0.0)),
    };
    let place = Transform3D::new(Basis::IDENTITY, from);
    view.add_child(&camera);
    camera.set_transform(place.looking_at(to));
    camera.set_v_offset(headroom * SPREAD * from.distance_to(to));
    let sun = Color::from_rgb(1.0, 0.87, 0.7);
    let mut sun = light(sun, 1.25, (-0.75, 0.65));
    sun.set_shadow(shot == Shot::Full);
    view.add_child(&sun);
    // The sunset behind them draws a bright edge around everyone.
    let edge = light(Color::from_rgb(1.0, 0.5, 0.22), 1.5, (-0.35, 2.7));
    view.add_child(&edge);
    let mut lamp = OmniLight3D::new_alloc();
    lamp.set_position(Vector3::new(-2.2, 2.4, 2.6));
    lamp.set_color(Color::from_rgb(0.75, 0.8, 1.0));
    view.add_child(&lamp);
    if shot == Shot::Full {
        view.add_child(&disc(1.1, 0.16, 0.0, theme::ORANGE));
        view.add_child(&disc(1.17, 0.16, -0.1, theme::INK));
    }
    let stand = Node3D::new_alloc();
    view.add_child(&stand);
    stand
}

impl Podium {
    fn build(parent: &mut Gd<Control>, area: Rect2, shot: Shot, who: (&str, &str)) -> Self {
        let above = match shot {
            Shot::Full => HEADROOM,
            Shot::Portrait => 0.0,
        };
        let headroom = above / area.size.y;
        let area = area.grow_individual(0.0, above, 0.0, 0.0);
        let mut view = SubViewport::new_alloc();
        view.set_size((area.size * DENSITY).to_vector2i());
        view.set_use_own_world_3d(true);
        view.set_transparent_background(true);
        view.set_msaa_3d(Msaa::MSAA_4X);
        parent.add_child(&view);
        let mut stand = studio(&mut view, shot, headroom);
        let (character, weapon) = who;
        let preview = Preview::new(&mut stand, character, weapon);
        let mut picture = TextureRect::new_alloc();
        picture.set_expand_mode(ExpandMode::IGNORE_SIZE);
        if let Some(texture) = view.get_texture() {
            picture.set_texture(&texture);
        }
        theme::place(parent, &picture, area);
        let mut podium = Self {
            view,
            picture,
            stand,
            preview,
            exhibit: None,
            hop: 0.0,
            yaw: RESTING,
            wanted: RESTING,
            held: false,
        };
        podium.show(character, weapon);
        podium.pose(0.0);
        podium
    }

    /// Somebody who moves.
    pub(crate) fn new(parent: &mut Gd<Control>, area: Rect2, who: (&str, &str)) -> Self {
        Self::build(parent, area, Shot::Full, who)
    }

    /// A picture that is rendered only once.
    pub(crate) fn portrait(parent: &mut Gd<Control>, area: Rect2, character: &str) {
        let mut podium = Self::build(parent, area, Shot::Portrait, (character, ""));
        podium.view.set_update_mode(UpdateMode::ONCE);
    }

    /// Puts a thing on the pedestal instead of the pensioner.
    pub(crate) fn exhibit(&mut self, name: &str) {
        if self.exhibit.as_ref().is_some_and(|(own, _)| own == name) {
            return;
        }
        self.clear();
        self.stand.set_visible(false);
        let Some(mut thing) = model(name) else {
            return;
        };
        let bounds = bounds(&thing.clone().upcast(), Transform3D::IDENTITY).unwrap_or_default();
        let size = bounds.size;
        let scale = (EXHIBIT.x / size.x.hypot(size.z)).min(EXHIBIT.y / size.y);
        let foot = bounds.center() - Vector3::UP * (size.y * 0.5);
        let place = thing.get_position() - foot;
        thing.set_position(place);
        let mut table = Node3D::new_alloc();
        table.add_child(&thing);
        table.set_scale(Vector3::splat(scale));
        self.view.add_child(&table);
        self.exhibit = Some((name.to_owned(), table));
        self.hop = 0.0;
        self.pose(0.0);
    }

    fn clear(&mut self) {
        if let Some((_, mut old)) = self.exhibit.take() {
            old.queue_free();
        }
        self.stand.set_visible(true);
    }

    /// Shows somebody else, or another weapon.
    pub(crate) fn show(&mut self, character: &str, weapon: &str) {
        self.clear();
        if let Some(preview) = &mut self.preview {
            preview.show(character, weapon);
        }
    }

    /// Whoever was chosen is happy about it. They do not know better.
    pub(crate) const fn celebrate(&mut self) {
        self.hop = 0.0;
        if let Some(preview) = &mut self.preview {
            preview.celebrate();
        }
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.picture.set_visible(visible);
        self.view.set_update_mode(if visible {
            UpdateMode::WHEN_VISIBLE
        } else {
            UpdateMode::DISABLED
        });
    }

    fn pose(&mut self, seconds: f32) {
        self.hop += seconds;
        if let Some((_, table)) = &mut self.exhibit {
            // Nobody else turns it.
            self.wanted = EXHIBIT_TURN.mul_add(seconds, self.wanted);
            let height = (self.hop / HOP_SECONDS).min(1.0) * std::f32::consts::PI;
            table.set_position(Vector3::UP * (height.sin() * HOP));
            let scale = table.get_scale();
            table.set_rotation(Vector3::new(0.0, self.yaw, 0.0));
            table.set_scale(scale);
        }
        if let Some(preview) = &mut self.preview {
            preview.face(self.yaw);
            preview.update(seconds);
        }
    }

    pub(crate) fn update(&mut self, nav: &Nav) {
        let pointed = self.picture.get_global_rect().contains_point(nav.mouse);
        if nav.click {
            self.held = pointed;
        } else if nav.drag == Vector2::ZERO && nav.mouse_moved {
            self.held = false;
        }
        self.wanted = (nav.spin * STICK_SPEED).mul_add(nav.seconds, self.wanted);
        if self.held {
            self.wanted = nav.drag.x.mul_add(MOUSE_SPEED, self.wanted);
        }
        self.yaw = (self.wanted - self.yaw).mul_add(ease(14.0, nav.seconds), self.yaw);
        self.pose(nav.seconds);
    }
}
