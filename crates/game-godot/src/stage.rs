//! Shows the simulation: pensioners, enemies, bullets, and what falls from the sky.

use std::collections::BTreeMap;

use game_sim::{Event, Outcome, Vec2, World};
use godot::classes::base_material_3d::{ShadingMode, Transparency};
use godot::classes::{CylinderMesh, Mesh, SphereMesh, StandardMaterial3D};
use godot::prelude::*;

use crate::arsenal::Arsenal;
use crate::batch::{Batch, mesh};
use crate::effects::{Effects, Piece};
use crate::figure::{Figure, Track};
use crate::map::Map;
use crate::points::Points;
use crate::space::{ease, ground, mix, random, turn, upright, yaw};
use crate::things::Things;
use crate::waves::Waves;

/// Height from which droppings appear to fall.
const SKY: f32 = 45.0;
const PHONE_SIZE: f32 = 2.4;
const GNOME_SIZE: f32 = 2.6;
const FLAMES_PER_SECOND: f32 = 7.0;
/// The pigeon's shadow crosses the town in this many seconds.
const FLIGHT_SECONDS: f32 = 5.0;
const FLIGHT_REACH: f32 = 90.0;

/// How a kind of enemy looks: its model has the name of its ID.
struct Horde {
    batch: Batch,
    size: f32,
    /// Those with legs hop, everything else rolls.
    walks: bool,
}

pub(crate) struct Stage {
    /// Holds everything that belongs to the figures.
    crowd: Gd<Node3D>,
    figures: Vec<Figure>,
    map: Map,
    things: Things,
    points: Points,
    waves: Waves,
    hordes: Vec<Horde>,
    arsenal: Arsenal,
    gnomes: Batch,
    /// What is left of a site after the explosion.
    ruin: Option<String>,
    site_blast: f32,
    phones: Batch,
    shadows: Batch,
    falling: Batch,
    flight: Batch,
    /// Where the pigeon's shadow is, from 0 to 1.
    flown: f32,
    /// Kind of enemy and where it is.
    tracks: BTreeMap<u32, (usize, Track)>,
    effects: Effects,
    age: f32,
}

pub(crate) fn flat_material(color: Color, see_through: bool) -> Gd<StandardMaterial3D> {
    let mut material = StandardMaterial3D::new_gd();
    material.set_albedo(color);
    if see_through {
        material.set_transparency(Transparency::ALPHA);
        material.set_shading_mode(ShadingMode::UNSHADED);
    }
    material
}

fn shadow_mesh(strength: f32) -> Gd<Mesh> {
    let mut disc = CylinderMesh::new_gd();
    disc.set_top_radius(1.0);
    disc.set_bottom_radius(1.0);
    disc.set_height(0.02);
    disc.set_material(&flat_material(
        Color::from_rgba(0.1, 0.03, 0.12, strength),
        true,
    ));
    disc.upcast()
}

fn dropping_mesh() -> Gd<Mesh> {
    let mut ball = SphereMesh::new_gd();
    ball.set_radial_segments(10);
    ball.set_rings(5);
    ball.set_material(&flat_material(Color::from_rgb(0.96, 0.94, 0.88), false));
    ball.upcast()
}

const fn size_of(id: &str) -> f32 {
    // Scooters look tiny next to people.
    if id.len() == "scooter".len() && matches!(id.as_bytes(), b"scooter") {
        1.35
    } else {
        1.2
    }
}

/// The pensioners, below a node of their own.
fn cast(root: &Gd<Node3D>, world: &World) -> Option<(Gd<Node3D>, Vec<Figure>)> {
    let mut crowd = Node3D::new_alloc();
    root.clone().add_child(&crowd);
    let players = world.players().iter().enumerate();
    let figures = players.map(|(index, player)| {
        let person = world.balance().characters.get(player.character)?;
        Figure::new(&mut crowd, (index, person.id.as_str()), player.position)
    });
    let figures = figures.collect::<Option<Vec<_>>>();
    if figures.is_none() {
        crowd.queue_free();
    }
    figures.map(|figures| (crowd, figures))
}

