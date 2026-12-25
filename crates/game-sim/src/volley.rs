//! Shots: which projectiles leave the barrel, and what they can do.

use game_data::{Balance, Weapon};

use crate::bullets::{Bullet, Punch};
use crate::loadout::factor;
use crate::math::Rng;
use crate::targets::Force;
use crate::{Player, Town, Vec2};

impl Player {
    /// What one projectile or one swing does to whoever it hits.
    pub(crate) fn punch(&self, balance: &Balance, index: usize, rng: &mut Rng) -> Punch {
        let critical = rng.percent(self.loadout.critical_chance);
        let weapon = &self.loadout.weapon;
        let tricks = &self.loadout.tricks;
        let wounded = self.health < self.loadout.health * 0.5;
        let mut rage = self.arms.power;
        if wounded {
            rage *= self.loadout.wounded_factor;
        }
        let habit = &self.loadout.habit;
        if self.velocity.length() < balance.perks.steady_speed {
            rage *= factor(habit.steady_damage_percent);
        }
        let lucky = if critical {
            balance.upgrades.critical_percent / 100.0 // not-balance: percent
        } else {
            1.0
        };
        Punch {
            force: Force {
                owner: index,
                damage: weapon.damage * rage * lucky,
                knockback: weapon.knockback,
                glue: self.loadout.glue,
                burn: weapon.burn_damage,
                stun: weapon.stun_seconds,
                mean: tricks.mean,
            },
            weapon: self.weapon,
            critical,
            blast: (weapon.blast_radius > 0.0)
                .then_some((weapon.blast_radius, weapon.blast_damage * rage)),
            explosive: rng.percent(self.loadout.explode_percent),
            blast_factor: self.loadout.blast_factor,
            chain: if rng.percent(tricks.chain_percent) {
                let jumps = balance.mechanics.chain_jumps;
                weapon.chain.saturating_add(jumps)
            } else {
                weapon.chain
            },
            split: tricks.split,
            origin: self.position,
            close: factor(habit.close_damage_percent),
        }
    }

    pub(crate) fn shoot(
        &self,
        balance: &Balance,
        index: usize,
        town: &Town,
        rng: &mut Rng,
    ) -> Vec<Bullet> {
        let weapon = &self.loadout.weapon;
        // More barrels spread more, more pellets do not.
        let barrels = f32::from(self.loadout.bullets) / f32::from(weapon.pellets.max(1));
        // Barrels that shoot precisely must not all hit the same spot.
        let spread = weapon.spread_degrees.max(barrels - 1.0);
        let half = spread.to_radians() * barrels * 0.5;
        let rear = self.loadout.tricks.rear.saturating_mul(weapon.pellets);
        let ahead = (0..self.loadout.bullets).map(|_| self.aim);
        let behind = (0..rear).map(|_| self.aim * -1.0);
        ahead
            .chain(behind)
            .map(|aim| {
                let direction = aim.rotated(rng.range(-half, half));
                let position = self.muzzle(town, weapon, aim);
                let punch = self.punch(balance, index, rng);
                Bullet::new(weapon, punch, position, direction)
            })
            .collect()
    }

    /// The barrels must not reach through a wall.
    fn muzzle(&self, town: &Town, weapon: &Weapon, aim: Vec2) -> Vec2 {
        let muzzle = self.position + aim * weapon.muzzle_distance;
        if weapon.through_walls || town.is_clear(self.position, muzzle, weapon.bullet_radius) {
            muzzle
        } else {
            self.position
        }
    }
}
