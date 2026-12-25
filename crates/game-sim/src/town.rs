use game_data::{Ground, SpotKind, TownPlan};

use crate::Vec2;
use crate::grid::Grid;
use crate::layout::{Layout, SIDES};
use crate::math::Rng;

/// A solid box.
#[derive(Debug, Clone, Copy)]
struct Solid {
    center: Vec2,
    half: Vec2,
}

impl Solid {
    fn nearest(&self, point: Vec2) -> Vec2 {
        Vec2::new(
            point
                .x
                .clamp(self.center.x - self.half.x, self.center.x + self.half.x),
            point
                .y
                .clamp(self.center.y - self.half.y, self.center.y + self.half.y),
        )
    }

    /// Moves a circle out of the box through the closest side.
    fn push_out(&self, point: Vec2, radius: f32) -> Vec2 {
        let nearest = self.nearest(point);
        let offset = point - nearest;
        if let Some(outward) = offset.direction() {
            return if offset.length() < radius {
                nearest + outward * radius
            } else {
                point
            };
        }
        let inside = point - self.center;
        let (deep_x, deep_y) = (self.half.x - inside.x.abs(), self.half.y - inside.y.abs());
        if deep_x < deep_y {
            let edge = (self.half.x + radius).copysign(inside.x);
            Vec2::new(self.center.x + edge, point.y)
        } else {
            let edge = (self.half.y + radius).copysign(inside.y);
            Vec2::new(point.x, self.center.y + edge)
        }
    }
}

/// One square of the map.
#[derive(Debug, Clone)]
pub struct Tile {
    pub center: Vec2,
    pub ground: Ground,
    /// Index into the structures of the balance data.
    pub structure: Option<usize>,
    /// Where the front of the structure looks. Always has length 1.
    pub facing: Vec2,
    /// Whether a road continues to the north, east, south, and west.
    pub links: [bool; 4], // not-balance: four sides
    pub trees: Vec<Vec2>,
    solids: Vec<Solid>,
}

/// The map: tiles, and everything solid on them.
#[derive(Debug, Clone)]
pub struct Town {
    grid: Grid,
    tiles: Vec<Tile>,
    start: Vec2,
    bus_stop: Vec2,
    /// The direction in which the bus stands.
    bus_heading: Vec2,
}

/// Where something can be done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    pub(crate) kind: SpotKind,
    pub(crate) position: Vec2,
}

fn side_direction(side: usize) -> Vec2 {
    let (east, south) = SIDES.get(side).copied().unwrap_or_default();
    let unit = |step: isize| match step.signum() {
        1 => 1.0,
        0 => 0.0,
        _ => -1.0,
    };
    Vec2::new(unit(east), -unit(south))
}

/// Scatters trees next to the building, but not in front of it.
fn plant_trees(
    plan: &TownPlan,
    rng: &mut Rng,
    center: Vec2,
    facing: Vec2,
    building: Option<Solid>,
) -> Vec<Vec2> {
    let reach = plan.tile.mul_add(0.5, -2.0);
    let wanted = if building.is_some() {
        plan.trees_per_house
    } else {
        plan.trees_per_grove
    };
    let mut trees: Vec<Vec2> = Vec::new();
    for _ in 0..u8::MAX {
        if trees.len() >= usize::from(wanted) {
            break;
        }
        let shift = Vec2::new(rng.range(-reach, reach), rng.range(-reach, reach));
        let tree = center + shift;
        let free = building.is_none_or(|solid| {
            let before = shift.dot(facing) > 0.0;
            !before && solid.nearest(tree).distance(tree) > 2.0
        });
        if free && trees.iter().all(|other| other.distance(tree) > 2.0 * 2.0) {
            trees.push(tree);
        }
    }
    trees
}

impl Town {
    pub(crate) fn new(plan: &TownPlan, layout: Layout, rng: &mut Rng) -> Self {
        let Layout {
            grid,
            lots,
            start,
            bus_stop,
        } = layout;
        let tiles: Vec<Tile> = lots
            .iter()
            .enumerate()
            .map(|(cell, lot)| {
                let links = SIDES.map(|(east, south)| {
                    grid.step(cell, east, south)
                        .and_then(|next| lots.get(next))
                        .is_some_and(|next| next.ground == Ground::Road)
                });
                // The camera looks north, so fronts to the south are nicest to look at.
                let side = [2, 1, 3, 0] // not-balance: indexes of the sides
                    .into_iter()
                    .find(|side| links.get(*side) == Some(&true))
                    .unwrap_or(2);
                let facing = side_direction(side);
                let center = grid.center(cell);
                let building = lot
                    .structure
                    .and_then(|index| plan.structures.get(index))
                    .map(|item| {
                        let half = if facing.y.abs() > 0.0 {
                            Vec2::new(item.half_width, item.half_length)
                        } else {
                            Vec2::new(item.half_length, item.half_width)
                        };
                        Solid { center, half }
                    });
                let trees = if lot.ground == Ground::Grass {
                    plant_trees(plan, rng, center, facing, building)
                } else {
                    Vec::new()
                };
                let radius = plan.tree_radius;
                let trunks = trees.iter().map(|tree| Solid {
                    center: *tree,
                    half: Vec2::new(radius, radius),
                });
                Tile {
                    center,
                    ground: lot.ground,
                    structure: lot.structure,
                    facing,
                    links,
                    solids: building.into_iter().chain(trunks).collect(),
                    trees,
                }
            })
            .collect();
        let upright = tiles.get(bus_stop).is_none_or(|tile| {
            let [north, _, south, _] = tile.links;
            north || south
        });
        Self {
            start: grid.center(start),
            bus_stop: grid.center(bus_stop),
            bus_heading: if upright {
                Vec2::AHEAD
            } else {
                Vec2::new(1.0, 0.0)
            },
            tiles,
            grid,
        }
    }

    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// Where the team gets off the bus.
    pub const fn start(&self) -> Vec2 {
        self.start
    }

