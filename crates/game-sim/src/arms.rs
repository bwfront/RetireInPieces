//! What upgrades do beyond better numbers, and what a pensioner has to keep track of for them.

use game_data::{Balance, Combo, Gadget, Upgrade, Weapon};

use crate::blasts::Blast;
use crate::loadout::factor;
use crate::world::{Event, World};
use crate::{Enemy, Player, Vec2};

/// Effects of upgrades that need more than a better number in the weapon.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Tricks {
    /// Chance that the lightning of a hit jumps on.
    pub(crate) chain_percent: u8,
    /// Projectiles that come out of the first hit.
    pub(crate) split: u8,
    /// Shots that also go backwards.
    pub(crate) rear: u8,
    /// Damage factor against the slowed and stunned, and while standing still.
    pub(crate) mean: f32,
    pub(crate) still: f32,
    /// Fire rate factor after a dash.
    pub(crate) haste: f32,
    pub(crate) kill_blast_percent: u8,
    pub(crate) fire_spread_percent: u8,
    /// Kills until the weapon goes wild, or 0.
    pub(crate) frenzy_kills: u32,
    /// Damage per second of the puddles behind a dash.
    pub(crate) dash_puddle: f32,
    pub(crate) hurt_blast: f32,
    pub(crate) lives: u8,
    pub(crate) gadget_cooldown: f32,
    /// Gadgets that fit into the pockets.
    pub(crate) pockets: u8,
}

impl Tricks {
    pub(crate) fn new(found: &[&Upgrade]) -> Self {
        let sum = |value: fn(&Upgrade) -> f32| found.iter().map(|upgrade| value(upgrade)).sum();
        let count = |value: fn(&Upgrade) -> u8| {
            let mut all = found.iter().map(|upgrade| value(upgrade));
            all.try_fold(0_u8, u8::checked_add).unwrap_or(u8::MAX)
        };
        // Finding it again halves the kills.
        let frenzies = found.iter().filter(|upgrade| upgrade.frenzy_kills > 0);
        let frenzy_kills = frenzies.fold(0_u32, |kills, upgrade| {
            if kills == 0 {
                upgrade.frenzy_kills
            } else {
                kills.midpoint(1)
            }
        });
        Self {
            chain_percent: count(|upgrade| upgrade.chain_percent),
            split: count(|upgrade| upgrade.split),
            rear: count(|upgrade| upgrade.rear_shots),
            mean: factor(sum(|upgrade| upgrade.helpless_damage_percent)),
            still: factor(sum(|upgrade| upgrade.still_damage_percent)),
            haste: factor(sum(|upgrade| upgrade.dash_haste_percent)),
            kill_blast_percent: count(|upgrade| upgrade.kill_blast_percent),
            fire_spread_percent: count(|upgrade| upgrade.fire_spread_percent),
            frenzy_kills,
            dash_puddle: sum(|upgrade| upgrade.dash_puddle_damage),
            hurt_blast: sum(|upgrade| upgrade.hurt_blast_damage),
            lives: count(|upgrade| upgrade.extra_lives),
            gadget_cooldown: factor(sum(|upgrade| upgrade.gadget_cooldown_percent)),
            pockets: count(|upgrade| upgrade.extra_gadgets).saturating_add(1),
        }
    }
}

/// What upgrades change about the special things a weapon can do.
pub(crate) fn tune(balance: &Balance, weapon: Weapon, found: &[&Upgrade]) -> Weapon {
    let sum = |value: fn(&Upgrade) -> f32| -> f32 {
        found.iter().map(|upgrade| value(upgrade)).sum::<f32>()
    };
    let damage = factor(sum(|upgrade| upgrade.damage_percent));
    let size = factor(sum(|upgrade| upgrade.size_percent));
    let blast = factor(sum(|upgrade| upgrade.blast_percent)).sqrt();
    let homing = sum(|upgrade| upgrade.homing_degrees);
    let bounces = found
        .iter()
        .fold(0_u8, |all, upgrade| all.saturating_add(upgrade.bounces));
    let swings = weapon.arc_degrees > 0.0;
    let mut range = weapon.range;
    if swings {
        let longer = f32::from(weapon.pierce) * balance.mechanics.arc_reach_per_pierce;
        range = size.sqrt().mul_add(range, longer);
    }
    Weapon {
        range,
        // A stick cannot find its way, but it can be swung wider.
        arc_degrees: if swings {
            homing.mul_add(0.5, weapon.arc_degrees).min(360.0) // not-balance: a full circle
        } else {
            0.0
        },
        homing_degrees: weapon.homing_degrees + homing,
        // It does not bounce either, but whoever is hit bumps into others.
        chain: weapon
            .chain
            .saturating_add(if swings { bounces } else { 0 }),
        bounces: weapon.bounces.saturating_add(bounces),
        charge_seconds: weapon.charge_seconds / factor(sum(|upgrade| upgrade.fire_rate_percent)),
        burn_damage: weapon
            .burn_damage
            .mul_add(damage, sum(|upgrade| upgrade.burn_damage)),
        bullet_radius: weapon.bullet_radius * size,
        blast_radius: weapon.blast_radius * size.sqrt(),
        puddle_radius: weapon.puddle_radius * blast * size.sqrt(),
        puddle_damage: weapon.puddle_damage * damage,
        ..weapon
    }
}

