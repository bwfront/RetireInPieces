//! Builds the town that the simulation describes, and makes roofs see-through when they are in
//! the way.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

use game_data::{Ground, Structure};
use game_sim::{Tile, Town, Vec2, World};
use godot::classes::base_material_3d::BillboardMode;
use godot::classes::{GeometryInstance3D, Label3D, Node, PackedScene};
use godot::prelude::*;

use crate::space::{ease, ground, random, upright, yaw};

const HOUSES: [&str; 4] = ["house_a", "house_b", "house_c", "house_d"];
const TREES: [&str; 2] = ["tree_green", "tree_gold"];
/// Rows of forest around the map.
const BORDER: i16 = 3;
/// How far south of the player something can hide them, and how see-through it becomes.
const HIDING_DISTANCE: f32 = 7.5;
const SEE_THROUGH: f32 = 0.72;
/// Trees this close to the player hide too much of the fight, wherever they are.
const CROWN_DISTANCE: f32 = 9.0;
const CROWN_SEE_THROUGH: f32 = 0.55;

/// Something high enough to hide the player.
struct Tall {
    position: Vec2,
    /// Half the size.
    half: Vec2,
    node: Gd<Node3D>,
    parts: Vec<Gd<GeometryInstance3D>>,
    faded: f32,
    is_tree: bool,
}

/// How see-through something should be for a player at this place.
fn see_through(player: Vec2, place: Vec2, half: Vec2, is_tree: bool) -> f32 {
    let gap = player.y - (place.y + half.y);
    let hides = (-1.5..HIDING_DISTANCE).contains(&gap) && (player.x - place.x).abs() < half.x + 1.5;
    if hides {
        SEE_THROUGH
    } else if is_tree && player.distance(place) < CROWN_DISTANCE {
        CROWN_SEE_THROUGH
    } else {
        0.0
    }
}

/// Loads each model once and places copies of it.
struct Builder {
    root: Gd<Node3D>,
    scenes: BTreeMap<String, Gd<PackedScene>>,
}

pub(crate) struct Map {
    tall: Vec<Tall>,
    builder: Builder,
}

impl Builder {
    fn put(&mut self, name: &str, place: Transform3D) -> Option<Gd<Node3D>> {
        if !self.scenes.contains_key(name) {
            let path = format!("res://assets/models/{name}.glb");
            let scene = try_load::<PackedScene>(&path).ok()?;
            self.scenes.insert(name.to_owned(), scene);
        }
        let mut node = self.scenes.get(name)?.try_instantiate_as::<Node3D>()?;
        node.set_transform(place);
        self.root.add_child(&node);
        Some(node)
    }

    fn put_at(&mut self, name: &str, point: Vec2, turn: f32, scale: f32) -> Option<Gd<Node3D>> {
        self.put(name, upright(ground(point, 0.0), turn, scale))
    }
}

/// Everything visible in a model.
fn parts(node: &Gd<Node>) -> Vec<Gd<GeometryInstance3D>> {
    let mut found: Vec<_> = node
        .clone()
        .try_cast::<GeometryInstance3D>()
        .into_iter()
        .collect();
    for child in node.get_children().iter_shared() {
        found.extend(parts(&child));
    }
    found
}

/// The model for a road tile and how many quarter turns it needs. A quarter turn moves the south
/// side to the east. `links` are north, east, south, and west.
const fn road(links: [bool; 4]) -> (&'static str, f32) {
    match links {
        [true, true, true, true] => ("tile_cross", 0.0),
        [true, true, true, false] => ("tile_tee", 0.0),
        [true, true, false, true] => ("tile_tee", 1.0),
        [true, false, true, true] => ("tile_tee", 2.0),
        [false, true, true, true] => ("tile_tee", 3.0),
        [false, true, true, false] => ("tile_corner", 0.0),
        [true, true, false, false] => ("tile_corner", 1.0),
        [true, false, false, true] => ("tile_corner", 2.0),
        [false, false, true, true] => ("tile_corner", 3.0),
        [false, true, false, _] | [false, false, false, true] => ("tile_road", 1.0),
        // A road with one neighbor leaves the town.
        [_, false, _, false] => ("tile_road", 0.0),
    }
}

impl Map {
    pub(crate) fn new(root: &Gd<Node3D>, world: &World) -> Option<Self> {
        let mut map = Self {
            tall: Vec::new(),
            builder: Builder {
                root: root.clone(),
                scenes: BTreeMap::new(),
            },
        };
        let plan = &world.balance().town;
        for tile in world.town().tiles() {
            let structure = tile.structure.and_then(|index| plan.structures.get(index));
            map.lay(tile)?;
            match structure {
                Some(structure) => map.build(tile, structure)?,
                None if tile.ground == Ground::Road => map.furnish_road(tile)?,
                None => {}
            }
            for tree in &tile.trees {
                map.plant(*tree)?;
            }
        }
        map.surround(world.town(), plan.tile)?;
        map.advertise(world.town().start())?;
        let town = world.town();
        let heading = town.bus_heading();
        let right = Vec2::new(heading.y, -heading.x);
        map.builder.put_at(
            "bus_stop",
            town.bus_stop() + right * 8.4,
            yaw(right * -1.0),
            1.0,
        )?;
        Some(map)
    }

