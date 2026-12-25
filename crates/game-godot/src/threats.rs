//! Arrows at the edge of the screen: a giant or the boss is out there, or a coffin waits.

use game_sim::{Vec2, World};
use godot::classes::{Camera3D, Control, Polygon2D};
use godot::prelude::*;

use crate::space::ground;

const MOST: usize = 6;
/// From here on, arrows do not get smaller anymore.
const REACH: f32 = 60.0;
/// Distance of the arrows to the edges of the screen.
const EDGE: f32 = 34.0;
const RED: Color = Color::from_rgb(1.0, 0.2, 0.16);
const GOLD: Color = Color::from_rgb(1.0, 0.77, 0.2);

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
        let arrows = (0..MOST)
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
        let running = world.mission().outcome.is_none();
        let player = world.players().get(local).filter(|_| running);
        let size = self.layer.get_size();
        let screen = Rect2::new(Vector2::ZERO, size);
        let chests = world.chests().iter().map(|chest| (*chest, GOLD));
        let chief = world.chief().map(|chief| (chief.position, RED));
        let mut hidden = chief
            .into_iter()
            .chain(chests)
            .filter_map(|(place, color)| {
                let way: Vec2 = place - player?.position;
                let seen = camera.unproject_position(ground(place, 0.5));
                (!screen.contains_point(seen)).then_some((way, color))
            });
        let pulse = (self.age * 9.0).sin().mul_add(0.14, 1.0);
        for arrow in &mut self.arrows {
            let next = hidden.next();
            arrow.set_visible(next.is_some());
            let Some((way, color)) = next else {
                continue;
            };
            let direction = Vector2::new(way.x, -way.y).normalized_or_zero();
            let near = 1.0 - (way.length() / REACH).min(1.0);
            arrow.set_position(at_edge(size, direction));
            arrow.set_rotation(direction.angle());
            arrow.set_scale(Vector2::splat(near.mul_add(1.2, 1.7) * pulse));
            arrow.set_color(color);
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