/// What changes while a pensioner fights.
#[derive(Debug, Clone, Default)]
pub struct Arms {
    /// Index into the gadgets of the balance data. The heirs keep it.
    pub gadget: usize,
    /// Gadgets in the pockets.
    pub stock: u8,
    /// Seconds until there is one more.
    pub recharge: f32,
    /// How far the next shot is charged, from 0 to 1.
    pub charge: f32,
    /// How much of its full force the current shot has.
    pub(crate) power: f32,
    /// Seconds in which the weapon still goes wild.
    pub frenzy: f32,
    /// Kills since the last time it did.
    pub kills: u32,
    pub(crate) haste: f32,
    /// Seconds until the next explosion of anger, and whether it is due.
    pub(crate) temper: f32,
    pub(crate) snapped: bool,
    /// How often this pensioner has refused to die.
    pub(crate) refusals: u8,
    /// Where the last puddle of a dash is.
    pub(crate) spilled: Vec2,
}

impl Arms {
    pub(crate) fn new(gadget: usize) -> Self {
        Self {
            gadget,
            stock: 1,
            power: 1.0,
            ..Self::default()
        }
    }

    /// Swaps the gadget. The pockets are full at once.
    pub(crate) fn pocket(&mut self, gadget: usize) {
        self.gadget = gadget;
        self.stock = self.stock.max(1);
    }

    /// Time passes. The pockets fill up one by one.
    pub(crate) fn rest(&mut self, tricks: &Tricks, gadget: &Gadget, seconds: f32) {
        self.frenzy = (self.frenzy - seconds).max(0.0);
        self.haste = (self.haste - seconds).max(0.0);
        self.temper = (self.temper - seconds).max(0.0);
        if self.stock >= tricks.pockets {
            self.recharge = gadget.cooldown * tricks.gadget_cooldown;
            return;
        }
        self.recharge -= seconds;
        if self.recharge <= 0.0 {
            self.stock += 1;
            self.recharge = gadget.cooldown * tricks.gadget_cooldown;
        }
    }

    /// How much faster the weapon works right now.
    pub(crate) fn pace(&self, tricks: &Tricks, combo: &Combo) -> f32 {
        let haste = if self.haste > 0.0 { tricks.haste } else { 1.0 };
        if self.frenzy > 0.0 {
            haste * factor(combo.frenzy_percent)
        } else {
            haste
        }
    }

    /// Charges the next shot while the trigger is held. Says when it goes off: with full force, or
    /// when the trigger is released.
    pub(crate) fn charge_up(&mut self, trigger: bool, least: f32, step: f32) -> bool {
        if trigger {
            self.charge = (self.charge + step).min(1.0);
        }
        let goes_off = self.charge >= 1.0 || (!trigger && self.charge > 0.0);
        if goes_off {
            self.power = self.charge.max(least);
            self.charge = 0.0;
        }
        goes_off
    }
}

/// An explosion around a player.
pub(crate) fn outburst(player: &Player, index: usize, radius: f32, damage: f32) -> Blast {
    Blast {
        position: player.position,
        radius: radius * player.loadout.blast_factor.sqrt(),
        damage: damage * player.loadout.blast_factor,
        owner: Some(index),
    }
}

/// The will says: not today. Returns the explosion that makes room.
pub(crate) fn refuse(player: &mut Player, index: usize, combo: &Combo) -> Option<Blast> {
    if player.arms.refusals >= player.loadout.tricks.lives {
        return None;
    }
    player.arms.refusals += 1;
    player.health = player.loadout.health * combo.refusal_health_percent / 100.0; // not-balance: percent
    player.protection = combo.refusal_seconds;
    Some(outburst(
        player,
        index,
        combo.refusal_radius,
        combo.refusal_damage,
    ))
}

/// Whoever killed an enemy may get something out of it.
pub(crate) fn count_kill(world: &mut World, dead: &Enemy) {
    let Some(index) = dead.hurt_by else {
        return;
    };
    let Some(player) = world.players.get_mut(index) else {
        return;
    };
    let combo = &world.balance.upgrades.combo;
    let tricks = &player.loadout.tricks;
    if tricks.frenzy_kills > 0 && player.arms.frenzy <= 0.0 && player.is_alive() {
        player.arms.kills += 1;
        if player.arms.kills >= tricks.frenzy_kills {
            player.arms.kills = 0;
            player.arms.frenzy = combo.frenzy_seconds;
            world.events.push(Event::Frenzy { player: index });
        }
    }
    let tricks = &player.loadout.tricks;
    if dead.is_burning() && world.rng.percent(tricks.fire_spread_percent) {
        let burn_seconds = world.balance.upgrades.burn_seconds;
        for enemy in &mut world.enemies {
            if enemy.position.distance(dead.position) < combo.fire_spread_radius {
                enemy.ignite(burn_seconds, dead.burning.1);
                enemy.awake = true;
                enemy.hurt_by = Some(index);
            }
        }
        world.events.push(Event::FireSpread {
            position: dead.position,
            radius: combo.fire_spread_radius,
        });
    }
    if world.rng.percent(tricks.kill_blast_percent) {
        let blast = Blast {
            position: dead.position,
            ..outburst(
                player,
                index,
                combo.kill_blast_radius,
                combo.kill_blast_damage,
            )
        };
        blast.hit(&mut world.enemies, &mut world.events);
    }
}

impl Player {
    /// Whether the weapon also fires backwards.
    pub const fn shoots_back(&self) -> bool {
        self.loadout.tricks.rear > 0
    }

    /// Kills until the weapon goes wild, or 0 when it never does.
    pub const fn frenzy_goal(&self) -> u32 {
        self.loadout.tricks.frenzy_kills
    }

    /// Gadgets that fit into the pockets.
    pub const fn pockets(&self) -> u8 {
        self.loadout.tricks.pockets
    }
}