impl Stage {
    /// Loads everything a run shows, or `None` when a model is missing.
    pub(crate) fn new(root: &Gd<Node3D>, world: &World) -> Option<Self> {
        let map = Map::new(root, world)?;
        let mut root = root.clone();
        let (crowd, figures) = cast(&root, world)?;
        let enemies = &world.balance().enemies;
        let ids: Vec<&str> = enemies.iter().map(|enemy| enemy.id.as_str()).collect();
        // Sleeping guards come on top of those who are awake.
        let most = i32::try_from(world.balance().director.max_alive).ok()? * 2;
        let hordes = ids
            .iter()
            .map(|id| {
                Some(Horde {
                    batch: Batch::new(&mut root, &mesh(id)?, most, true),
                    size: size_of(id),
                    walks: id.starts_with("scammer"),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            crowd,
            figures,
            map,
            things: Things::new(&mut root)?,
            points: Points::new(&mut root)?,
            waves: Waves::new(&mut root),
            hordes,
            arsenal: Arsenal::new(&mut root, world)?,
            gnomes: Batch::new(&mut root, &mesh("gnome")?, 60, true),
            ruin: world.mission().objective.ruin.clone(),
            site_blast: world.mission().objective.blast_radius,
            phones: Batch::new(&mut root, &mesh("phone")?, 200, true),
            shadows: Batch::new(&mut root, &shadow_mesh(0.55), 24, false),
            falling: Batch::new(&mut root, &dropping_mesh(), 24, true),
            flight: Batch::new(&mut root, &shadow_mesh(0.3), 3, false),
            flown: 1.0,
            tracks: BTreeMap::new(),
            effects: Effects::new(&mut root, &ids)?,
            age: 0.0,
        })
    }

    /// Shows other people in the same town.
    pub(crate) fn recast(&mut self, root: &Gd<Node3D>, world: &World) {
        if let Some((crowd, figures)) = cast(root, world) {
            self.figures = figures;
            std::mem::replace(&mut self.crowd, crowd).queue_free();
        }
        self.tracks.clear();
    }

    /// Takes over the state after a simulation step.
    pub(crate) fn advance(&mut self, world: &World) {
        for (figure, player) in self.figures.iter_mut().zip(world.players()) {
            figure.advance(player);
        }
        let mut tracks = BTreeMap::new();
        for enemy in world.enemies() {
            let old = self.tracks.get(&enemy.id).map(|(_, track)| track);
            let track = Track {
                before: old.map_or(enemy.position, |track| track.now),
                now: enemy.position,
                yaw: old.map_or_else(|| random(0.0, 6.0), |track| track.yaw),
            };
            tracks.insert(enemy.id, (enemy.kind, track));
        }
        self.tracks = tracks;
        for event in world.events() {
            for (index, figure) in self.figures.iter_mut().enumerate() {
                figure.notice(index, event);
            }
            self.react(world, event);
            self.waves.react(world, event);
            let muzzle = match event {
                Event::Shot { player, .. } => self.figures.get(*player).and_then(Figure::muzzle),
                _ => None,
            };
            self.arsenal.react(world, event, muzzle, &mut self.effects);
        }
    }

    fn react(&mut self, world: &World, event: &Event) {
        match event {
            Event::Shot { player, weapon, .. } => {
                let shooter = world.players().get(*player);
                let shooter = shooter.filter(|shooter| shooter.weapon() == *weapon);
                if let Some((figure, shooter)) = self.figures.get_mut(*player).zip(shooter) {
                    figure.fire(shooter);
                }
            }
            Event::Dashed { player } => {
                if let Some(figure) = self.figures.get(*player) {
                    let position = ground(figure.track.now, 0.2);
                    self.effects.dust(position, 6, 0.28);
                }
            }
            Event::Hit { position } => {
                let piece = Piece::new(ground(*position, 0.9), 0.09, (0.5, 1.1));
                self.effects.sparks.add(piece);
            }
            Event::EnemyDied {
                kind,
                position,
                velocity,
            } => self.wreck(*kind, *position, *velocity),
            Event::Blast { position, radius } => self.effects.blast(*position, *radius, 0.45),
            Event::SiteExploded { position } => {
                if let Some(ruin) = &self.ruin {
                    self.map.blow_up(*position, ruin);
                }
                let reach = self.site_blast;
                for _ in 0..12 {
                    let shift = Vec2::new(random(-0.7, 0.7), random(-0.35, 0.85)) * reach;
                    let size = random(0.4, 1.0) * reach;
                    self.effects
                        .blast(*position + shift, size, random(0.5, 1.8));
                }
                self.effects.dust(ground(*position, 2.0), 30, reach * 0.17);
            }
            Event::DroppingLanded { position, radius } => {
                let size = radius / 1.2;
                let stain = Piece::new(ground(*position, 0.04), 40.0, (size * 0.6, size));
                self.effects.stains.add(stain);
                self.effects.dust(ground(*position, 0.5), 9, 0.42);
            }
            Event::PlayerDied { position, .. } => {
                self.effects.dust(ground(*position, 0.8), 12, 0.5);
            }
            Event::PlayerArrived { player } | Event::ItemTaken { player, .. } => {
                if let Some(figure) = self.figures.get(*player) {
                    let position = ground(figure.track.now, 0.4);
                    self.effects.dust(position, 8, 0.4);
                }
            }
            Event::PigeonCame => self.flown = 0.0,
            Event::OfferDropped { position } | Event::SpotUsed { position, .. } => {
                self.effects.dust(ground(*position, 0.4), 6, 0.5);
            }
            Event::PlayerHurt { .. }
            | Event::Thrown { .. }
            | Event::UrnTaken { .. }
            | Event::PillsTaken { .. }
            | Event::QueueOver { .. }
            | Event::JobDone
            | Event::Struck { .. }
            | Event::Splash { .. }
            | Event::Zapped { .. }
            | Event::Stuck { .. }
            | Event::Caught { .. }
            | Event::Batted { .. }
            | Event::GadgetUsed { .. }
            | Event::GadgetBurst { .. }
            | Event::FireSpread { .. }
            | Event::Frenzy { .. }
            | Event::Refused { .. }
            | Event::BusArrived
            | Event::BusLeft
            | Event::LastStand { .. }
            | Event::LevelUp { .. }
            | Event::MagnetTaken { .. }
            | Event::CardsPicked
            | Event::PointTaken { .. }
            | Event::Evolved { .. }
            | Event::Wounded { .. } => {}
        }
    }

    /// How much flies around, from 0 to 1.
    pub(crate) fn set_amount(&mut self, share: f32) {
        self.effects.set_amount(share);
        self.arsenal.set_amount(share);
    }

    /// Where the feet of a player are in the picture.
    pub(crate) fn feet(&self, player: usize, share: f32) -> Vec2 {
        let figure = self.figures.get(player);
        figure.map_or(Vec2::ZERO, |figure| figure.place(share))
    }

    fn wreck(&mut self, kind: usize, position: Vec2, velocity: Vec2) {
        let size = self.hordes.get(kind).map_or(1.0, |horde| horde.size);
        let mut wreck = Piece::new(ground(position, 0.4), random(1.2, 2.2), (size, size));
        wreck.velocity = ground(velocity * 0.5, 0.0)
            + Vector3::new(random(-3.0, 3.0), random(5.0, 9.0), random(-3.0, 3.0));
        wreck.spin = Vector3::new(random(-9.0, 9.0), random(-6.0, 6.0), random(-9.0, 9.0));
        wreck.falls = true;
        if let Some(layer) = self.effects.wrecks.get_mut(kind) {
            layer.add(wreck);
        }
        self.effects.dust(ground(position, 0.5), 2, 0.3);
    }

    /// Draws one frame for the local player. `share` is how much of the next step has passed.
    pub(crate) fn draw(&mut self, world: &World, local: usize, share: f32, seconds: f32) {
        self.age += seconds;
        let outcome = world.mission().outcome;
        let has_won = matches!(outcome, Some(Outcome::Escaped { .. }));
        for (index, (figure, player)) in self.figures.iter_mut().zip(world.players()).enumerate() {
            figure.expect(world.landing_place(index));
            if has_won {
                figure.celebrate();
            }
            figure.update(player, share, seconds);
            for (place, count, size) in figure.take_dust() {
                self.effects.dust(place, count, size);
            }
        }
        if let Some(player) = world.players().get(local) {
            self.map.update(player.position, seconds);
        }
        self.things.draw(world, seconds);
        self.draw_hordes(world, share, seconds);
        let behind = (1.0 - share) * world.seconds_per_tick();
        self.points.draw(world, behind, seconds);
        self.waves.update(seconds);
        self.arsenal.draw(world, behind, seconds);
        let gnomes = (0..world.players().len()).flat_map(|index| {
            let places = game_sim::gnome_places(world, index).into_iter();
            places.map(move |place| (index, place))
        });
        self.gnomes.show(gnomes.map(|(index, place)| {
            let center = world.players().get(index).map_or(place, |p| p.position);
            let hop = (self.age * 9.0).sin().abs() * 0.3;
            upright(ground(place, hop), yaw(place - center), GNOME_SIZE)
        }));
        self.burn(world, seconds);
        let spin = self.age * 14.0;
        self.phones.show(world.throws().iter().map(|throw| {
            let place = throw.position - throw.velocity * behind;
            upright(ground(place, 1.1), spin, PHONE_SIZE)
        }));
        self.draw_droppings(world);
        self.fly(world, local, seconds);
        self.effects.update(seconds);
    }

    /// Little flames on everyone who burns.
    fn burn(&mut self, world: &World, seconds: f32) {
        for enemy in world.enemies().iter().filter(|enemy| enemy.is_burning()) {
            if random(0.0, 1.0) < FLAMES_PER_SECOND * seconds {
                let shift = Vec2::new(random(-0.4, 0.4), random(-0.4, 0.4));
                let place = ground(enemy.position + shift, random(0.6, 1.3));
                let mut flame = Piece::new(place, 0.35, (0.8, 0.3));
                flame.velocity = Vector3::new(0.0, 2.2, 0.0);
                self.effects.sparks.add(flame);
            }
        }
    }

    fn draw_hordes(&mut self, world: &World, share: f32, seconds: f32) {
        let targets: Vec<Vec2> = world
            .players()
            .iter()
            .filter(|player| player.is_alive())
            .map(|player| player.position)
            .collect();
        let quick = ease(9.0, seconds);
        for ((_, track), enemy) in self.tracks.values_mut().zip(world.enemies()) {
            if !enemy.awake {
                continue;
            }
            let closest = targets
                .iter()
                .min_by(|a, b| a.distance(track.now).total_cmp(&b.distance(track.now)));
            // Far away they look where they go, close by they look at their victim.
            let wanted = match closest {
                Some(target) if target.distance(track.now) < 12.0 => *target - track.now,
                _ => enemy.velocity,
            };
            if wanted.length() > 0.2 {
                track.yaw = turn(track.yaw, yaw(wanted), quick);
            }
        }
        for (kind, horde) in self.hordes.iter_mut().enumerate() {
            let (size, walks, age) = (horde.size, horde.walks, self.age);
            let places = self.tracks.values().filter(|(other, _)| *other == kind);
            horde.batch.show(places.map(|(_, track)| {
                let place = mix(track.before, track.now, share);
                let moving = track.before.distance(track.now) > 0.01;
                let phase = (track.now.x + track.now.y).mul_add(2.0, age * 2.0);
                let hop = if walks && moving {
                    phase.sin().abs() * 0.12
                } else {
                    0.0
                };
                upright(ground(place, hop), track.yaw, size)
            }));
        }
    }

    fn draw_droppings(&mut self, world: &World) {
        let warning = world.balance().droppings.warning_seconds;
        self.shadows.show(world.droppings().iter().map(|dropping| {
            let near = 1.0 - (dropping.fall / warning).clamp(0.0, 1.0);
            let size = dropping.radius * near.mul_add(0.7, 0.3);
            let flat = Basis::from_scale(Vector3::new(size, 1.0, size));
            Transform3D::new(flat, ground(dropping.position, 0.05))
        }));
        self.falling.show(world.droppings().iter().map(|dropping| {
            let height = SKY * (dropping.fall / warning).clamp(0.0, 1.0);
            let stretched = Basis::from_scale(Vector3::new(1.5, 2.6, 1.5));
            Transform3D::new(stretched, ground(dropping.position, height))
        }));
    }

    /// The pigeon's shadow passes over the player: a body and two flapping wings.
    fn fly(&mut self, world: &World, local: usize, seconds: f32) {
        if self.flown >= 1.0 {
            self.flight.show(std::iter::empty());
            return;
        }
        self.flown += seconds / FLIGHT_SECONDS;
        let Some(player) = world.players().get(local) else {
            return;
        };
        let along = FLIGHT_REACH * self.flown.mul_add(2.0, -1.0);
        let center = player.position + Vec2::new(along, along * -0.35);
        let flap = (self.age * 5.0).sin().mul_add(0.25, 0.9);
        let shapes = [
            (Vec2::ZERO, Vector3::new(15.0, 1.0, 6.5)),
            (
                Vec2::new(0.0, 14.0 * flap),
                Vector3::new(6.0, 1.0, 15.0 * flap),
            ),
            (
                Vec2::new(0.0, -14.0 * flap),
                Vector3::new(6.0, 1.0, 15.0 * flap),
            ),
        ];
        self.flight.show(shapes.into_iter().map(|(shift, size)| {
            Transform3D::new(Basis::from_scale(size), ground(center + shift, 0.06))
        }));
    }
}
