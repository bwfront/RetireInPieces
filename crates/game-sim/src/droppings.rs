use crate::world::{Event, World};
use crate::{Vec2, players};

/// What the pigeon thinks of the pensioners, on its way down.
#[derive(Debug, Clone)]
pub struct Dropping {
    pub position: Vec2,
    pub radius: f32,
    /// Seconds until it lands.
    pub fall: f32,
}

/// The pigeon comes by, drops a few things, and leaves again.
#[derive(Debug, Clone)]
pub(crate) struct Pigeon {
    /// Seconds until the next visit starts.
    pub(crate) away: f32,
    /// Seconds left of the current visit.
    pub(crate) visit: f32,
    pub(crate) delay: f32,
}

impl Pigeon {
    pub(crate) const fn new(first_visit: f32) -> Self {
        Self {
            away: first_visit,
            visit: 0.0,
            delay: 0.0,
        }
    }
}

fn aim(world: &mut World, seconds: f32) {
    let stats = &world.balance.droppings;
    let pigeon = &mut world.pigeon;
    pigeon.away -= seconds;
    if pigeon.away <= 0.0 {
        pigeon.away += stats.visit_every;
        pigeon.visit = stats.visit_seconds;
        pigeon.delay = 0.0;
        world.events.push(Event::PigeonCame);
    }
    if pigeon.visit <= 0.0 {
        return;
    }
    pigeon.visit -= seconds;
    pigeon.delay -= seconds;
    if pigeon.delay > 0.0 {
        return;
    }
    pigeon.delay += stats.interval;
    let targets: Vec<Vec2> = world
        .players
        .iter()
        .filter(|player| player.is_alive())
        .filter_map(|player| {
            if !player.loadout.habit.pigeon_friend {
                return Some(player.position);
            }
            let enemies = world.enemies.iter().map(|enemy| enemy.position);
            enemies.min_by(|a, b| {
                let distance = |place: &Vec2| place.distance(player.position);
                distance(a).total_cmp(&distance(b))
            })
        })
        .collect();
    if let Some(position) = world.rng.pick(&targets) {
        world.droppings.push(Dropping {
            position,
            radius: stats.radius,
            fall: stats.warning_seconds,
        });
    }
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    aim(world, seconds);
    let World {
        balance,
        players,
        enemies,
        droppings,
        events,
        ..
    } = world;
    let damage = balance.droppings.damage;
    droppings.retain_mut(|dropping| {
        dropping.fall -= seconds;
        if dropping.fall > 0.0 {
            return true;
        }
        events.push(Event::DroppingLanded {
            position: dropping.position,
            radius: dropping.radius,
        });
        // It hits friend and foe alike.
        for enemy in enemies.iter_mut() {
            if enemy.position.distance(dropping.position) < dropping.radius {
                enemy.hurt(damage, None);
            }
        }
        for (index, player) in players.iter_mut().enumerate() {
            if player.position.distance(dropping.position) < dropping.radius {
                players::hurt(player, index, damage, events);
            }
        }
        false
    });
}
