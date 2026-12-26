//! Things that happen during a run: waves with a shape, giants, and everything out of the ordinary.

use game_data::{Episode, Form, Shower, Traffic, Wave};

use super::edge::{self, Place};
use super::{March, Rank, count, enlarge, pick, player_factor, send};
use crate::loadout::factor;
use crate::parcels::Parcel;
use crate::world::{Event, World};
use crate::{Bag, Vec2, gadgets};

/// A clump of a wave that comes from everywhere.
const CLUMP: usize = 8; // not-balance: looks
/// Half the width of a front, of a crowd at a door, and of a convoy, in meters.
const FRONT: f32 = 30.0; // not-balance: a little more than what the picture shows
const DOOR: f32 = 4.0; // not-balance: as wide as a street
const LANE: f32 = 1.6; // not-balance: two scooters side by side
/// A convoy is in a hurry.
const CONVOY_PACE: f32 = 1.7; // not-balance: feel
/// Room between two of a formation, compared to their size.
const ROOM: f32 = 2.4; // not-balance: just so that they do not push each other
/// Those who close a circle stop halfway and then attack.
const RING_SHARE: f32 = 0.6; // not-balance: feel
/// Everything that lies around lies this far from a player.
const NEAR: (f32, f32) = (4.0, 13.0); // not-balance: inside of the picture

/// An episode that has begun.
#[derive(Debug, Clone)]
pub(super) struct Ongoing {
    /// Index into the episodes of the balance data.
    pub(super) episode: usize,
    age: f32,
    /// Waves that have come.
    waves: usize,
    /// Seconds until the next explosion or vehicle.
    delay: f32,
}

pub(super) fn step(world: &mut World, seconds: f32) {
    world.horde.next -= seconds;
    if world.horde.next <= 0.0 {
        world.horde.next += world.balance.horde.calendar.every_seconds;
        world.horde.count += 1;
        if let Some(episode) = choose(world) {
            begin(world, episode);
        }
    }
    let Some(mut ongoing) = world.horde.ongoing.take() else {
        return;
    };
    ongoing.age += seconds;
    let Some(episode) = world.balance.horde.episodes.get(ongoing.episode).cloned() else {
        return;
    };
    world.horde.ongoing = Some(ongoing.clone());
    while let Some(wave) = episode.waves.get(ongoing.waves) {
        if wave.after > ongoing.age {
            break;
        }
        ongoing.waves += 1;
        call(world, wave);
    }
    ongoing.delay -= seconds;
    if ongoing.delay <= 0.0 {
        if let Some(shower) = &episode.shower {
            ongoing.delay += shower.every_seconds;
            drop_blast(world, shower);
        } else if let Some(traffic) = &episode.traffic {
            ongoing.delay += traffic.every_seconds;
            drive_through(world, traffic);
        }
    }
    world.horde.ongoing = (ongoing.age < episode.seconds).then_some(ongoing);
}

/// Picks what happens next. Everything has its turn before something comes again.
fn choose(world: &mut World) -> Option<usize> {
    let minutes = world.minutes();
    let horde = &world.balance.horde;
    let giant = world.horde.count.is_multiple_of(horde.calendar.giant_every);
    let fits =
        |episode: &Episode| episode.from_minute <= minutes && episode.giants.is_empty() != giant;
    let weights = |done: &[usize]| -> Vec<f32> {
        let all = horde.episodes.iter().enumerate();
        all.map(|(index, episode)| {
            if fits(episode) && !done.contains(&index) {
                episode.weight
            } else {
                0.0
            }
        })
        .collect()
    };
    let mut lots = weights(&world.horde.done);
    if lots.iter().all(|weight| *weight <= 0.0) {
        let again = |index: &usize| !horde.episodes.get(*index).is_some_and(fits);
        world.horde.done.retain(again);
        lots = weights(&world.horde.done);
    }
    let index = pick(&lots, &mut world.rng)?;
    world.horde.done.push(index);
    Some(index)
}