    pub const fn bus_stop(&self) -> Vec2 {
        self.bus_stop
    }

    pub const fn bus_heading(&self) -> Vec2 {
        self.bus_heading
    }

    /// From the middle of the map to its edges.
    pub fn reach(&self) -> Vec2 {
        self.grid.reach()
    }

    /// Every place where something can be done, including the bus stop.
    pub(crate) fn places(&self, plan: &TownPlan, distance: f32) -> Vec<Place> {
        let mut places: Vec<Place> = self
            .tiles
            .iter()
            .filter_map(|tile| {
                let item = plan.structures.get(tile.structure?)?;
                let step = item.half_length + distance;
                Some(Place {
                    kind: item.spot?,
                    position: tile.center + tile.facing * step,
                })
            })
            .collect();
        places.push(Place {
            kind: SpotKind::BusStop,
            position: self.bus_stop,
        });
        places
    }

    /// The middle of the waiting bus.
    pub fn bus_place(&self, bus: &game_data::Bus) -> Vec2 {
        let right = Vec2::new(self.bus_heading.y, -self.bus_heading.x);
        self.bus_stop + right * bus.lane
    }

    /// The waiting bus is as solid as a house.
    pub(crate) fn park_bus(&mut self, bus: &game_data::Bus) {
        let (long, wide) = (bus.half_length, bus.half_width);
        let solid = Solid {
            center: self.bus_place(bus),
            half: Vec2::new(
                self.bus_heading
                    .x
                    .abs()
                    .mul_add(long, self.bus_heading.y.abs() * wide),
                self.bus_heading
                    .y
                    .abs()
                    .mul_add(long, self.bus_heading.x.abs() * wide),
            ),
        };
        let cell = self.grid.cell(self.bus_stop);
        if let Some(tile) = self.tiles.get_mut(cell) {
            tile.solids.push(solid);
        }
    }

    pub(crate) fn release_bus(&mut self) {
        let cell = self.grid.cell(self.bus_stop);
        if let Some(tile) = self.tiles.get_mut(cell) {
            tile.solids.pop();
        }
    }

    fn solids_at(&self, point: Vec2) -> &[Solid] {
        self.tiles
            .get(self.grid.cell(point))
            .map_or(&[], |tile| &tile.solids)
    }

    /// Moves a circle out of everything solid and back onto the map.
    pub(crate) fn keep_free(&self, point: Vec2, radius: f32) -> Vec2 {
        let mut point = point;
        for solid in self.solids_at(point) {
            point = solid.push_out(point, radius);
        }
        self.keep_inside(point, radius)
    }

    /// Moves a circle back onto the map, whatever stands there.
    pub(crate) fn keep_inside(&self, point: Vec2, radius: f32) -> Vec2 {
        let reach = self.reach();
        let (side, end) = (reach.x - radius, reach.y - radius);
        Vec2::new(point.x.clamp(-side, side), point.y.clamp(-end, end))
    }

    /// Whether a circle at this point touches something solid or leaves the map.
    pub fn is_blocked(&self, point: Vec2, radius: f32) -> bool {
        let reach = self.reach();
        point.x.abs() + radius > reach.x
            || point.y.abs() + radius > reach.y
            || self
                .solids_at(point)
                .iter()
                .any(|solid| solid.nearest(point).distance(point) < radius)
    }

    /// Whether something of this radius can move straight from one point to the other.
    pub fn is_clear(&self, from: Vec2, to: Vec2, radius: f32) -> bool {
        let path = to - from;
        let Some(direction) = path.direction() else {
            return true;
        };
        let length = path.length();
        let mut gone = 0.0;
        for _ in 0..self.grid.len() {
            if gone >= length {
                return true;
            }
            if self.is_blocked(from + direction * gone, radius) {
                return false;
            }
            gone += 1.0;
        }
        false
    }
}
