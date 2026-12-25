//! Weapons that fire on their own, each at its own pace.

use game_data::Aim;

use crate::world::{Event, World};
use crate::{Input, Vec2, aim, swings};

/// Seconds between two looks around while nobody is in reach.
const LOOK_SECONDS: f32 = 0.1; // not-balance: search effort
/// How far the next ring of shots is turned.
const TURN: f32 = 0.37; // not-balance: looks, and leaves no gaps

/// What one of the weapons of a player is doing.
#[derive(Debug, Clone, Default)]
pub struct Gun {
    /// From 0 (still) to 1 (fires).
    pub spin: f32,
    /// How far the next shot is charged, from 0 to 1.
    pub charge: f32,
    /// Where it fires, as long as there is somebody to hit.
    pub target: Option<Vec2>,
    /// Seconds until the next shot, and until it looks for somebody else.
    pub(crate) wait: f32,
    look: f32,
    /// Weapons that fire all around do not always leave the same gaps.
    turn: f32,
}

/// A shot that is due: the player, the weapon among those they carry, and the direction.
type Shot = (usize, usize, Vec2);

/// Finds the weapons that fire in this tick.
fn due(world: &mut World, inputs: &[Input], seconds: f32) -> Vec<Shot> {
    let mut shots = Vec::new();
    for (index, player) in world.players.iter_mut().enumerate() {
        if !player.is_alive() {
            continue;
        }
        let combo = &world.balance.upgrades.combo;
        let quick = seconds * player.arms.pace(&player.loadout.tricks, combo);
        let input = inputs.get(index).copied().unwrap_or_default().sanitized();
        let by_hand = input.aim.direction();
        let mut guns = std::mem::take(&mut player.guns);
        for (slot, gun) in guns.iter_mut().enumerate() {
            let Some(weapon) = player.loadout.weapon(slot) else {
                continue;
            };
            gun.wait = (gun.wait - quick).max(-quick);
            gun.look -= seconds;
            if gun.wait <= 0.0 && gun.look <= 0.0 {
                gun.look = LOOK_SECONDS;
                let (enemies, town) = (&world.enemies, &world.town);
                gun.target = aim::find(weapon, player, enemies, town, &mut world.rng);
            }
            // Whoever aims holds the first weapon.
            let steered = by_hand.filter(|_| slot == 0 && weapon.aim != Aim::Around);
            let target = steered.or(gun.target);
            let change = seconds / weapon.spin_up_seconds;
            gun.spin = if target.is_some() {
                (gun.spin + change).min(1.0)
            } else {
                (gun.spin - change).max(0.0)
            };
            let Some(target) = target.filter(|_| gun.spin >= 1.0 && gun.wait <= 0.0) else {
                continue;
            };
            if weapon.charge_seconds > 0.0 {
                gun.charge += quick / weapon.charge_seconds;
                if gun.charge < 1.0 {
                    continue;
                }
                gun.charge = 0.0;
            }
            gun.wait += weapon.shots_per_second.recip();
            gun.look = 0.0;
            gun.turn = (gun.turn + TURN).rem_euclid(std::f32::consts::TAU);
            let turned = weapon.aim == Aim::Around;
            let target = target.rotated(if turned { gun.turn } else { 0.0 });
            shots.push((index, slot, target));
            if slot == 0 && !turned && weapon.aim != Aim::Behind {
                player.aim = target;
            }
        }
        let first = guns.first();
        player.spin = first.map_or(0.0, |gun| gun.spin);
        player.firing = first.is_some_and(|gun| gun.spin >= 1.0 && gun.target.is_some())
            || (by_hand.is_some() && player.spin >= 1.0);
        player.guns = guns;
    }
    shots
}

pub(crate) fn step(world: &mut World, inputs: &[Input], seconds: f32) {
    for (index, slot, direction) in due(world, inputs, seconds) {
        let Some(player) = world.players.get(index) else {
            continue;
        };
        let Some((armed, weapon)) = player.armed.get(slot).zip(player.loadout.weapon(slot)) else {
            continue;
        };
        world.events.push(Event::Shot {
            player: index,
            weapon: armed.weapon,
            direction,
        });
        if weapon.arc_degrees > 0.0 {
            swings::swing(world, index, slot, direction);
        } else {
            let town = &world.town;
            let shots = player.shoot(&world.balance, index, slot, direction, town, &mut world.rng);
            world.bullets.extend(shots);
        }
    }
}
