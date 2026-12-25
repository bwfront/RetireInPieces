//! Enemies that are something special, and the bags of deposit bottles they leave behind.

use game_data::{Balance, Elite, Enemy as Stats};

use crate::loadout::factor;
use crate::math::Rng;
use crate::parcels::Parcel;
use crate::world::{Event, World};
use crate::{Enemy, Vec2, loot};

/// Everything a pensioner needs for a week.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bag {
    pub position: Vec2,
    pub bottles: u32,
}

/// Decides whether an enemy is something special. Returns an index into the elites.
pub(crate) fn roll(balance: &Balance, minutes: f32, rng: &mut Rng) -> Option<usize> {
    let elites = &balance.elites;
    if minutes < elites.from_minute || rng.range(0.0, 100.0) >= elites.percent {
        return None; // not-balance: percent
    }
    let mut lots = Vec::new();
    for (index, elite) in elites.list.iter().enumerate() {
        lots.extend((0..elite.weight).map(|_| index));
    }
    rng.pick(&lots)
}

impl Enemy {
    pub(crate) fn promote(&mut self, index: usize, elite: &Elite) {
        self.elite = Some(index);
        self.size *= factor(elite.size_percent);
        self.full_health *= factor(elite.health_percent);
        self.health = self.full_health;
        self.pace *= factor(elite.speed_percent);
        self.strength *= factor(elite.damage_percent);
        self.toughness *= 1.0 - elite.armor_percent / 100.0; // not-balance: percent
    }
}

/// What happens when an elite dies, besides everything that happens anyway.
pub(crate) fn bequeath(world: &mut World, enemy: &Enemy, stats: &Stats) {
    let elites = &world.balance.elites;
    let Some(elite) = enemy.elite.and_then(|index| elites.list.get(index)) else {
        return;
    };
    let elite = elite.clone();
    world.bags.push(Bag {
        position: enemy.position,
        bottles: elites.bottles,
    });
    let threat = stats.threat * elites.threat_percent / 100.0; // not-balance: percent
    loot::count_kill(world, enemy.position, threat);
    if elite.blast_seconds > 0.0 {
        let left = Parcel::left_by(&elite, enemy.position, enemy.hurt_by);
        world.parcels.push(left);
    }
    let count = f32::from(elite.heirs);
    for index in 0..elite.heirs {
        let turn = f32::from(index) / count * std::f32::consts::TAU;
        let side = Vec2::AHEAD.rotated(turn);
        let place = enemy.position + side * stats.radius;
        let mut heir = Enemy::new(world.next_id, enemy.kind, stats, place);
        world.next_id = world.next_id.wrapping_add(1);
        heir.size = 1.0 / factor(elite.size_percent);
        heir.full_health *= elite.heir_health_percent / 100.0; // not-balance: percent
        heir.health = heir.full_health;
        // They run apart first, so one shot does not get them all.
        heir.velocity = side * stats.speed;
        world.enemies.push(heir);
    }
}

/// Whoever walks over a bag takes it.
pub(crate) fn step(world: &mut World) {
    let World {
        balance,
        players,
        bags,
        score,
        events,
        ..
    } = world;
    let reach = balance.mission.pickup_radius;
    bags.retain(|bag| {
        let taker = players
            .iter()
            .position(|player| player.is_alive() && player.position.distance(bag.position) < reach);
        if let Some(player) = taker {
            score.bottles += bag.bottles;
            events.push(Event::BagTaken {
                player,
                bottles: bag.bottles,
            });
        }
        taker.is_none()
    });
}
