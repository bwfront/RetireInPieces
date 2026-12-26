//! The nodes of a character model, and how a pose moves them.

use godot::classes::{MeshInstance3D, Node, Node3D, StandardMaterial3D};
use godot::prelude::*;

use super::grips::{self, Grip};
use super::motion::{pitched, yawed};
use super::pose::{Build, Limb, Pose};
use super::standout;
use crate::batch::model;
use crate::stage::flat_material;

/// Pensioners are drawn larger than life, or nobody could see their faces from up there.
pub(crate) const SIZE: f32 = 1.2;

struct LimbNodes([Gd<Node3D>; 3]);

impl LimbNodes {
    fn find(root: &Gd<Node3D>, names: [&str; 3], side: &str) -> Option<Self> {
        let [upper, lower, end] = names.map(|name| part(root, &format!("{side}_{name}")));
        Some(Self([upper?, lower?, end?]))
    }

    fn place(&mut self, limb: &Limb) {
        for (node, place) in self.0.iter_mut().zip(limb) {
            node.set_transform(*place);
        }
    }

    /// From one joint to the next one.
    fn lengths(&self) -> (f32, f32) {
        let [upper, lower, end] = &self.0;
        let middle = lower.get_position();
        (
            upper.get_position().distance_to(middle),
            middle.distance_to(end.get_position()),
        )
    }
}

struct Weapon {
    id: String,
    node: Gd<Node3D>,
    /// Turn while the weapon spins up. Only some weapons have them.
    barrels: Option<Gd<Node3D>>,
}

pub(super) struct Rig {
    pub(super) node: Gd<Node3D>,
    hips: Gd<Node3D>,
    torso: Gd<Node3D>,
    head: Gd<Node3D>,
    pub(super) hat: Gd<Node3D>,
    pub(super) teeth: Gd<Node3D>,
    bag: Gd<Node3D>,
    arms: [LimbNodes; 2],
    legs: [LimbNodes; 2],
    pub(super) shoes: [Gd<Node3D>; 2],
    pub(super) cart: Option<Gd<Node3D>>,
    /// With their place on the cart.
    wheels: Vec<(Gd<Node3D>, Vector3)>,
    weapon: Option<Weapon>,
    pub(super) build: Build,
    paint: Gd<StandardMaterial3D>,
    is_painted: bool,
}

fn part(root: &Gd<Node3D>, name: &str) -> Option<Gd<Node3D>> {
    root.try_get_node_as::<Node3D>(name)
}

fn meshes(node: &Gd<Node>, found: &mut Vec<Gd<MeshInstance3D>>) {
    if let Ok(mesh) = node.clone().try_cast::<MeshInstance3D>() {
        found.push(mesh);
    }
    for child in node.get_children().iter_shared() {
        meshes(&child, found);
    }
}

impl Rig {
    /// Loads a character and adds it to the parent.
    pub(super) fn new(parent: &mut Gd<Node3D>, character: &str) -> Option<Self> {
        let node = model(&format!("person_{character}"))?;
        let rig = Self::assemble(&node);
        if rig.is_some() {
            parent.add_child(&node);
        } else {
            node.free();
        }
        rig
    }

    fn assemble(node: &Gd<Node3D>) -> Option<Self> {
        let find = |name: &str| part(node, name);
        let (hips, torso, head) = (find("hips")?, find("torso")?, find("head")?);
        let (hat, teeth, bag) = (find("hat")?, find("teeth")?, find("bag")?);
        let arm = |side| LimbNodes::find(node, ["arm", "forearm", "hand"], side);
        let leg = |side| LimbNodes::find(node, ["thigh", "shin", "foot"], side);
        let (arms, legs) = ([arm("left")?, arm("right")?], [leg("left")?, leg("right")?]);
        let ([left_arm, _], [left_leg, _]) = (&arms, &legs);
        let ([shoulder, ..], [thigh, _, foot]) = (&left_arm.0, &left_leg.0);
        let build = Build {
            hips: hips.get_position().y,
            waist: torso.get_position() - hips.get_position(),
            neck: head.get_position() - torso.get_position(),
            hat: hat.get_position() - head.get_position(),
            teeth: teeth.get_position() - head.get_position(),
            bag: bag.get_position() - hips.get_position(),
            shoulder: shoulder.get_position() - torso.get_position(),
            leg: thigh.get_position() - hips.get_position(),
            arms: left_arm.lengths(),
            legs: left_leg.lengths(),
            ankle: foot.get_position().y,
        };
        let wheels = (1..=4).map_while(|number| {
            let wheel = part(node, &format!("wheel{number}"))?;
            let place = wheel.get_position();
            Some((wheel, place))
        });
        let mut node = node.clone();
        node.set_scale(Vector3::splat(SIZE));
        let mut rig = Self {
            hips,
            torso,
            head,
            hat,
            teeth,
            bag,
            arms,
            legs,
            shoes: [find("left_shoe")?, find("right_shoe")?],
            cart: find("cart"),
            wheels: wheels.collect(),
            weapon: None,
            build,
            paint: flat_material(Color::from_rgba(1.0, 1.0, 1.0, 0.0), true),
            is_painted: false,
            node,
        };
        rig.undress(false);
        Some(rig)
    }

