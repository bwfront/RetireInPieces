use game_data::{Balance, Twist};

use crate::loadout::factor;

/// How much more often the crowd of a twist shows up.
const CROWD: u32 = 6; // not-balance: "nearly always", the number of enemies stays the same

/// The balance with everything that a care level or a condition changes.
#[must_use]
pub fn twisted(mut balance: Balance, twist: &Twist) -> Balance {
    apply(&mut balance, twist);
    balance
}

/// Changes the balance for a trip.
pub(crate) fn apply(balance: &mut Balance, twist: &Twist) {
    let director = &mut balance.director;
    let enemies = factor(twist.enemies_percent);
    director.rate *= enemies;
    // More enemies must not mean more upgrades.
    // More enemies must not mean more levels.
    let curve = &mut balance.growth.level;
    curve.first *= enemies;
    curve.more *= enemies;
    director.guards *= factor(twist.guards_percent);
    for entry in &mut director.entries {
        entry.from_minute = (entry.from_minute - twist.head_start_minutes).max(0.0);
        if twist.crowd.as_ref() == Some(&entry.enemy) {
            entry.weight *= CROWD;
            entry.from_minute = 0.0;
        }
    }
    for enemy in &mut balance.enemies {
        enemy.health *= factor(twist.health_percent);
        enemy.speed *= factor(twist.speed_percent);
        *enemy.attack.damage_mut() *= factor(twist.damage_percent);
    }
    let visits = factor(twist.droppings_percent);
    balance.droppings.first_visit /= visits;
    balance.droppings.visit_every /= visits;
    balance.droppings.damage *= factor(twist.damage_percent);
}
