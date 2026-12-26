use game_data::{Balance, Habit, Upgrade, Weapon};

use crate::arms::{self, Tricks};
use crate::{Armed, people};

/// What a pensioner can do with everything they carry.
#[derive(Debug, Clone, PartialEq)]
pub struct Loadout {
    /// The weapon in the hands: the first one.
    pub weapon: Weapon,
    others: Vec<Weapon>,
    /// Health of a healthy pensioner.
    pub health: f32,
    pub speed: f32,
    pub dash_cooldown: f32,
    /// Share of the damage that gets through.
    pub(crate) toughness: f32,
    /// Damage factor below half of the health.
    pub(crate) wounded_factor: f32,
    /// Damage factor of explosions.
    pub(crate) blast_factor: f32,
    /// Health per second.
    pub(crate) regeneration: f32,
    /// Health per kill.
    pub(crate) kill_heal: f32,
    /// Speed factor of enemies that were hit.
    pub(crate) glue: f32,
    pub(crate) explode_percent: u8,
    pub(crate) critical_chance: u8,
    pub gnomes: u8,
    pub(crate) dash_blast: bool,
    pub(crate) farewell: bool,
    /// Effects that need more than a better number.
    pub(crate) tricks: Tricks,
    /// Rules of their own.
    pub habit: Habit,
}

/// Bonuses add up. Reductions get weaker, so nothing ever reaches zero.
pub(crate) fn factor(percent: f32) -> f32 {
    let share = percent / 100.0; // not-balance: percent
    if share < 0.0 {
        (1.0 - share).recip()
    } else {
        1.0 + share
    }
}

/// A weapon on its level, without any upgrades.
fn raise(base: &Weapon, armed: Armed) -> Weapon {
    let evolution = base.evolution.as_ref().filter(|_| armed.evolved);
    let boost = base.boost(armed.level);
    let boost = evolution.map_or_else(|| boost.clone(), |evolution| boost.and(&evolution.boost));
    let damage = factor(boost.damage_percent);
    let rate = factor(boost.fire_rate_percent);
    let size = factor(boost.size_percent);
    let lasting = factor(boost.duration_percent);
    Weapon {
        pellets: base.pellets.saturating_add(boost.pellets),
        pierce: base.pierce.saturating_add(boost.pierce),
        bounces: base.bounces.saturating_add(boost.bounces),
        chain: base.chain.saturating_add(boost.chain),
        split: base.split.saturating_add(boost.split),
        damage: base.damage * damage,
        blast_damage: base.blast_damage * damage,
        puddle_damage: base.puddle_damage * damage,
        burn_damage: base.burn_damage * damage,
        shots_per_second: base.shots_per_second * rate,
        charge_seconds: base.charge_seconds / rate,
        bullet_radius: base.bullet_radius * size,
        blast_radius: base.blast_radius * size,
        puddle_radius: base.puddle_radius * size,
        range: base.range * factor(boost.range_percent),
        stun_seconds: base.stun_seconds * lasting,
        pin_seconds: base.pin_seconds * lasting,
        puddle_seconds: base.puddle_seconds * lasting,
        mine_seconds: base.mine_seconds * lasting,
        homing_degrees: base.homing_degrees + boost.homing_degrees,
        arc_degrees: (base.arc_degrees + boost.arc_degrees).min(360.0), // not-balance: a full circle
        aim: evolution
            .and_then(|evolution| evolution.aim)
            .unwrap_or(base.aim),
        returns: base.returns || evolution.is_some_and(|evolution| evolution.returns),
        through_walls: base.through_walls
            || evolution.is_some_and(|evolution| evolution.through_walls),
        ..base.clone()
    }
}