    /// Shows what is usually hidden inside of shoes and heads.
    pub(super) fn undress(&mut self, bare: bool) {
        self.teeth.set_visible(bare);
        for LimbNodes([_, _, foot]) in &mut self.legs {
            foot.set_visible(bare);
        }
    }

    /// Puts another weapon into the hands. Returns how to hold it when it is a new one.
    pub(super) fn arm(&mut self, id: &str) -> Option<Grip> {
        if self.weapon.as_ref().is_some_and(|weapon| weapon.id == id) {
            return None;
        }
        let node = model(&format!("weapon_{id}"))?;
        if let Some(mut old) = self.weapon.take() {
            old.node.queue_free();
        }
        self.node.add_child(&node);
        self.weapon = Some(Weapon {
            id: id.to_owned(),
            barrels: part(&node, "barrels"),
            node,
        });
        Some(grips::grip(id))
    }

    pub(super) fn weapon(&mut self) -> Option<&mut Gd<Node3D>> {
        self.weapon.as_mut().map(|weapon| &mut weapon.node)
    }

    pub(super) fn turn_barrels(&mut self, angle: f32) {
        let barrels = self
            .weapon
            .as_mut()
            .and_then(|weapon| weapon.barrels.as_mut());
        if let Some(barrels) = barrels {
            barrels.set_rotation(Vector3::new(0.0, 0.0, angle));
        }
    }

    fn meshes(&self) -> Vec<Gd<MeshInstance3D>> {
        let mut found = Vec::new();
        meshes(&self.node.clone().upcast(), &mut found);
        found
    }

    /// Nothing hides this body and what it holds anymore. Call it again after another weapon.
    pub(super) fn stand_out(&mut self, color: Color) {
        standout::pull_paint(&mut self.paint, true);
        standout::stand_out(self.meshes(), color);
    }

    pub(super) fn blend_in(&mut self) {
        standout::pull_paint(&mut self.paint, false);
        standout::blend_in(self.meshes());
    }

    /// Paints a transparent color over everything, or stops doing so.
    pub(super) fn tint(&mut self, color: Option<Color>) {
        if let Some(color) = color {
            self.paint.set_albedo(color);
        }
        if self.is_painted == color.is_some() {
            return;
        }
        self.is_painted = color.is_some();
        for mut mesh in self.meshes() {
            if color.is_some() {
                mesh.set_material_overlay(&self.paint);
            } else {
                mesh.set_material_overlay(Gd::null_arg());
            }
        }
    }

    pub(super) const fn has_wheels(&self) -> bool {
        !self.wheels.is_empty()
    }

    /// The transform of the middle of the weapon.
    pub(super) fn place_weapon(&mut self, place: &Transform3D) {
        if let Some(weapon) = &mut self.weapon {
            let origin = Vector3::new(0.0, grips::HEIGHT, grips::REACH);
            weapon.node.set_transform(place.translated_local(-origin));
        }
    }

    /// Everything except what has come loose.
    pub(super) fn show_body(&mut self, pose: &Pose) {
        let parts = pose.solve(&self.build);
        self.hips.set_transform(parts.hips);
        self.torso.set_transform(parts.torso);
        self.head.set_transform(parts.head);
        self.bag.set_transform(parts.bag);
        for (nodes, limb) in self.arms.iter_mut().zip(&parts.arms) {
            nodes.place(limb);
        }
        for (nodes, limb) in self.legs.iter_mut().zip(&parts.legs) {
            nodes.place(limb);
        }
    }

    pub(super) fn show(&mut self, pose: &Pose) {
        self.show_body(pose);
        let parts = pose.solve(&self.build);
        self.hat.set_transform(parts.hat);
        self.teeth.set_transform(parts.teeth);
        for (shoe, [_, _, foot]) in self.shoes.iter_mut().zip(&parts.legs) {
            shoe.set_transform(*foot);
        }
        self.show_cart(&pose.cart, pose.wheels);
        self.place_weapon(&pose.weapon);
    }

    pub(super) fn show_cart(&mut self, place: &Transform3D, (way, turns): (f32, f32)) {
        if let Some(cart) = &mut self.cart {
            cart.set_transform(*place);
        }
        for (wheel, spot) in &mut self.wheels {
            let basis = yawed(way) * pitched(turns);
            wheel.set_transform(Transform3D::new(basis, *place * *spot));
        }
    }
}