/// Starts an episode and announces it.
pub(super) fn begin(world: &mut World, index: usize) {
    let Some(episode) = world.balance.horde.episodes.get(index).cloned() else {
        return;
    };
    world.horde.ongoing = Some(Ongoing {
        episode: index,
        age: 0.0,
        waves: 0,
        delay: 0.0,
    });
    world.events.push(Event::EpisodeBegan { episode: index });
    let left = 1.0 - episode.lost_health_percent / 100.0; // not-balance: percent
    for enemy in world.enemies.iter_mut().filter(|enemy| enemy.health > 0.0) {
        enemy.health *= left;
    }
    if episode.droppings {
        world.pigeon.visit = episode.seconds;
        world.pigeon.delay = 0.0;
        world.events.push(Event::PigeonCame);
    }
    for _ in 0..episode.pills {
        let place = somewhere_near(world);
        world.pills.extend(place);
    }
    for _ in 0..episode.bags {
        let place = somewhere_near(world);
        let bottles = world.balance.elites.bottles;
        world
            .bags
            .extend(place.map(|position| Bag { position, bottles }));
    }
    let giants: Vec<usize> = kinds(world, &episode.giants);
    if let Some(kind) = world.rng.pick(&giants) {
        send_giant(world, kind);
    }
}

/// Indexes of enemies.
fn kinds(world: &World, ids: &[String]) -> Vec<usize> {
    let kinds = &world.balance.enemies;
    let find = |id: &String| kinds.iter().position(|enemy| enemy.id == *id);
    ids.iter().filter_map(find).collect()
}

/// A free place in the picture.
fn somewhere_near(world: &mut World) -> Option<Vec2> {
    let (center, _) = edge::victim(world)?;
    let (low, high) = NEAR;
    let turn = world.rng.range(0.0, std::f32::consts::TAU);
    let shift = Vec2::AHEAD.rotated(turn) * world.rng.range(low, high);
    Some(world.town.keep_free(center + shift, 1.0))
}

fn send_giant(world: &mut World, kind: usize) {
    let Some(place) = Place::anywhere(world) else {
        return;
    };
    let stage = world.stage();
    let giant = world.balance.horde.giant.clone();
    let growth = factor(stage.health_percent) * player_factor(&world.balance, world.players.len());
    let radius = world
        .balance
        .enemies
        .get(kind)
        .map_or(1.0, |stats| stats.radius);
    let Some(enemy) = send(world, kind, place.position) else {
        return;
    };
    enemy.elite = None;
    enemy.toughness = 1.0;
    enlarge(
        enemy,
        giant.radius / radius,
        giant.health * growth,
        Rank::Giant,
    );
    enemy.strength *= factor(giant.damage_percent);
}

/// One explosion close to somebody, announced like all others.
fn drop_blast(world: &mut World, shower: &Shower) {
    let Some((center, _)) = edge::victim(world) else {
        return;
    };
    let turn = world.rng.range(0.0, std::f32::consts::TAU);
    let shift = Vec2::AHEAD.rotated(turn) * world.rng.range(0.0, shower.spread);
    let blast = (shower.damage, shower.radius);
    let parcel = Parcel::fused(center + shift, blast, shower.fuse_seconds, None);
    world.parcels.push(parcel);
}

/// Somebody drives past a player and does not brake.
fn drive_through(world: &mut World, traffic: &Traffic) {
    let Some((center, _)) = edge::victim(world) else {
        return;
    };
    let mut gadgets = world.balance.gadgets.iter();
    let gadget = gadgets.position(|gadget| gadget.id == traffic.gadget);
    let turn = world.rng.range(0.0, std::f32::consts::TAU);
    let side = Vec2::AHEAD.rotated(world.rng.range(0.0, std::f32::consts::TAU));
    let place = center + side * world.rng.range(0.0, NEAR.0);
    if let Some(gadget) = gadget {
        gadgets::dispatch(world, gadget, place, Vec2::AHEAD.rotated(turn));
    }
}

/// How many come in a wave.
fn strength(world: &World, wave: &Wave) -> usize {
    let players = player_factor(&world.balance, world.players.len());
    let growth = world.stage().wave_percent / 100.0 * players; // not-balance: percent
    let flows = world.balance.horde.flows.iter();
    let rare = flows.filter(|flow| flow.enemy == wave.enemy);
    // Dangerous kinds do not come in masses.
    let growth = if rare.clone().any(|flow| flow.most.is_some()) {
        growth.sqrt()
    } else {
        growth
    };
    let wanted = f32::from(wave.count) * growth;
    let room = world.balance.horde.most_alive;
    let more = room.saturating_sub(world.enemies.len());
    (1..=more)
        .take_while(|number| count(*number) <= wanted)
        .count()
        .max(1)
}

