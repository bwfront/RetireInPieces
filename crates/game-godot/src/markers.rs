//! Signposts to the places of the extra job: where they are and how far away.

use game_sim::{Spot, Stage, Vec2, World};
use godot::classes::{Camera3D, Control, Label, Polygon2D};
use godot::prelude::*;

use crate::space::ground;

/// More signposts than this would only confuse.
const MOST: usize = 2;
/// Distance to the edges of the screen: left and right, and top.
const EDGE: Vector2 = Vector2::new(130.0, 168.0);
/// What the player carries, in the upper left corner.
const BELT: Vector2 = Vector2::new(590.0, 290.0);
/// The numbers, the job, and the kill streak in the upper right corner.
const TEAM: Vector2 = Vector2::new(590.0, 450.0);
/// The bar of a boss and announcements in the upper middle: half the width, and where they end.
const NEWS: Vector2 = Vector2::new(520.0, 345.0);
const BOTTOM: f32 = 240.0;
/// So close, a signpost only hides the view.
const ARRIVED: f32 = 9.0;

const GOLD: Color = Color::from_rgb(1.0, 0.78, 0.1);

struct Marker {
    label: Gd<Label>,
    arrow: Gd<Polygon2D>,
}

pub(crate) struct Markers {
    layer: Gd<Control>,
    markers: Vec<Marker>,
}

/// The closest open sites come first.
fn targets(world: &World, here: Vec2) -> Vec<Vec2> {
    let is_wanted = |spot: &&Spot| matches!(spot.stage, Stage::Open | Stage::Staying(_));
    let sites = world.mission().sites().filter(is_wanted);
    let mut places: Vec<Vec2> = sites.map(|spot| spot.position).collect();
    places.sort_by(|a, b| a.distance(here).total_cmp(&b.distance(here)));
    places.truncate(MOST);
    places
}

/// Moves a point to the edge of the area when it lies outside. Returns whether it did.
fn clamp(point: Vector2, middle: Vector2, low: Vector2, high: Vector2) -> (Vector2, bool) {
    let offset = point - middle;
    let limit = |offset: f32, low: f32, high: f32| {
        if offset > high {
            high / offset
        } else if offset < low {
            low / offset
        } else {
            1.0
        }
    };
    let share = limit(offset.x, low.x - middle.x, high.x - middle.x).min(limit(
        offset.y,
        low.y - middle.y,
        high.y - middle.y,
    ));
    (middle + offset * share, share < 1.0)
}

impl Markers {
    pub(crate) fn new(root: &Gd<Node3D>) -> Option<Self> {
        let mut layer = root.try_get_node_as::<Control>("Hud/Markers")?;
        let markers = (0..MOST)
            .map(|_| {
                let mut label = Label::new_alloc();
                label.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                label.set_size(Vector2::new(240.0, 60.0));
                label.add_theme_font_size_override("font_size", 22);
                label.add_theme_constant_override("outline_size", 7);
                label.add_theme_color_override(
                    "font_outline_color",
                    Color::from_rgb(0.16, 0.11, 0.09),
                );
                let mut arrow = Polygon2D::new_alloc();
                arrow.set_polygon(&PackedVector2Array::from([
                    Vector2::new(17.0, 0.0),
                    Vector2::new(-9.0, -12.0),
                    Vector2::new(-3.0, 0.0),
                    Vector2::new(-9.0, 12.0),
                ]));
                layer.add_child(&label);
                layer.add_child(&arrow);
                Marker { label, arrow }
            })
            .collect();
        Some(Self { layer, markers })
    }

    pub(crate) fn draw(&mut self, world: &World, local: usize, camera: &Gd<Camera3D>) {
        let player = world.players().get(local);
        let here = player.map_or(Vec2::ZERO, |player| player.position);
        let running = world.mission().outcome.is_none();
        let found = if running {
            targets(world, here)
        } else {
            Vec::new()
        };
        let key = format!("place.{}", world.mission().objective.id);
        let mut found = found
            .into_iter()
            .filter(|place| place.distance(here) > ARRIVED);
        let size = self.layer.get_size();
        let player = camera.unproject_position(ground(here, 1.0));
        // Directions start in the middle of the screen: the player may be close to an edge.
        let high = size - Vector2::new(EDGE.x, BOTTOM);
        let middle = (EDGE + high) * 0.5;
        let mut used: Vec<Vector2> = Vec::new();
        for marker in &mut self.markers {
            let target = found.next();
            marker.label.set_visible(target.is_some());
            marker.arrow.set_visible(target.is_some());
            let Some(target) = target else {
                continue;
            };
            let distance = target.distance(here);
            // Points behind the camera cannot be projected, so go there only a part of the way.
            let step = (target - here) * (10.0 / distance).min(1.0);
            let near = camera.unproject_position(ground(here + step, 1.0));
            let direction = (near - player).normalized();
            let point = if distance < 28.0 {
                camera.unproject_position(ground(target, 3.0))
            } else {
                middle + direction * size.length()
            };
            let (point, outside) = clamp(point, middle, EDGE, high);
            let mut point = point;
            // Signposts in the same direction stand on top of each other.
            if point.x < BELT.x && point.y < BELT.y {
                point.y = BELT.y;
            } else if point.x > size.x - TEAM.x && point.y < TEAM.y {
                point.y = TEAM.y;
            } else if (size.x.mul_add(-0.5, point.x)).abs() < NEWS.x && point.y < NEWS.y {
                point.y = NEWS.y;
            }
            let step = if point.y > middle.y { -64.0 } else { 64.0 };
            for _ in 0..MOST {
                let overlaps = |other: &Vector2| {
                    let gap = (*other - point).abs();
                    gap.x < 170.0 && gap.y < 62.0
                };
                if !used.iter().any(overlaps) {
                    break;
                }
                point.y += step;
            }
            used.push(point);
            let meters = format!("{distance:.0}");
            let text = marker.label.tr("hud.meters").to_string();
            let name = marker.label.tr(&key);
            let text = format!("{name}\n{}", text.replace("{n}", &meters));
            marker.label.set_text(&text);
            marker.label.set_modulate(GOLD);
            marker.arrow.set_color(GOLD);
            marker.label.set_position(point - Vector2::new(120.0, 30.0));
            let below = Vector2::new(0.0, 48.0);
            let (place, angle) = if outside {
                (point + direction * 62.0 * Vector2::new(1.5, 0.8), direction)
            } else {
                (point + below, Vector2::DOWN)
            };
            marker.arrow.set_position(place);
            marker.arrow.set_rotation(angle.angle());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Vector2, clamp};

    #[test]
    fn far_targets_stick_to_the_edge() {
        let (low, high) = (Vector2::new(10.0, 10.0), Vector2::new(90.0, 90.0));
        let middle = Vector2::new(50.0, 50.0);
        let (inside, moved) = clamp(Vector2::new(60.0, 40.0), middle, low, high);
        assert!(!moved && inside.distance_to(Vector2::new(60.0, 40.0)) < 0.01);
        let (edge, moved) = clamp(Vector2::new(1050.0, 50.0), middle, low, high);
        assert!(moved && edge.distance_to(Vector2::new(90.0, 50.0)) < 0.01);
        let (corner, _) = clamp(Vector2::new(-950.0, -950.0), middle, low, high);
        assert!(corner.distance_to(low) < 0.01);
    }
}
