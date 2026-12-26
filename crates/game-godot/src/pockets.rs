//! Shows the gadgets: in flight, on the ground, when they go off, and the ambulance.

use game_data::Gadget;
use game_sim::{Event, Prop, Vec2, World};
use godot::prelude::*;

use crate::batch::{Batch, mesh};
use crate::bits::Bits;
use crate::effects::Effects;
use crate::looks::Bit;
use crate::space::{ground, upright, yaw};
use crate::things::ring_mesh;

const MOST: i32 = 24;
const SIZE: f32 = 1.5;
/// How high a throw goes, as a share of its distance.
const ARC: f32 = 0.7;
/// Walls fold out and in again this fast, per second.
const UNFOLD: f32 = 7.0;
const VEHICLE_SIZE: f32 = 1.25;

pub(crate) struct Pockets {
    /// In the order of the balance data.
    gadgets: Vec<Batch>,
    /// How far a gadget hurts, and how far it helps.
    danger: Batch,
    help: Batch,
    vehicles: Batch,
}

fn place(prop: &Prop, stats: &Gadget, behind: f32, age: f32) -> Transform3D {
    let facing = yaw(prop.direction);
    if stats.wall_length > 0.0 {
        let open = (stats.seconds - prop.left).min(prop.left) * UNFOLD;
        let open = if prop.flight > 0.0 { 0.3 } else { open }.clamp(0.3, 1.0);
        let basis = Basis::from_axis_angle(Vector3::UP, facing)
            * Basis::from_scale(Vector3::new(open, 1.0, 1.0));
        return Transform3D::new(basis, ground(prop.position, 0.0));
    }
    if prop.flight > 0.0 {
        let share = (prop.flight / stats.throw_range).clamp(0.0, 1.0);
        let height = share * (1.0 - share) * 4.0 * ARC * stats.throw_range * 0.4;
        let back = prop.direction * (stats.throw_speed * behind);
        return upright(
            ground(prop.position - back, share.mul_add(0.9, height)),
            age * 11.0,
            SIZE,
        );
    }
    // The closer to the end, the more it shakes.
    let hurry = 1.0 - (prop.left / stats.seconds).clamp(0.0, 1.0);
    let shake = (age * 50.0).sin() * 0.16 * hurry;
    let hop = (age * 14.0).sin().abs() * 0.25;
    upright(
        ground(prop.position, hop),
        facing + std::f32::consts::PI + shake,
        hurry.mul_add(0.35, SIZE),
    )
}

/// What a gadget leaves in the air.
pub(crate) fn react(world: &World, event: &Event, bits: &mut Bits, effects: &mut Effects) {
    match event {
        Event::GadgetUsed { player, .. } => {
            if let Some(player) = world.players().get(*player) {
                effects.dust(ground(player.position + player.aim, 0.9), 3, 0.3);
            }
        }
        Event::GadgetBurst {
            gadget,
            position,
            radius,
        } => {
            let Some(stats) = world.balance().gadgets.get(*gadget) else {
                return;
            };
            let here = ground(*position, 0.8);
            if stats.heal > 0.0 {
                // The cork is out, and everyone gets a glass.
                bits.pop(Bit::Splash, here, radius * 0.7);
                bits.burst(Bit::Drop, here, Vec2::ZERO, 45, 2.0);
                bits.ring(*position, *radius);
            } else if stats.stun_seconds > 0.0 {
                bits.ring(*position, *radius);
                bits.burst(Bit::Plume, here, Vec2::ZERO, 10, 1.4);
                bits.burst(Bit::Note, here, Vec2::ZERO, 16, 1.8);
            } else if stats.lure_radius > 0.0 {
                bits.burst(Bit::Tablet, here, Vec2::ZERO, 22, 0.55);
            } else if stats.damage > 0.0 {
                // Small change, and lots of it.
                bits.burst(Bit::Brass, here, Vec2::ZERO, 24, 2.2);
            }
        }
        _ => {}
    }
}

impl Pockets {
    pub(crate) fn new(root: &mut Gd<Node3D>, world: &World) -> Option<Self> {
        let gadgets = world.balance().gadgets.iter().map(|gadget| {
            let mesh = mesh(&format!("gadget_{}", gadget.id))?;
            Some(Batch::new(root, &mesh, MOST, true))
        });
        let gadgets = gadgets.collect::<Option<Vec<_>>>()?;
        let red = Color::from_rgba(1.0, 0.35, 0.25, 0.8);
        let green = Color::from_rgba(0.5, 0.92, 0.55, 0.8);
        Some(Self {
            gadgets,
            danger: Batch::new(root, &ring_mesh(red, 0.95), MOST, false),
            help: Batch::new(root, &ring_mesh(green, 0.95), MOST, false),
            vehicles: Batch::new(root, &mesh("ambulance")?, MOST, true),
        })
    }

    pub(crate) fn draw(&mut self, world: &World, behind: f32, age: f32) {
        for (index, batch) in self.gadgets.iter_mut().enumerate() {
            let props = world.props().iter().filter(|prop| prop.gadget == index);
            let stats = world.balance().gadgets.get(index);
            let props = props.filter_map(|prop| Some(place(prop, stats?, behind, age)));
            batch.show(props);
        }
        for (batch, helps) in [(&mut self.danger, false), (&mut self.help, true)] {
            let lying = world.props().iter().filter(|prop| prop.flight <= 0.0);
            batch.show(lying.filter_map(|prop| {
                let stats = world.balance().gadgets.get(prop.gadget)?;
                let shown = stats.radius > 0.0 && (stats.heal > 0.0) == helps;
                let size = stats.radius * (age * 9.0).sin().mul_add(0.04, 0.98);
                let flat = Basis::from_scale(Vector3::new(size, 0.3, size));
                shown.then(|| Transform3D::new(flat, ground(prop.position, 0.08)))
            }));
        }
        self.vehicles.show(world.vehicles().iter().map(|vehicle| {
            let place = vehicle.position - vehicle.velocity * behind;
            let bumpy = (age * 30.0).sin().abs() * 0.08;
            upright(ground(place, bumpy), yaw(vehicle.velocity), VEHICLE_SIZE)
        }));
    }
}