    fn lay(&mut self, tile: &Tile) -> Option<()> {
        let (name, turns) = match tile.ground {
            Ground::Grass => ("tile_grass", random(0.0, 3.99).floor()),
            Ground::Plaza => ("tile_plaza", 0.0),
            Ground::Road => road(tile.links),
        };
        self.builder
            .put_at(name, tile.center, turns * FRAC_PI_2, 1.0)?;
        Some(())
    }

    fn build(&mut self, tile: &Tile, structure: &Structure) -> Option<()> {
        let is_house = structure.id == "house";
        let name = if is_house {
            let pick = usize::try_from(godot::global::randi()).ok()?;
            HOUSES.iter().cycle().nth(pick % HOUSES.len())?
        } else {
            structure.id.as_str()
        };
        let node = self
            .builder
            .put_at(name, tile.center, yaw(tile.facing), 1.0)?;
        let half = Vec2::new(structure.half_width, structure.half_length);
        let half = if tile.facing.y.abs() > 0.5 {
            half
        } else {
            Vec2::new(half.y, half.x)
        };
        if structure.id != "car" {
            self.tall.push(Tall {
                position: tile.center,
                half,
                parts: parts(&node.clone().upcast()),
                node,
                faded: 0.0,
                is_tree: false,
            });
        }
        let side = Vec2::new(tile.facing.y, -tile.facing.x);
        let beside = |out: f32, across: f32| tile.center + tile.facing * out + side * across;
        if is_house {
            self.builder
                .put_at("mailbox", beside(8.6, 1.6), yaw(tile.facing), 1.0)?;
            for _ in 0..2 {
                let spot = beside(random(6.4, 8.4), random(-6.0, -1.5));
                let turn = yaw(tile.facing) + random(-0.7, 0.7);
                self.builder.put_at("gnome", spot, turn, 1.0)?;
            }
            for across in [-7.6, -4.6, 4.6, 7.6] {
                self.builder
                    .put_at("hedge", beside(9.4, across), yaw(tile.facing), 1.0)?;
            }
        } else if structure.id == "garden_shed" {
            for across in [-6.0, 6.0] {
                self.builder
                    .put_at("garden_bed", beside(2.0, across), yaw(side), 1.0)?;
            }
        } else if tile.ground == Ground::Plaza {
            for across in [-7.0, 7.0] {
                let spot = beside(0.0, across);
                self.builder
                    .put_at("bench", spot, yaw(tile.center - spot), 1.0)?;
            }
        }
        Some(())
    }

    fn furnish_road(&mut self, tile: &Tile) -> Option<()> {
        let across = match tile.links {
            [_, false, _, false] => Vec2::new(1.0, 0.0),
            [false, _, false, _] => Vec2::AHEAD,
            _ => return Some(()),
        };
        for side in [-1.0, 1.0] {
            let spot = tile.center + across * (6.6 * side);
            let along = Vec2::new(across.y, across.x) * (5.0 * side);
            self.builder.put_at(
                "lamp",
                spot + along,
                yaw(tile.center - spot) - FRAC_PI_2,
                1.0,
            )?;
        }
        Some(())
    }

    fn plant(&mut self, place: Vec2) -> Option<()> {
        let pick = usize::from(random(0.0, 1.0) > 0.6);
        self.grow(pick, place, random(0.8, 1.25))
    }

    fn grow(&mut self, pick: usize, place: Vec2, scale: f32) -> Option<()> {
        let turn = random(0.0, 6.0);
        let node = self.builder.put_at(TREES.get(pick)?, place, turn, scale)?;
        self.tall.push(Tall {
            position: place,
            half: Vec2::new(1.6, 1.6) * scale,
            parts: parts(&node.clone().upcast()),
            node,
            faded: 0.0,
            is_tree: true,
        });
        Some(())
    }

