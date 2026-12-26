//! Shows the enemies: every kind is one batch, and a shader moves arms, legs, wheels, and wings.

mod looks;
mod marks;
mod parcels;
mod puppets;
mod remains;

use std::collections::BTreeMap;

use game_data::Balance;
use game_sim::{Act, Enemy, Event, Vec2, World};
use godot::prelude::*;

use crate::effects::{Effects, Piece};
use crate::space::{ease, ground, mix, random, turn, upright, yaw};
pub(crate) use looks::shine;
use looks::{Gait, Look, look};
use marks::{Marks, Style, circle};
use parcels::Parcels;
use puppets::{Pose, Puppets, material, puppet};
use remains::{Last, Remains};

const HIT_SECONDS: f32 = 0.11;
/// What the shader calls a rush, and how long the arm stays down after a throw.
const RUSH: f32 = 2.0;
const FOLLOW_SECONDS: f32 = 0.22;
const STARS_PER_SECOND: f32 = 9.0;
const MOST_REMAINS: usize = 320;
/// Whoever moves farther than this in one step starts anew somewhere else.
const JUMP: f32 = 4.0;
const HEALED: Color = Color::from_rgba(0.1, 1.0, 0.4, 0.5);
const SHADOW: Color = Color::from_rgba(0.08, 0.04, 0.14, 0.4);

/// One enemy between two steps of the simulation.
struct Track {
    kind: usize,
    before: Vec2,
    now: Vec2,
    yaw: f32,
    /// Of the steps, from 0 to 1.
    phase: f32,
    /// Compared to its usual speed, from 0 to 1.
    speed: f32,
    health: f32,
    /// How fresh the last hit is, from 1 to 0.
    hit: f32,
    /// See the shader: takes aim from 0 to 1, attacks up to 2, dazed below 0.
    act: f32,
    size: f32,
    tint: Option<Color>,
    alive: bool,
}

struct Kind {
    puppets: Puppets,
    look: Look,
    /// Collected anew for every frame.
    poses: Vec<Pose>,
}

pub(crate) struct Horde {
    kinds: Vec<Kind>,
    tracks: BTreeMap<u32, Track>,
    remains: Vec<Remains>,
    marks: Marks,
    parcels: Parcels,
}

fn elite_shine(balance: &Balance, elite: Option<usize>) -> Option<Color> {
    let elite = balance.elites.list.get(elite?)?;
    Some(shine(&elite.id))
}

impl Horde {
    /// Loads the models of all enemies, or `None` when one is missing.
    pub(crate) fn new(root: &mut Gd<Node3D>, world: &World) -> Option<Self> {
        let kinds = world.balance().enemies.iter().map(|enemy| {
            let look = look(&enemy.id);
            let mut material = material("horde")?;
            let gait = match look.gait {
                Gait::Rolls => 0,
                Gait::Walks => 1,
                Gait::Flies => 2,
            };
            material.set_shader_parameter("gait", &gait.to_variant());
            material.set_shader_parameter("stride", &look.stride.to_variant());
            material.set_shader_parameter("raise", &look.raise.to_variant());
            let puppets = Puppets::new(root, &puppet(&enemy.id)?, &material, look.shadow);
            Some(Kind {
                puppets,
                look,
                poses: Vec::new(),
            })
        });
        let kinds = kinds.collect::<Option<Vec<_>>>()?;
        Some(Self {
            kinds,
            tracks: BTreeMap::new(),
            remains: Vec::new(),
            marks: Marks::new(root)?,
            parcels: Parcels::new(root, world)?,
        })
    }

    /// Everything starts anew, without any deaths.
    pub(crate) fn forget(&mut self) {
        self.tracks.clear();
        self.remains.clear();
    }

    /// Takes over the state after a simulation step.
    pub(crate) fn advance(&mut self, world: &World, effects: &mut Effects) {
        for event in world.events() {
            if let Event::EnemyDied {
                id,
                elite,
                velocity,
                ..
            } = event
            {
                self.bury(world.balance(), *id, *elite, *velocity, effects);
            }
        }
        for track in self.tracks.values_mut() {
            track.alive = false;
        }
        let seconds = world.seconds_per_tick();
        for enemy in world.enemies() {
            self.follow(world.balance(), enemy, seconds);
        }
        self.tracks.retain(|_, track| track.alive);
    }

