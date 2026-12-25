//! Where enemies appear: all around the picture, but never inside.

use game_data::View;

use crate::math::Rng;
use crate::world::World;
use crate::{Player, Vec2};

/// Places tried before waiting for the next chance.
const TRIES: u8 = 12; // not-balance: search effort
/// How much farther out the next try is.
const STEP: f32 = 2.0;
/// The share of enemies that come from where someone walks to.
const AHEAD_PERCENT: u8 = 45; // not-balance: whoever runs away must not leave everyone behind
/// Within this angle to both sides.
const FRONT: f32 = 70.0; // not-balance: see above

/// Whether a player sees this place, relative to the pensioner.
pub(super) fn shows(view: &View, offset: Vec2) -> bool {
    (-view.behind..=view.ahead).contains(&offset.y)
        && offset.x.abs() <= view.lean.mul_add(offset.y, view.side)
}

/// How far the edge of the picture is in this direction.
pub(super) fn distance(view: &View, direction: Vec2) -> f32 {
    let up = if direction.y > 0.0 {
        view.ahead / direction.y
    } else if direction.y < 0.0 {
        -view.behind / direction.y
    } else {
        f32::MAX
    };
    let slope = view.lean.mul_add(-direction.y, direction.x.abs());
    let sideways = if slope > 0.0 {
        view.side / slope
    } else {
        f32::MAX
    };
    up.min(sideways)
}

/// How far a straight front in this direction has to be so that none of it shows.
pub(super) fn front(view: &View, direction: Vec2) -> f32 {
    let half = |y: f32| view.lean.mul_add(y, view.side);
    let corner = |y: f32| y.mul_add(direction.y, half(y) * direction.x.abs());
    corner(view.ahead).max(corner(-view.behind))
}

/// Players who can see something, or everybody when nobody is left standing.
fn watchers(world: &World) -> impl Iterator<Item = &Player> {
    let nobody = !world.players.iter().any(Player::is_alive);
    let players = world.players.iter();
    players.filter(move |player| nobody || player.is_alive())
}

fn is_hidden(world: &World, point: Vec2) -> bool {
    let view = &world.balance.horde.view;
    watchers(world).all(|player| !shows(view, point - player.position))
}

/// The closest player to a place.
pub(super) fn middle(world: &World, place: Vec2) -> Option<Vec2> {
    watchers(world)
        .map(|player| player.position)
        .min_by(|a, b| a.distance(place).total_cmp(&b.distance(place)))
}

/// A player whom a wave is meant for, and the way that player walks.
pub(super) fn victim(world: &mut World) -> Option<(Vec2, Option<Vec2>)> {
    let all: Vec<(Vec2, Option<Vec2>)> = watchers(world)
        .map(|player| {
            let walks = player.velocity.length() > 1.0;
            let way = player.velocity.direction().filter(|_| walks);
            (player.position, way)
        })
        .collect();
    world.rng.pick(&all)
}

fn any_direction(way: Option<Vec2>, rng: &mut Rng) -> Vec2 {
    match way.filter(|_| rng.percent(AHEAD_PERCENT)) {
        Some(way) => way.rotated(rng.range(-FRONT, FRONT).to_radians()),
        None => Vec2::AHEAD.rotated(rng.range(0.0, std::f32::consts::TAU)),
    }
}

/// A free place outside of the picture, and the way out from there.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    pub(super) position: Vec2,
    outward: Vec2,
}

impl Place {
    /// The first free place from here on outward.
    pub(super) fn at(world: &World, start: Vec2, outward: Vec2, radius: f32) -> Option<Self> {
        let mut position = start;
        for _ in 0..TRIES {
            if is_hidden(world, position) && !world.town.is_blocked(position, radius) {
                return Some(Self { position, outward });
            }
            position += outward * STEP;
        }
        None
    }

    /// Somewhere around a player, more often on the way ahead.
    pub(super) fn anywhere(world: &mut World) -> Option<Self> {
        let view = world.balance.horde.view;
        for _ in 0..TRIES {
            let (center, way) = victim(world)?;
            let outward = any_direction(way, &mut world.rng);
            let far = distance(&view, outward) + world.rng.range(0.0, view.depth);
            let found = Self::at(world, center + outward * far, outward, 1.0);
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// A place for one of a group, close to this one.
    pub(super) fn beside(&self, world: &World, kind: usize, shift: Vec2) -> Option<Vec2> {
        let stats = world.balance.enemies.get(kind);
        let radius = stats.map_or(1.0, |stats| stats.radius);
        let place = Self::at(world, self.position + shift, self.outward, radius);
        place.map(|place| place.position)
    }
}
