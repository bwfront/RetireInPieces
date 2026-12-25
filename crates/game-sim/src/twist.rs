use game_data::{Balance, Director, Twist};

use crate::loadout::factor;

/// How much more often the crowd of a twist shows up.
const CROWD: u32 = 6; // not-balance: "nearly always", the number of enemies stays the same

/// Later enemies come this much earlier. Those that come right from the start always do.
pub(crate) fn hurry(balance: &mut Balance, minutes: f32) {
    let earlier = |from: &mut f32| *from = (*from - minutes).max(0.0);
    let squads = balance.director.squads.iter_mut();
    squads
        .filter(|squad| squad.from_minute > 0.0)
        .for_each(|squad| earlier(&mut squad.from_minute));
    earlier(&mut balance.elites.from_minute);
}

/// Squads with one of these enemies come this many times as often.
pub(crate) fn prefer(director: &mut Director, enemies: &[String], times: u32) {
    for squad in &mut director.squads {
        if enemies.iter().any(|enemy| squad.includes(enemy)) {
            squad.weight *= times;
        }
    }
}

/// Changes the balance for a trip.
pub(crate) fn apply(balance: &mut Balance, twist: &Twist) {
    let director = &mut balance.director;
    let enemies = factor(twist.enemies_percent);
    director.rate *= enemies;
    // More enemies must not mean more upgrades.
    balance.mission.kills_per_drop *= enemies;
    director.guards *= factor(twist.guards_percent);
    hurry(balance, twist.head_start_minutes);
    prefer(&mut balance.director, twist.crowd.as_slice(), CROWD);
    if let Some(crowd) = &twist.crowd {
        let squads = balance.director.squads.iter_mut();
        for squad in squads.filter(|squad| squad.includes(crowd)) {
            squad.from_minute = 0.0;
        }
    }
    balance.elites.percent *= factor(twist.elites_percent);
    for enemy in &mut balance.enemies {
        enemy.health *= factor(twist.health_percent);
        enemy.speed *= factor(twist.speed_percent);
        enemy.attack.scale_damage(factor(twist.damage_percent));
    }
    let visits = factor(twist.droppings_percent);
    balance.droppings.first_visit /= visits;
    balance.droppings.visit_every /= visits;
    balance.droppings.damage *= factor(twist.damage_percent);
}