/// A weapon in the hands of someone with these upgrades.
fn tune(balance: &Balance, armed: Armed, found: &[&Upgrade]) -> Option<Weapon> {
    let sum = |value: fn(&Upgrade) -> f32| found.iter().map(|upgrade| value(upgrade)).sum();
    let count = |value: fn(&Upgrade) -> u8| {
        let values = found.iter().map(|upgrade| value(upgrade));
        values.fold(0_u8, u8::saturating_add)
    };
    let base = balance.weapons.get(armed.weapon)?;
    let raised = raise(base, armed);
    let damage = factor(sum(|upgrade| upgrade.damage_percent));
    let blast = factor(sum(|upgrade| upgrade.blast_percent));
    let extra = count(|upgrade| upgrade.extra_bullets).saturating_mul(base.pellets);
    let pellets = raised.pellets.saturating_add(extra);
    // Everyone of them needs some room.
    let more = f32::from(pellets.saturating_sub(base.pellets));
    let wide = base.spread_degrees * f32::from(pellets) / f32::from(base.pellets);
    let spread = wide.max(more * balance.mechanics.barrel_degrees);
    let weapon = Weapon {
        pellets,
        spread_degrees: spread.min(180.0), // not-balance: half a circle
        damage: raised.damage * damage,
        shots_per_second: raised.shots_per_second
            * factor(sum(|upgrade| upgrade.fire_rate_percent)),
        knockback: raised.knockback * factor(sum(|upgrade| upgrade.knockback_percent)),
        blast_radius: raised.blast_radius * blast.sqrt(),
        blast_damage: raised.blast_damage * blast * damage,
        bullet_speed: raised.bullet_speed
            * factor(sum(|upgrade| upgrade.habit.bullet_speed_percent)),
        pierce: raised
            .pierce
            .saturating_add(count(|upgrade| upgrade.pierce)),
        ..raised
    };
    Some(arms::tune(balance, weapon, found))
}

impl Loadout {
    /// The weapon in this place, counted from 0.
    pub fn weapon(&self, slot: usize) -> Option<&Weapon> {
        slot.checked_sub(1)
            .map_or(Some(&self.weapon), |other| self.others.get(other))
    }

    /// The same effect may appear several times. `None` when there is no weapon.
    pub(crate) fn new(balance: &Balance, armed: &[Armed], found: &[&Upgrade]) -> Option<Self> {
        let sum = |value: fn(&Upgrade) -> f32| found.iter().map(|upgrade| value(upgrade)).sum();
        let count = |value: fn(&Upgrade) -> u8| {
            found
                .iter()
                .fold(0_u8, |all, upgrade| all.saturating_add(value(upgrade)))
        };
        let extra_health: f32 = sum(|upgrade| upgrade.health);
        let stats = &balance.pensioner;
        let blast_factor = factor(sum(|upgrade| upgrade.blast_percent));
        let mut weapons = armed.iter().map(|armed| tune(balance, *armed, found));
        let weapon = weapons.next()??;
        let others: Vec<Weapon> = weapons.collect::<Option<_>>()?;
        let armor = std::iter::once(&weapon).chain(&others);
        let armor: f32 = armor.map(|weapon| weapon.armor_percent).sum();
        Some(Self {
            weapon,
            others,
            tricks: Tricks::new(found),
            health: stats.health + extra_health,
            speed: stats.speed * factor(sum(|upgrade| upgrade.speed_percent)),
            dash_cooldown: stats.dash_cooldown
                * factor(sum(|upgrade| upgrade.dash_cooldown_percent)),
            toughness: factor(-sum(|upgrade| upgrade.armor_percent) - armor),
            wounded_factor: factor(sum(|upgrade| upgrade.wounded_damage_percent)),
            blast_factor,
            regeneration: sum(|upgrade| upgrade.regeneration),
            kill_heal: sum(|upgrade| upgrade.kill_heal),
            glue: factor(-sum(|upgrade| upgrade.slow_percent)),
            explode_percent: count(|upgrade| upgrade.explode_percent),
            critical_chance: count(|upgrade| upgrade.critical_chance),
            gnomes: count(|upgrade| upgrade.gnomes),
            dash_blast: found.iter().any(|upgrade| upgrade.dash_blast),
            farewell: found.iter().any(|upgrade| upgrade.farewell),
            habit: people::habit(found.iter().copied()),
        })
    }
}
