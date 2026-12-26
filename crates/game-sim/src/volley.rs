//! Shots: which projectiles leave the barrel, and what they can do.

use std::f32::consts::TAU;

use game_data::{Aim, Balance, Weapon};

use crate::bullets::{Bullet, Punch};
use crate::loadout::factor;
use crate::math::Rng;
use crate::targets::Force;
use crate::{Player, Town, Vec2};

impl Player {
    /// What one projectile or one swing of the weapon in this place does to whoever it hits.
    pub(crate) fn punch(
        &self,
        balance: &Balance,
        index: usize,
        slot: usize,
        rng: &mut Rng,
    ) -> Option<Punch> {
        let critical = rng.percent(self.loadout.critical_chance);
        let weapon = self.loadout.weapon(slot)?;
        let tricks = &self.loadout.tricks;
        let mut rage = 1.0;
        if self.health < self.loadout.health * 0.5 {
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
        let number = self.armed.get(slot)?.weapon;
        Some(Punch {
            force: Force {
                owner: index,
                weapon: Some(number),
                damage: weapon.damage * rage * lucky,
                knockback: weapon.knockback,
                glue: self.loadout.glue,
                burn: weapon.burn_damage,
                stun: weapon.stun_seconds,
                mean: tricks.mean,
                critical,
            },
            weapon: number,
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
            split: weapon.split,
            origin: self.position,
            close: factor(habit.close_damage_percent),
        })
    }

    pub(crate) fn shoot(
        &self,
        balance: &Balance,
        index: usize,
        slot: usize,
        aim: Vec2,
        town: &Town,
        rng: &mut Rng,
    ) -> Vec<Bullet> {
        let Some(weapon) = self.loadout.weapon(slot) else {
            return Vec::new();
        };
        let mut shots = Vec::new();
        let mut fire = |direction: Vec2, rng: &mut Rng| {
            let position = self.muzzle(town, weapon, direction);
            let punch = self.punch(balance, index, slot, rng);
            let bullet = punch.map(|punch| Bullet::new(weapon, punch, position, direction));
            shots.extend(bullet);
        };
        let count = f32::from(weapon.pellets);
        if weapon.aim == Aim::Around {
            for number in 0..weapon.pellets {
                fire(aim.rotated(f32::from(number) / count * TAU), rng);
            }
            return shots;
        }
        let spread = weapon.spread_degrees.to_radians();
        let mut fan = |aim: Vec2, pellets: u8, rng: &mut Rng| {
            for number in 0..pellets {
                // Everyone has a part of the spread, so that there are no gaps.
                let share = (f32::from(number) + rng.range(0.0, 1.0)) / f32::from(pellets);
                fire(aim.rotated(spread * (share - 0.5)), rng);
            }
        };
        fan(aim, weapon.pellets, rng);
        let rear = self.loadout.tricks.rear;
        fan(
            aim * -1.0,
            rear.saturating_mul(weapon.pellets.div_ceil(2)),
            rng,
        );
        shots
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
