//! Music that makes others faster, and care that heals them.

use crate::Vec2;
use crate::enemies::Enemy;
use crate::loadout::factor;
use crate::world::World;

struct Source {
    id: u32,
    position: Vec2,
    radius: f32,
    speed: f32,
    heal: f32,
}

/// Everyone in reach gets the strongest help around. Helpers do not help themselves.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let World {
        balance, enemies, ..
    } = world;
    let sources: Vec<Source> = enemies
        .iter()
        .filter(|enemy| enemy.awake && enemy.health > 0.0)
        .filter_map(|enemy| {
            let aura = balance.enemies.get(enemy.kind)?.aura?;
            Some(Source {
                id: enemy.id,
                position: enemy.position,
                radius: aura.radius,
                speed: factor(aura.speed_percent),
                heal: aura.heal,
            })
        })
        .collect();
    for enemy in enemies.iter_mut() {
        help(enemy, &sources, seconds);
    }
}

fn help(enemy: &mut Enemy, sources: &[Source], seconds: f32) {
    let (mut speed, mut heal) = (1.0_f32, 0.0_f32);
    for source in sources {
        if source.id != enemy.id && source.position.distance(enemy.position) < source.radius {
            speed = speed.max(source.speed);
            heal = heal.max(source.heal);
        }
    }
    enemy.hurry = speed;
    enemy.healing = heal > 0.0 && enemy.health > 0.0 && enemy.health < enemy.full_health;
    if enemy.healing {
        enemy.health = heal.mul_add(seconds, enemy.health).min(enemy.full_health);
    }
}
