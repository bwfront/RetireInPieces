//! The end of a run: one very large enemy, and everyone it calls.

use super::edge::Place;
use super::{Rank, enlarge, episodes, player_factor, send};
use crate::loadout::factor;
use crate::mission::Outcome;
use crate::world::{Event, World};

/// What the boss is up to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Boss {
    id: u32,
    /// How often it has called for help.
    calls: usize,
}

/// Sends the boss. From now on, only its death matters.
pub(crate) fn begin(world: &mut World) {
    let finale = world.balance.horde.finale.clone();
    let mut kinds = world.balance.enemies.iter();
    let Some(kind) = kinds.position(|enemy| enemy.id == finale.enemy) else {
        return;
    };
    let Some(place) = Place::anywhere(world) else {
        return;
    };
    // Somebody makes room for the boss.
    if world.enemies.len() >= world.balance.horde.most_alive {
        world.enemies.pop();
    }
    let health = finale.health * player_factor(&world.balance, world.players.len());
    let Some(enemy) = send(world, kind, place.position) else {
        return;
    };
    enemy.elite = None;
    enlarge(enemy, factor(finale.size_percent), health, Rank::Boss);
    enemy.toughness = 1.0;
    enemy.strength *= factor(finale.damage_percent);
    enemy.pace = factor(finale.speed_percent);
    let id = enemy.id;
    world.horde.ongoing = None;
    world.horde.boss = Some(Boss { id, calls: 0 });
    world.events.push(Event::FinaleBegan);
}

/// The boss calls for help whenever it gets worse.
pub(super) fn step(world: &mut World) {
    let Some(boss) = world.horde.boss else {
        return;
    };
    let enemy = world.enemies.iter().find(|enemy| enemy.id == boss.id);
    let share = enemy.map_or(1.0, |enemy| enemy.health / enemy.full_health);
    let finale = &world.balance.horde.finale;
    let call = finale.calls.get(boss.calls);
    let is_due = call.is_some_and(|call| share < call / 100.0); // not-balance: percent
    if is_due {
        let wave = finale.wave.clone();
        world.horde.boss = Some(Boss {
            calls: boss.calls + 1,
            ..boss
        });
        episodes::call(world, &wave);
    }
}

/// The boss is dead.
pub(super) fn win(world: &mut World) {
    world.events.push(Event::FinaleWon);
    world.mission.outcome = Some(Outcome::Escaped { task_done: true });
}
