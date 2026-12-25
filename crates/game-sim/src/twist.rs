use game_data::{Balance, Horde, Twist};

use crate::loadout::factor;

/// How much more often the crowd of a twist shows up.
const CROWD: f32 = 6.0; // not-balance: "nearly always", the number of enemies stays the same

/// Later enemies come this much earlier. Those that come right from the start always do.
pub(crate) fn hurry(balance: &mut Balance, minutes: f32) {
    let earlier = |from: &mut f32| {
        if *from > 0.0 {
            *from = (*from - minutes).max(0.0);
        }
    };
    for flow in &mut balance.horde.flows {
        earlier(&mut flow.from_minute);
    }
    for episode in &mut balance.horde.episodes {
        earlier(&mut episode.from_minute);
    }
    for stage in &mut balance.horde.stages {
        stage.minute -= minutes;
    }
    earlier(&mut balance.elites.from_minute);
}

/// These enemies, and everything that happens with them, come this many times as often.
pub(crate) fn prefer(horde: &mut Horde, enemies: &[String], times: f32) {
    for flow in &mut horde.flows {
        if enemies.contains(&flow.enemy) {
            flow.weight *= times;
        }
    }
    for episode in &mut horde.episodes {
        if enemies.iter().any(|enemy| episode.includes(enemy)) {
            episode.weight *= times;
        }
    }
}

/// The balance with everything that a care level or a condition changes.
#[must_use]
pub fn twisted(mut balance: Balance, twist: &Twist) -> Balance {
    apply(&mut balance, twist);
    balance
}

/// Changes the balance for a trip.
pub(crate) fn apply(balance: &mut Balance, twist: &Twist) {
    let horde = &mut balance.horde;
    let enemies = factor(twist.enemies_percent);
    for stage in &mut horde.stages {
        stage.crowd *= enemies;
        stage.per_second *= enemies;
        stage.wave_percent *= enemies;
    }
    // More enemies must not mean more upgrades.
    let curve = &mut balance.growth.level;
    curve.first *= enemies;
    curve.more *= enemies;
    horde.calendar.every_seconds /= factor(twist.episodes_percent);
    horde.giant.health *= factor(twist.health_percent);
    horde.finale.health *= factor(twist.health_percent);
    hurry(balance, twist.head_start_minutes);
    prefer(&mut balance.horde, twist.crowd.as_slice(), CROWD);
    if let Some(crowd) = &twist.crowd {
        let flows = balance.horde.flows.iter_mut();
        for flow in flows.filter(|flow| flow.enemy == *crowd) {
            flow.from_minute = 0.0;
            flow.most = flow.most.map(|most| most * 2);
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