/// Streets lead north, south, east, and west.
fn street(world: &mut World, center: Vec2, radius: f32) -> Vec2 {
    let view = world.balance.horde.view;
    let ways = [
        Vec2::new(0.0, 1.0),
        Vec2::new(0.0, -1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(-1.0, 0.0),
    ];
    let far = |way: Vec2| center + way * edge::distance(&view, way);
    let open = ways.iter().copied();
    let open: Vec<Vec2> = open
        .filter(|way| world.town.is_clear(far(*way), center, radius))
        .collect();
    let any = world.rng.pick(&ways).unwrap_or(Vec2::AHEAD);
    world.rng.pick(&open).unwrap_or(any)
}

/// Sends a wave.
pub(super) fn call(world: &mut World, wave: &Wave) {
    let mut kinds = world.balance.enemies.iter();
    let Some(kind) = kinds.position(|enemy| enemy.id == wave.enemy) else {
        return;
    };
    let Some(stats) = world.balance.enemies.get(kind) else {
        return;
    };
    let (radius, speed) = (stats.radius, stats.speed);
    let Some((center, _)) = edge::victim(world) else {
        return;
    };
    let total = strength(world, wave);
    match wave.form {
        Form::Around => {
            for _ in 0..total.div_ceil(CLUMP) {
                let Some(place) = Place::anywhere(world) else {
                    return;
                };
                let rows = Rows::new(CLUMP.min(total), DOOR * 0.5, radius);
                for shift in rows {
                    if let Some(place) = place.beside(world, kind, shift) {
                        send(world, kind, place);
                    }
                }
            }
        }
        Form::Ring => ring(world, (kind, radius, speed), center, total),
        Form::Wall | Form::Stream | Form::Convoy => {
            let (half, hurry) = match wave.form {
                Form::Wall => (FRONT, 1.0),
                Form::Convoy => (LANE, CONVOY_PACE),
                _ => (DOOR, 1.0),
            };
            let outward = street(world, center, radius);
            let view = world.balance.horde.view;
            let far = edge::front(&view, outward) + radius;
            let along = Vec2::new(-outward.y, outward.x);
            let marches = wave.form != Form::Stream;
            for shift in Rows::new(total, half.max(radius), radius) {
                let start = center + outward * (far + shift.y) + along * shift.x;
                let Some(place) = Place::at(world, start, outward, radius) else {
                    continue;
                };
                let march = March {
                    direction: outward * -1.0,
                    left: far.mul_add(2.0, shift.y) / (speed * hurry),
                    pace: hurry,
                };
                if let Some(enemy) = send(world, kind, place.position) {
                    enemy.march = marches.then_some(march);
                }
            }
        }
    }
}

/// Everyone starts at the edge of the picture and walks to the middle.
fn ring(world: &mut World, (kind, radius, speed): (usize, f32, f32), center: Vec2, total: usize) {
    let view = world.balance.horde.view;
    let turn = std::f32::consts::TAU / count(total);
    for number in 0..total {
        let outward = Vec2::AHEAD.rotated(turn * count(number));
        let far = edge::distance(&view, outward) + radius;
        let place = Place::at(world, center + outward * far, outward, radius);
        let Some(place) = place else {
            continue;
        };
        if let Some(enemy) = send(world, kind, place.position) {
            enemy.march = Some(March {
                direction: outward * -1.0,
                left: far * RING_SHARE / speed,
                pace: 1.0,
            });
        }
    }
}

/// Places in rows, from the middle outward: x is sideways and y is backward.
struct Rows {
    left: usize,
    per_row: usize,
    next: usize,
    gap: f32,
}

impl Rows {
    fn new(total: usize, half: f32, radius: f32) -> Self {
        let gap = radius * ROOM;
        let fits = (1..u8::MAX).take_while(|number| f32::from(*number) * gap <= half * 2.0);
        Self {
            left: total,
            per_row: fits.count().max(1),
            next: 0,
            gap,
        }
    }
}

impl Iterator for Rows {
    type Item = Vec2;

    fn next(&mut self) -> Option<Vec2> {
        self.left = self.left.checked_sub(1)?;
        let (row, column) = (self.next / self.per_row, self.next % self.per_row);
        self.next += 1;
        // The last row stands in the middle too.
        let filled = self.per_row.min(column + self.left + 1);
        let middle = (count(filled) - 1.0) * 0.5;
        // Every other row stands in the gaps of the one before.
        let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
        let side = count(column) - middle + shift;
        Some(Vec2::new(side * self.gap, count(row) * self.gap))
    }
}