    fn follow(&mut self, balance: &Balance, enemy: &Enemy, seconds: f32) {
        let (Some(kind), Some(stats)) =
            (self.kinds.get(enemy.kind), balance.enemies.get(enemy.kind))
        else {
            return;
        };
        let look = kind.look;
        let track = self.tracks.entry(enemy.id).or_insert_with(|| Track {
            kind: enemy.kind,
            before: enemy.position,
            now: enemy.position,
            yaw: yaw(enemy.facing),
            phase: random(0.0, 1.0),
            speed: 0.0,
            health: enemy.health,
            hit: 0.0,
            act: 0.0,
            size: look.size * enemy.size,
            tint: elite_shine(balance, enemy.elite),
            alive: true,
        });
        track.alive = true;
        track.before = track.now;
        track.now = enemy.position;
        if track.now.distance(track.before) > JUMP {
            track.before = track.now;
        }
        let gone = track.now.distance(track.before);
        track.phase = (track.phase + gone / (look.step * enemy.size)).fract();
        let speed = (gone / (stats.speed * seconds).max(0.001)).min(1.0);
        track.speed = (speed - track.speed).mul_add(0.2, track.speed);
        // Under constant fire it flickers instead of staying white.
        track.hit = if track.hit <= 0.0 && enemy.health < track.health - 0.5 {
            1.0
        } else {
            (track.hit - seconds / HIT_SECONDS).max(0.0)
        };
        track.health = enemy.health;
        track.act = match enemy.act {
            Act::Dazed { .. } => -1.0,
            Act::Rush { .. } => RUSH,
            Act::WindUp { .. } => enemy.windup(stats).unwrap_or(0.0).min(0.999),
            // The arm comes down fast after a throw.
            Act::Free if track.act >= 0.9 && track.act < 1.0 => RUSH,
            Act::Free if track.act > 1.0 => {
                let left = track.act - seconds / FOLLOW_SECONDS;
                if left > 1.0 { left } else { 0.0 }
            }
            Act::Free => 0.0,
        };
        track.yaw = turn(track.yaw, yaw(enemy.facing), ease(18.0, seconds));
        track.tint = elite_shine(balance, enemy.elite).or_else(|| enemy.healing.then_some(HEALED));
    }

    fn bury(
        &mut self,
        balance: &Balance,
        id: u32,
        elite: Option<usize>,
        velocity: Vec2,
        effects: &mut Effects,
    ) {
        let Some(track) = self.tracks.remove(&id) else {
            return;
        };
        let Some(kind) = self.kinds.get(track.kind) else {
            return;
        };
        let elite = elite.and_then(|index| balance.elites.list.get(index));
        let last = Last {
            kind: track.kind,
            position: track.now,
            velocity,
            facing: track.yaw,
            size: track.size,
            phase: track.phase,
            tint: elite.map(|elite| shine(&elite.id)),
            swells: elite.map_or(0.0, |elite| elite.blast_seconds),
        };
        if self.remains.len() >= MOST_REMAINS {
            self.remains.remove(0);
        }
        self.remains.push(Remains::new(&last, &kind.look, effects));
    }

    /// Draws one frame. `share` is how much of the next step has passed.
    pub(crate) fn draw(&mut self, world: &World, share: f32, seconds: f32, effects: &mut Effects) {
        self.remains.retain_mut(|remains| remains.update(seconds));
        let mut marks = Vec::new();
        for kind in &mut self.kinds {
            kind.poses.clear();
        }
        for track in self.tracks.values() {
            let Some(kind) = self.kinds.get_mut(track.kind) else {
                continue;
            };
            let look = kind.look;
            let place = mix(track.before, track.now, share);
            if track.act < 0.0 && random(0.0, 1.0) < STARS_PER_SECOND * seconds {
                see_stars(place, track.size, effects);
            }
            if let Some(shine) = track.tint.filter(|tint| *tint != HEALED) {
                let radius = track.size * 1.15;
                marks.push(circle(place, radius, shine.with_alpha(0.9), Style::Ring));
            } else if look.height > 0.0 || !look.shadow {
                marks.push(circle(place, track.size * 0.45, SHADOW, Style::Shadow));
            }
            kind.poses.push(Pose::new(
                upright(ground(place, look.height), track.yaw, track.size),
                track.tint.unwrap_or(Color::TRANSPARENT_BLACK),
                [track.phase, track.speed, track.act, track.hit],
            ));
        }
        for remains in &self.remains {
            if let Some(kind) = self.kinds.get_mut(remains.kind) {
                kind.poses.push(remains.pose());
            }
        }
        for kind in &mut self.kinds {
            kind.puppets.show(&kind.poses);
        }
        self.parcels.draw(world, seconds);
        self.marks.draw(world, marks);
    }
}

/// Little stars around the head of someone who ran into a wall.
fn see_stars(place: Vec2, size: f32, effects: &mut Effects) {
    let turn = random(0.0, std::f32::consts::TAU);
    let shift = Vec2::new(turn.sin(), turn.cos()) * size;
    let star = Piece::new(ground(place + shift, size * 2.0), 0.4, (0.35, 0.12));
    effects.sparks.add(star);
}
