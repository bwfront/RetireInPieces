//! What happens where something lands. Projectiles, swings, mines, and vehicles share it.

use std::cell::OnceCell;

use game_data::{Balance, Weapon};

use crate::blasts::Blast;
use crate::bullets::{self, Bullet, Punch};
use crate::puddles::Puddle;
use crate::targets::{Force, Targets};
use crate::world::{Event, World};
use crate::{Player, Town, Vec2};

/// The part of the world that hits can change, and what they leave behind.
pub(crate) struct Field<'a> {
    pub(crate) balance: &'a Balance,
    pub(crate) town: &'a Town,
    pub(crate) players: &'a [Player],
    pub(crate) targets: Targets<'a>,
    pub(crate) events: &'a mut Vec<Event>,
    pub(crate) explosions: Vec<Blast>,
    /// Explosions of projectiles, and the weapons they came from.
    pub(crate) splashes: Vec<(usize, Blast)>,
    pub(crate) shards: Vec<Bullet>,
    pub(crate) puddles: Vec<Puddle>,
    /// Players who caught what came back to them.
    pub(crate) caught: Vec<usize>,
}

impl Field<'_> {
    /// Lets something hit the world, and then takes care of what is left behind.
    pub(crate) fn with(world: &mut World, work: impl FnOnce(&mut Field<'_>)) {
        let mut field = Field {
            balance: &world.balance,
            town: &world.town,
            players: &world.players,
            targets: Targets {
                balance: &world.balance,
                enemies: &mut world.enemies,
                herd: OnceCell::new(),
            },
            events: &mut world.events,
            explosions: Vec::new(),
            splashes: Vec::new(),
            shards: Vec::new(),
            puddles: Vec::new(),
            caught: Vec::new(),
        };
        work(&mut field);
        let Field {
            explosions,
            splashes,
            shards,
            puddles,
            caught,
            ..
        } = field;
        world.bullets.extend(shards);
        for puddle in puddles {
            puddle.pour(world);
        }
        for (weapon, blast) in splashes {
            blast.hurt(&mut world.enemies);
            world.events.push(Event::Splash {
                weapon,
                position: blast.position,
                radius: blast.radius,
            });
        }
        for blast in explosions {
            blast.hit(&mut world.enemies, &mut world.events);
        }
        for index in caught {
            if let Some(player) = world.players.get_mut(index) {
                player.reload();
                world.events.push(Event::Caught { player: index });
            }
        }
    }

    /// Where a player is, as long as they live.
    pub(crate) fn owner(&self, index: usize) -> Option<Vec2> {
        let player = self.players.get(index)?;
        player.is_alive().then_some(player.position)
    }

    /// The weapon of a player with everything their upgrades do to it.
    pub(crate) fn weapon_of(&self, index: usize) -> Option<&Weapon> {
        let player = self.players.get(index)?;
        Some(&player.loadout.weapon)
    }

    /// Something hits an enemy: damage, explosions, and lightning.
    pub(crate) fn land(&mut self, punch: &Punch, id: u32, place: Vec2, direction: Vec2) {
        let near = place.distance(punch.origin) < self.balance.perks.close_distance;
        let force = Force {
            damage: punch.force.damage * if near { punch.close } else { 1.0 },
            ..punch.force
        };
        if self.targets.strike(id, direction, &force) < 0.5 {
            self.events.push(Event::ArmorHit { position: place });
        }
        self.events.push(Event::Struck {
            weapon: punch.weapon,
            position: place,
            direction,
            critical: punch.critical,
        });
        let owner = Some(punch.force.owner);
        if punch.explosive {
            let upgrades = &self.balance.upgrades;
            self.explosions.push(Blast {
                position: place,
                radius: upgrades.explosion_radius * punch.blast_factor.sqrt(),
                damage: upgrades.explosion_damage * punch.blast_factor,
                owner,
            });
        }
        if punch.chain > 0 {
            self.arc_over(&punch.force, punch.chain, id, place);
        }
    }

    /// Lightning jumps from one enemy to the next.
    fn arc_over(&mut self, force: &Force, jumps: u8, id: u32, place: Vec2) {
        let mechanics = &self.balance.mechanics;
        let force = Force {
            damage: force.damage * mechanics.chain_percent / 100.0, // not-balance: percent
            knockback: 0.0,
            ..*force
        };
        let mut past = vec![id];
        let mut from = place;
        for _ in 0..jumps {
            let next = self.targets.closest(from, mechanics.chain_range, &past);
            let Some((id, to)) = next else {
                return;
            };
            self.targets.strike(id, Vec2::ZERO, &force);
            self.events.push(Event::Zapped { from, to });
            past.push(id);
            from = to;
        }
    }

    /// Smaller projectiles fan out behind an enemy that was hit.
    pub(crate) fn split(&mut self, bullet: &Bullet, id: u32, place: Vec2, direction: Vec2) {
        let gap = self.balance.mechanics.split_degrees.to_radians() * 2.0;
        let middle = f32::from(bullet.punch.split - 1) * 0.5;
        for number in 0..bullet.punch.split {
            let turn = (f32::from(number) - middle) * gap;
            let mut shard = bullets::shard(self.balance, bullet, id, direction.rotated(turn));
            shard.position = place;
            self.shards.push(shard);
        }
    }
}
