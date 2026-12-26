//! Markings on the ground: what hits in a moment, whose help reaches how far, and who is special.

use game_sim::{Delivery, Vec2, World};
use godot::classes::{Mesh, PlaneMesh};
use godot::prelude::*;

use super::puppets::{Pose, Puppets, material};
use crate::space::{ground, yaw};

const RED: Color = Color::from_rgba(1.0, 0.16, 0.07, 0.95);
const ORANGE: Color = Color::from_rgba(1.0, 0.6, 0.05, 0.9);
const MUSIC: Color = Color::from_rgba(0.95, 0.25, 0.9, 0.32);
const CARE: Color = Color::from_rgba(0.1, 1.0, 0.45, 0.35);
const GOLD: Color = Color::from_rgba(1.0, 0.77, 0.2, 0.9);
/// How clear warnings are on top of a crowd.
const ABOVE: f32 = 0.45;
const CREAM: Color = Color::from_rgba(1.0, 0.95, 0.75, 2.2);
const HERE: f32 = 1.0;
const CHEST_RADIUS: f32 = 3.2;
/// Above the ground and everything that lies flat on it.
const HEIGHT: f32 = 0.09;

/// The numbers are the same as in the shader.
#[derive(Clone, Copy)]
pub(super) enum Style {
    Warning,
    Waves,
    Ring,
    Shadow,
}

impl Style {
    const fn number(self) -> f32 {
        match self {
            Self::Warning => 0.0,
            Self::Waves => 1.0,
            Self::Ring => 2.0,
            Self::Shadow => 3.0,
        }
    }
}

pub(super) struct Marks {
    copies: Puppets,
    /// Warnings once more, faintly on top of everybody who stands there.
    warnings: Puppets,
}

/// A marking around the line between two points.
fn mark(
    (from, to): (Vec2, Vec2),
    radius: f32,
    share: f32,
    color: Color,
    style: Style,
    lift: f32,
) -> Pose {
    let path = to - from;
    let (length, wide) = (path.length(), radius * 2.0);
    let turn = Basis::from_axis_angle(Vector3::UP, yaw(path));
    let size = Basis::from_scale(Vector3::new(wide, 1.0, wide + length));
    let middle = from + path * 0.5;
    Pose::new(
        Transform3D::new(turn * size, ground(middle, HEIGHT + lift)),
        color,
        [radius, length, share, style.number()],
    )
}

/// A round marking.
pub(super) fn circle(place: Vec2, radius: f32, color: Color, style: Style) -> Pose {
    mark((place, place), radius, 0.0, color, style, 0.0)
}

impl Marks {
    pub(super) fn new(parent: &mut Gd<Node3D>) -> Option<Self> {
        let mut square = PlaneMesh::new_gd();
        square.set_size(Vector2::new(1.0, 1.0));
        let square = square.upcast::<Mesh>();
        let (mut below, mut above) = (material("mark")?, material("mark_above")?);
        // Puddles are see-through and lie below, but a warning counts more than soup.
        below.set_render_priority(1);
        above.set_render_priority(1);
        above.set_shader_parameter("strength", &ABOVE.to_variant());
        Some(Self {
            copies: Puppets::new(parent, &square, &below, false),
            warnings: Puppets::new(parent, &square, &above, false),
        })
    }

    /// Shows everything that is announced, and `others` below.
    pub(super) fn draw(&mut self, world: &World, others: Vec<Pose>) {
        let kinds = &world.balance().enemies;
        let auras = world.enemies().iter();
        let auras = auras.filter_map(|enemy| {
            let aura = kinds.get(enemy.kind)?.aura?;
            let color = if aura.heal > 0.0 { CARE } else { MUSIC };
            Some(circle(enemy.position, aura.radius, color, Style::Waves))
        });
        let waiting = world
            .parcels()
            .iter()
            .filter(|parcel| matches!(parcel.stage, Delivery::Waiting(_)))
            .map(|parcel| circle(parcel.position, parcel.radius * 0.5, ORANGE, Style::Ring));
        let chests = world.chests().iter();
        let chests = chests.map(|chest| circle(*chest, CHEST_RADIUS, GOLD, Style::Waves));
        let warnings = world.warnings().into_iter().map(|warning| {
            let line = (warning.from, warning.to);
            mark(
                line,
                warning.radius,
                warning.share,
                RED,
                Style::Warning,
                0.03,
            )
        });
        let warnings: Vec<Pose> = warnings.collect();
        // Nobody loses sight of themselves in a crowd.
        let players = world.players().iter().filter(|player| player.is_alive());
        let players = players.map(|player| circle(player.position, HERE, CREAM, Style::Ring));
        let above: Vec<Pose> = warnings.iter().copied().chain(players).collect();
        self.warnings.show(&above);
        let poses = others.into_iter().chain(auras).chain(waiting).chain(chests);
        let poses: Vec<Pose> = poses.chain(warnings).collect();
        self.copies.show(&poses);
    }
}
