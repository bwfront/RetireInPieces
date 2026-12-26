//! Red arrows at the edge of the screen: something is coming that the player cannot see yet.

use game_sim::{Vec2, World};
use godot::classes::{Camera3D, Control, Polygon2D};
use godot::prelude::*;

use crate::space::ground;

/// Enemies in the same direction share an arrow.
const SECTORS: u8 = 16;
/// Enemies this close count.
const REACH: f32 = 34.0;
/// Distance of the arrows to the edges of the screen.
const EDGE: f32 = 34.0;
const RED: Color = Color::from_rgb(1.0, 0.2, 0.16);

pub(crate) struct Threats {
    layer: Gd<Control>,
    arrows: Vec<Gd<Polygon2D>>,
    age: f32,
}

/// Where the line from the middle of the screen in this direction meets the frame.
fn at_edge(size: Vector2, direction: Vector2) -> Vector2 {
    let half = size * 0.5;
    let room = half - Vector2::new(EDGE, EDGE);
    let steps = |room: f32, part: f32| room / part.abs().max(0.001);
    half + direction * steps(room.x, direction.x).min(steps(room.y, direction.y))
}

impl Threats {
    pub(crate) fn new(root: &Gd<Node3D>) -> Option<Self> {
        let mut layer = root.try_get_node_as::<Control>("Hud/Markers")?;
        let arrows = (0..SECTORS)
            .map(|_| {
                let mut arrow = Polygon2D::new_alloc();
                arrow.set_polygon(&PackedVector2Array::from([
                    Vector2::new(24.0, 0.0),
                    Vector2::new(-14.0, -26.0),
                    Vector2::new(-4.0, 0.0),
                    Vector2::new(-14.0, 26.0),
                ]));
                arrow.set_visible(false);
                layer.add_child(&arrow);
                arrow
            })
            .collect();
        Some(Self {
            layer,
            arrows,
            age: 0.0,
        })
    }

    pub(crate) fn draw(
        &mut self,
        world: &World,
        local: usize,
        camera: &Gd<Camera3D>,
        seconds: f32,
    ) {
        self.age += seconds;
        let player = world.players().get(local).filter(|p| p.is_alive());
        let here = player.map(|player| player.position);
        let size = self.layer.get_size();
        let screen = Rect2::new(Vector2::ZERO, size);
        // How close the closest hidden enemy of each direction is, from 0 to 1.
        let mut danger = [0.0_f32; 16];
        for enemy in world.enemies().iter().filter(|enemy| enemy.awake) {
            let Some(here) = here else {
                break;
            };
            let offset: Vec2 = enemy.position - here;
            let distance = offset.length();
            let seen = camera.unproject_position(ground(enemy.position, 0.5));
            if distance > REACH || screen.contains_point(seen) {
                continue;
            }
            let turn = offset.x.atan2(offset.y) / std::f32::consts::TAU;
            let sector = (turn.rem_euclid(1.0) * f32::from(SECTORS)).round();
            let index = (0..SECTORS).position(|index| (f32::from(index) - sector).abs() < 0.5);
            // The last half sector belongs to the first one.
            if let Some(value) = danger.get_mut(index.unwrap_or(0)) {
                *value = value.max(1.0 - distance / REACH);
            }
        }
        let running = world.mission().outcome.is_none();
        for ((index, arrow), danger) in (0..SECTORS).zip(&mut self.arrows).zip(danger) {
            arrow.set_visible(running && danger > 0.0);
            let angle = f32::from(index) / f32::from(SECTORS) * std::f32::consts::TAU;
            let direction = Vector2::new(angle.sin(), -angle.cos());
            let pulse = (self.age * 9.0).sin().mul_add(0.12, 1.0);
            arrow.set_position(at_edge(size, direction));
            arrow.set_rotation(direction.angle());
            arrow.set_scale(Vector2::splat(danger.mul_add(1.3, 1.1) * pulse));
            arrow.set_color(RED.with_alpha(danger.mul_add(0.8, 0.55).min(1.0)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EDGE, Vector2, at_edge};

    #[test]
    fn arrows_stay_on_the_screen() {
        let size = Vector2::new(1920.0, 1080.0);
        for step in 0..32_u8 {
            let angle = f32::from(step) * 0.2;
            let place = at_edge(size, Vector2::new(angle.sin(), -angle.cos()));
            let rest = size - place;
            let gap = place.x.min(place.y).min(rest.x).min(rest.y);
            assert!((gap - EDGE).abs() < 0.1, "{place}");
        }
    }
}