    /// The town lies in the woods, so its edge does not look like the end of the world.
    fn surround(&mut self, town: &Town, tile: f32) -> Option<()> {
        let reach = town.reach();
        let steps = |reach: f32| {
            let first = tile.mul_add(0.5 - f32::from(BORDER), -reach);
            (0..i16::MAX)
                .map(move |index| f32::from(index).mul_add(tile, first))
                .take_while(move |place| *place < -first + 1.0)
        };
        for x in steps(reach.x) {
            for y in steps(reach.y) {
                let center = Vec2::new(x, y);
                if x.abs() < reach.x && y.abs() < reach.y {
                    continue;
                }
                let leaves_town = y < 0.0 && (x - town.start().x).abs() < 1.0;
                let name = if leaves_town {
                    "tile_road"
                } else {
                    "tile_grass"
                };
                self.builder.put_at(name, center, 0.0, 1.0)?;
                if leaves_town {
                    continue;
                }
                for _ in 0..5 {
                    let shift = Vec2::new(random(-9.0, 9.0), random(-9.0, 9.0));
                    let pick = usize::from(random(0.0, 1.0) > 0.7);
                    self.grow(pick, center + shift, random(1.0, 1.7))?;
                }
            }
        }
        self.builder
            .put("hills", upright(Vector3::new(0.0, -1.0, 0.0), 0.0, 1.0))?;
        let pigeon = Vec2::new(town.start().x, reach.y + 75.0);
        self.builder.put_at("pigeon", pigeon, 0.0, 1.0)?;
        Some(())
    }

    /// The government says goodbye where the bus drops everyone off.
    fn advertise(&mut self, start: Vec2) -> Option<()> {
        let place = start + Vec2::new(-8.6, 4.0);
        let mut board = self.builder.put_at("billboard", place, 0.45, 1.0)?;
        for (key, height, size, tint) in [
            ("poster.thanks_for_leaving", 1.86, 44, "8F2F25"),
            ("poster.program", 1.48, 21, "4A4A52"),
        ] {
            let mut text = Label3D::new_alloc();
            text.set_position(Vector3::new(0.0, height, 0.1));
            text.set_pixel_size(0.0075);
            text.set_modulate(Color::from_html(tint)?);
            text.set_text(key);
            text.set_font_size(size);
            text.set_outline_size(0);
            text.set_width(530.0);
            text.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
            text.set_billboard_mode(BillboardMode::DISABLED);
            board.add_child(&text);
        }
        Some(())
    }

    /// Replaces the target with what is left of it.
    pub(crate) fn blow_up(&mut self, point: Vec2, name: &str) {
        let closest = self
            .tall
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let distance = |tall: &Tall| tall.position.distance(point);
                distance(a).total_cmp(&distance(b))
            })
            .map(|(index, _)| index);
        let Some(index) = closest else {
            return;
        };
        let ruin = self.tall.remove(index);
        self.builder.put(name, ruin.node.get_transform());
        ruin.node.free();
    }

    /// Fades whatever stands between the player and the camera, which looks from the south, and the
    /// trees around them.
    pub(crate) fn update(&mut self, player: Vec2, seconds: f32) {
        let share = ease(9.0, seconds);
        for tall in &mut self.tall {
            let wanted = see_through(player, tall.position, tall.half, tall.is_tree);
            if (wanted - tall.faded).abs() < 0.002 {
                continue;
            }
            tall.faded = (wanted - tall.faded).mul_add(share, tall.faded);
            if tall.faded < 0.01 && wanted <= 0.0 {
                tall.faded = 0.0;
            }
            for part in &mut tall.parts {
                part.set_transparency(tall.faded);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CROWN_DISTANCE, Vec2, road, see_through};

    #[test]
    fn nothing_hides_the_player() {
        let half = Vec2::new(1.6, 1.6);
        let seen =
            |x: f32, y: f32, is_tree| see_through(Vec2::ZERO, Vec2::new(x, y), half, is_tree);
        assert!(seen(0.0, -4.0, true) > 0.5, "a tree in front of the player");
        assert!(
            seen(0.0, -4.0, false) > 0.5,
            "a roof in front of the player"
        );
        assert!(seen(5.0, 3.0, true) > 0.0, "a tree next to the player");
        assert!(seen(5.0, 3.0, false) <= 0.0, "a house behind the player");
        assert!(
            seen(CROWN_DISTANCE + 1.0, 0.0, true) <= 0.0,
            "a tree far away"
        );
    }

    /// Which sides each model connects before turning: north, east, south, and west.
    fn sides(name: &str) -> [bool; 4] {
        match name {
            "tile_cross" => [true; 4],
            "tile_tee" => [true, true, true, false],
            "tile_corner" => [false, true, true, false],
            _ => [true, false, true, false],
        }
    }

    #[test]
    fn roads_continue_on_every_linked_side() {
        for bits in 0..16_u8 {
            let links = [1, 2, 4, 8].map(|bit| bits & bit != 0);
            let (name, turns) = road(links);
            let mut open = sides(name);
            for turn in [0.5, 1.5, 2.5] {
                if turns > turn {
                    // South moves to the east, east to the north, and so on.
                    open.rotate_left(1);
                }
            }
            for (link, open) in links.iter().zip(open) {
                assert!(!link || open, "{links:?} got {name} turned {turns}");
            }
        }
    }
}
