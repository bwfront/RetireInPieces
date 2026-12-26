//! Weapons without projectiles: a swing or a wave hits everyone in front at once.

use crate::bullets::Bullet;
use crate::impact::Field;
use crate::world::{Event, World};
use crate::{Throw, Vec2};

/// Who stands in the way of a swing, and where it goes.
struct Sweep {
    center: Vec2,
    facing: Vec2,
    range: f32,
    /// Cosine of half of the angle.
    edge: f32,
}

impl Sweep {
    fn covers(&self, point: Vec2, margin: f32) -> bool {
        let offset = point - self.center;
        let distance = offset.length();
        // Whoever stands right in front is always hit.
        distance < self.range + margin
            && (distance < 1.0 || offset.dot(self.facing) >= self.edge * distance)
    }
}

/// The player with this index swings the weapon in this place.
pub(crate) fn swing(world: &mut World, index: usize, slot: usize, aim: Vec2) {
    let Some(player) = world.players.get(index).cloned() else {
        return;
    };
    let Some(weapon) = player.loadout.weapon(slot) else {
        return;
    };
    let half = weapon.arc_degrees.to_radians() * 0.5;
    let sweep = |facing: Vec2| Sweep {
        center: player.position,
        facing,
        range: weapon.range,
        edge: half.min(std::f32::consts::PI).cos(),
    };
    // More of them go to the other sides.
    let count = f32::from(weapon.pellets);
    let ahead = (0..weapon.pellets)
        .map(|number| sweep(aim.rotated(f32::from(number) / count * std::f32::consts::TAU)));
    let behind = (0..player.loadout.tricks.rear).map(|_| sweep(aim * -1.0));
    for sweep in ahead.chain(behind) {
        let Some(punch) = player.punch(&world.balance, index, slot, &mut world.rng) else {
            return;
        };
        Field::with(world, |field| {
            // Everyone may set off an explosion, but one per swing is plenty.
            let mut punch = punch;
            for (id, place) in field.targets.within(sweep.center, sweep.range) {
                if !sweep.covers(place, 0.5) || !field.town.is_clear(sweep.center, place, 0.0) {
                    continue;
                }
                let direction = (place - sweep.center).direction().unwrap_or(sweep.facing);
                field.land(&punch, id, place, direction);
                punch.explosive = false;
                if punch.split > 0 {
                    let splinter = Bullet::new(weapon, punch.clone(), place, direction);
                    field.split(&splinter, id, place, direction);
                }
            }
        });
        bat(world, &sweep, &player, (index, slot));
    }
}

/// Hits phones back to where they came from.
fn bat(world: &mut World, sweep: &Sweep, player: &crate::Player, (index, slot): (usize, usize)) {
    let mechanics = &world.balance.mechanics;
    let throws = world
        .throws
        .extract_if(.., |throw| sweep.covers(throw.position, throw.radius));
    let batted: Vec<Throw> = throws.collect();
    for throw in batted {
        let punch = player.punch(&world.balance, index, slot, &mut world.rng);
        let Some((mut punch, weapon)) = punch.zip(player.loadout.weapon(slot)) else {
            return;
        };
        punch.force.damage = throw.damage * mechanics.bat_percent / 100.0; // not-balance: percent
        let direction = throw.velocity.direction().unwrap_or(sweep.facing) * -1.0;
        let mut bullet = Bullet::new(weapon, punch, throw.position, direction);
        bullet.velocity = direction * mechanics.bat_speed;
        bullet.radius = throw.radius;
        bullet.range_left = mechanics.bat_speed;
        bullet.batted = true;
        world.events.push(Event::Batted {
            position: throw.position,
        });
        world.bullets.push(bullet);
    }
}
