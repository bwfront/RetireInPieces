use game_data::{Balance, Upgrade, Weapon};

use crate::arms::{self, Tricks};

/// What a pensioner can do with everything they carry.
#[derive(Debug, Clone, PartialEq)]
pub struct Loadout {
    pub weapon: Weapon,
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
    /// Projectiles per shot.
    pub(crate) bullets: u8,
    pub(crate) explode_percent: u8,
    pub(crate) critical_chance: u8,
    pub gnomes: u8,
    pub(crate) dash_blast: bool,
    pub(crate) farewell: bool,
    /// Effects that need more than a better number.
    pub(crate) tricks: Tricks,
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

impl Loadout {
    /// `upgrades` holds indexes into the balance data. The same one may appear several times.
    pub(crate) fn new(balance: &Balance, base: &Weapon, upgrades: &[usize]) -> Self {
        let found: Vec<&Upgrade> = upgrades
            .iter()
            .filter_map(|index| balance.upgrades.list.get(*index))
            .collect();
        let sum = |value: fn(&Upgrade) -> f32| found.iter().map(|upgrade| value(upgrade)).sum();
        let count = |value: fn(&Upgrade) -> u8| {
            found
                .iter()
                .fold(0_u8, |all, upgrade| all.saturating_add(value(upgrade)))
        };
        let extra_health: f32 = sum(|upgrade| upgrade.health);
        let stats = &balance.pensioner;
        let blast_factor = factor(sum(|upgrade| upgrade.blast_percent));
        let weapon = Weapon {
            damage: base.damage * factor(sum(|upgrade| upgrade.damage_percent)),
            shots_per_second: base.shots_per_second
                * factor(sum(|upgrade| upgrade.fire_rate_percent)),
            knockback: base.knockback * factor(sum(|upgrade| upgrade.knockback_percent)),
            blast_radius: base.blast_radius * blast_factor.sqrt(),
            blast_damage: base.blast_damage
                * blast_factor
                * factor(sum(|upgrade| upgrade.damage_percent)),
            pierce: base.pierce.saturating_add(count(|upgrade| upgrade.pierce)),
            ..base.clone()
        };
        Self {
            weapon: arms::tune(balance, weapon, &found),
            tricks: Tricks::new(&found),
            health: stats.health + extra_health,
            speed: stats.speed * factor(sum(|upgrade| upgrade.speed_percent)),
            dash_cooldown: stats.dash_cooldown
                * factor(sum(|upgrade| upgrade.dash_cooldown_percent)),
            toughness: factor(-sum(|upgrade| upgrade.armor_percent) - base.armor_percent),
            wounded_factor: factor(sum(|upgrade| upgrade.wounded_damage_percent)),
            blast_factor,
            regeneration: sum(|upgrade| upgrade.regeneration),
            kill_heal: sum(|upgrade| upgrade.kill_heal),
            glue: factor(-sum(|upgrade| upgrade.slow_percent)),
            bullets: count(|upgrade| upgrade.extra_bullets)
                .saturating_add(1)
                .saturating_mul(base.pellets),
            explode_percent: count(|upgrade| upgrade.explode_percent),
            critical_chance: count(|upgrade| upgrade.critical_chance),
            gnomes: count(|upgrade| upgrade.gnomes),
            dash_blast: found.iter().any(|upgrade| upgrade.dash_blast),
            farewell: found.iter().any(|upgrade| upgrade.farewell),
        }
    }
}
