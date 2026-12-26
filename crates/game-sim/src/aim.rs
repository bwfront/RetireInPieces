//! Finds out where a weapon fires on its own.

use game_data::{Aim, Weapon};

use crate::math::Rng;
use crate::{Enemy, Player, Town, Vec2};

/// Targets behind a wall are skipped, but nobody searches forever.
const TRIES: u8 = 5; // not-balance: search effort
/// How many places are compared to find the thickest crowd, and how big a crowd is.
const SAMPLES: usize = 8; // not-balance: search effort
const CROWD: f32 = 3.5; // not-balance: about as wide as an explosion

/// Someone in reach, seen from the player.
#[derive(Clone, Copy)]
struct Candidate {
    offset: Vec2,
    velocity: Vec2,
    health: f32,
    cost: f32,
}

/// From how far away it makes sense to fire.
fn reach(weapon: &Weapon) -> f32 {
    if weapon.mine_seconds > 0.0 {
        // They come to the mines, not the other way around.
        weapon.range * 2.0
    } else if weapon.arc_degrees > 0.0 {
        weapon.range
    } else {
        weapon.range * 0.85 // not-balance: they move on while something flies
    }
}

/// How many stand close to this one.
fn neighbors(candidates: &[Candidate], center: Vec2) -> f32 {
    let close = |other: &&Candidate| other.offset.distance(center) < CROWD;
    candidates.iter().filter(close).map(|_| 1.0).sum()
}

/// The direction for the next shot, or `None` when there is nobody to hit.
pub(crate) fn find(
    weapon: &Weapon,
    player: &Player,
    enemies: &[Enemy],
    town: &Town,
    rng: &mut Rng,
) -> Option<Vec2> {
    let here = player.position;
    let reach = reach(weapon);
    let in_reach = |enemy: &&Enemy| {
        let is_there = enemy.health > 0.0 && !enemy.is_arriving();
        is_there && enemy.position.distance(here) < reach
    };
    match weapon.aim {
        Aim::Around => {
            let anyone = enemies.iter().any(|enemy| in_reach(&enemy));
            return anyone.then_some(player.aim);
        }
        Aim::Behind => {
            let anyone = enemies.iter().any(|enemy| in_reach(&enemy));
            let ahead = player.velocity.direction().unwrap_or(player.aim);
            return anyone.then_some(ahead * -1.0);
        }
        Aim::Closest | Aim::Crowd | Aim::Strongest | Aim::Random => {}
    }
    let mut candidates: Vec<Candidate> = enemies
        .iter()
        .filter(in_reach)
        .map(|enemy| Candidate {
            offset: enemy.position - here,
            velocity: enemy.velocity,
            health: enemy.health,
            cost: 0.0,
        })
        .collect();
    let mut thick = Vec::new();
    if weapon.aim == Aim::Crowd {
        for _ in 0..SAMPLES {
            let sample = rng.pick(&candidates);
            thick.extend(sample.map(|sample| Candidate {
                cost: -neighbors(&candidates, sample.offset),
                ..sample
            }));
        }
        candidates = thick;
    }
    for candidate in &mut candidates {
        candidate.cost = match weapon.aim {
            Aim::Strongest => candidate.offset.length() / reach - candidate.health,
            Aim::Random => rng.range(0.0, 1.0),
            Aim::Crowd => candidate.cost,
            _ => candidate.offset.length(),
        };
    }
    for _ in 0..TRIES {
        let ranked = candidates.iter().enumerate();
        let best = ranked.min_by(|(_, a), (_, b)| a.cost.total_cmp(&b.cost));
        let (place, best) = best.map(|(place, best)| (place, *best))?;
        if weapon.through_walls || town.is_clear(here, here + best.offset, 0.0) {
            // Slow projectiles need the place where someone will be, not where they are.
            let lead = if weapon.arc_degrees > 0.0 {
                Vec2::ZERO
            } else {
                best.velocity * (best.offset.length() / weapon.bullet_speed)
            };
            let ahead = (best.offset + lead).direction();
            return ahead.or(Some(player.aim));
        }
        candidates.swap_remove(place);
    }
    None
}
