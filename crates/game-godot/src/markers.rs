//! Signposts at the edge of the screen: where to go and how far it is.

use game_data::SpotKind;
use game_sim::{Bus, Spot, Stage, Vec2, World};
use godot::classes::{Camera3D, Control, Label, Polygon2D};
use godot::prelude::*;

use crate::space::ground;
use crate::things::open_offers;

const MOST: usize = 12;
/// Distance to the edges of the screen: left and right, top, and bottom.
const EDGE: Vector2 = Vector2::new(130.0, 165.0);
/// The width of the status of the team in the upper left corner.
const STATUS_WIDTH: f32 = 420.0;
/// The size of the texts about the task in the upper right corner.
const TASK: Vector2 = Vector2::new(480.0, 225.0);
const BOTTOM: f32 = 240.0;
/// Optional places and upgrades appear in this distance.
const CURIOUS: f32 = 95.0;
/// More open sites than this would only confuse.
const MOST_SITES: usize = 2;
const LOOT_REACH: f32 = 60.0;
/// Closer upgrades are on the screen and have their own signs.
const LOOT_VISIBLE: f32 = 24.0;
/// So close, a signpost only hides the view.
const ARRIVED: f32 = 9.0;

const GOLD: Color = Color::from_rgb(1.0, 0.78, 0.1);
const WHITE: Color = Color::from_rgb(0.96, 0.94, 0.89);
const GREEN: Color = Color::from_rgb(0.55, 0.9, 0.45);

struct Marker {
    label: Gd<Label>,
    arrow: Gd<Polygon2D>,
}

struct Target {
    key: String,
    place: Vec2,
    color: Color,
}

pub(crate) struct Markers {
    layer: Gd<Control>,
    markers: Vec<Marker>,
}

fn spot_key(world: &World, kind: SpotKind) -> String {
    let key = match kind {
        SpotKind::Target => return format!("place.{}", world.mission().objective.id),
        SpotKind::Gear => "place.gear",
        SpotKind::Medicine => "place.medicine",
        SpotKind::Recruit => "place.recruit",
        SpotKind::BusStop => "place.bus_stop",
    };
    key.to_owned()
}

/// The most important targets come first.
fn targets(world: &World, local: usize, here: Vec2) -> Vec<Target> {
    let mission = world.mission();
    let mut found = Vec::new();
    let mut add = |key, place, color| found.push(Target { key, place, color });
    let hurry = mission.is_done() || mission.bus != Bus::Away;
    for urn in world.urns().iter().filter(|urn| urn.owner == local) {
        add("place.urn".to_owned(), urn.position, GREEN);
    }
    let is_wanted = |spot: &Spot| {
        spot.kind == SpotKind::Target && matches!(spot.stage, Stage::Open | Stage::Staying(_))
    };
    let mut spots: Vec<&Spot> = mission.spots.iter().collect();
    spots.sort_by(|a, b| {
        let distance = |spot: &Spot| spot.position.distance(here);
        distance(a).total_cmp(&distance(b))
    });
    let mut sites = 0;
    for spot in spots {
        let important = match spot.kind {
            SpotKind::Target => is_wanted(spot) && sites < MOST_SITES,
            SpotKind::BusStop => hurry,
            _ => false,
        };
        let near = spot.position.distance(here) < CURIOUS;
        sites += usize::from(is_wanted(spot));
        if important {
            add(spot_key(world, spot.kind), spot.position, GOLD);
        } else if near && mission.is_open(spot) && spot.kind != SpotKind::Target {
            add(spot_key(world, spot.kind), spot.position, WHITE);
        }
    }
    for offer in open_offers(world, local) {
        if let Some(choice) = offer.choices.get(1).or_else(|| offer.choices.first())
            && (LOOT_VISIBLE..LOOT_REACH).contains(&choice.position.distance(here))
        {
            add("place.offer".to_owned(), choice.position, GREEN);
        }
    }
    found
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

    /// `status` is where the status of the team in the upper left corner ends.
    pub(crate) fn draw(&mut self, world: &World, local: usize, camera: &Gd<Camera3D>, status: f32) {
        let here = world
            .players()
            .get(local)
            .map_or(Vec2::ZERO, |player| player.position);
        let running = world.mission().outcome.is_none();
        let found = if running {
            targets(world, local, here)
        } else {
            Vec::new()
        };
        let mut found = found
            .into_iter()
            .filter(|target| target.place.distance(here) > ARRIVED);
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
            let distance = target.place.distance(here);
            // Points behind the camera cannot be projected, so go there only a part of the way.
            let step = (target.place - here) * (10.0 / distance).min(1.0);
            let near = camera.unproject_position(ground(here + step, 1.0));
            let direction = (near - player).normalized();
            let point = if distance < 28.0 {
                camera.unproject_position(ground(target.place, 3.0))
            } else {
                middle + direction * size.length()
            };
            let (point, outside) = clamp(point, middle, EDGE, high);
            let mut point = point;
            // Signposts in the same direction stand on top of each other.
            if point.x < STATUS_WIDTH && point.y < status {
                point.y = status;
            } else if point.x > size.x - TASK.x && point.y < TASK.y {
                point.y = TASK.y;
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
            let name = marker.label.tr(&target.key);
            let text = format!("{name}\n{}", text.replace("{n}", &meters));
            marker.label.set_text(&text);
            marker.label.set_modulate(target.color);
            marker.arrow.set_color(target.color);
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
