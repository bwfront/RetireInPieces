//! What pensioners carry: weapons and upgrades.

use serde::Deserialize;

use crate::model::{DataError, invalid, not_negative, positive, unique};
use crate::people::Habit;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    pub id: String,
    /// Deposit bottles that unlock it. 0 is always available.
    #[serde(default)]
    pub price: u32,
    /// What the presentation shows flying.
    pub projectile: String,
    pub damage: f32,
    /// Projectiles per shot.
    #[serde(default = "one")]
    pub pellets: u8,
    /// Enemies a projectile passes through.
    #[serde(default)]
    pub pierce: u8,
    /// 0 for projectiles that do not explode.
    #[serde(default)]
    pub blast_radius: f32,
    #[serde(default)]
    pub blast_damage: f32,
    pub shots_per_second: f32,
    pub spin_up_seconds: f32,
    pub spread_degrees: f32,
    pub bullet_speed: f32,
    pub bullet_radius: f32,
    pub range: f32,
    pub knockback: f32,
    pub muzzle_distance: f32,
}

const fn one() -> u8 {
    1
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrades {
    pub explosion_radius: f32,
    pub explosion_damage: f32,
    pub dash_blast_radius: f32,
    pub dash_blast_damage: f32,
    pub critical_percent: f32,
    pub slow_seconds: f32,
    pub burn_seconds: f32,
    pub gnome_distance: f32,
    pub gnome_radius: f32,
    pub gnome_turns_per_second: f32,
    pub gnome_damage: f32,
    pub gnome_cooldown: f32,
    pub farewell_radius: f32,
    pub farewell_damage: f32,
    #[serde(rename = "upgrade")]
    pub list: Vec<Upgrade>,
}

/// Everything an upgrade changes. What it does not mention stays the same.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Upgrade {
    pub id: String,
    /// Deposit bottles that unlock it. 0 is always available.
    pub price: u32,
    /// How often it turns up compared to others.
    pub weight: u32,
    pub damage_percent: f32,
    /// More damage below half of the health.
    pub wounded_damage_percent: f32,
    pub fire_rate_percent: f32,
    pub knockback_percent: f32,
    pub speed_percent: f32,
    pub dash_cooldown_percent: f32,
    /// How much better the owner withstands hits.
    pub armor_percent: f32,
    /// Bigger and stronger explosions.
    pub blast_percent: f32,
    pub health: f32,
    /// Health per second.
    pub regeneration: f32,
    /// Health per kill.
    pub kill_heal: f32,
    /// Hits slow enemies down.
    pub slow_percent: f32,
    /// Damage per second to enemies that were hit.
    pub burn_damage: f32,
    /// Enemies a bullet passes through.
    pub pierce: u8,
    pub extra_bullets: u8,
    /// Chance that a hit explodes.
    pub explode_percent: u8,
    /// Chance for a critical hit.
    pub critical_chance: u8,
    /// Garden gnomes that circle around the owner.
    pub gnomes: u8,
    /// Whether a dash ends in an explosion.
    pub dash_blast: bool,
    /// Whether death is an explosion.
    pub farewell: bool,
    /// Rules of its own.
    pub habit: Habit,
}

impl Weapon {
    pub(crate) fn validate(&self, tick_rate: f32) -> Result<(), DataError> {
        let file = "weapons.toml";
        positive(
            file,
            &[
                ("damage", self.damage),
                ("shots_per_second", self.shots_per_second),
                ("spin_up_seconds", self.spin_up_seconds),
                ("bullet_speed", self.bullet_speed),
                ("bullet_radius", self.bullet_radius),
                ("range", self.range),
                ("muzzle_distance", self.muzzle_distance),
            ],
        )?;
        not_negative(
            file,
            &[
                ("blast_radius", self.blast_radius),
                ("blast_damage", self.blast_damage),
                ("knockback", self.knockback),
            ],
        )?;
        let wrong = |problem: &str| Err(invalid(file, format!("{} {problem}", self.id)));
        if self.shots_per_second > tick_rate {
            return wrong("fires more than one shot per tick");
        }
        if !(0.0..=180.0).contains(&self.spread_degrees) {
            return wrong("has an impossible spread");
        }
        if self.pellets == 0 {
            return wrong("fires nothing");
        }
        Ok(())
    }
}

impl Upgrades {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        let file = "upgrades.toml";
        positive(
            file,
            &[
                ("explosion_radius", self.explosion_radius),
                ("explosion_damage", self.explosion_damage),
                ("dash_blast_radius", self.dash_blast_radius),
                ("dash_blast_damage", self.dash_blast_damage),
                ("critical_percent", self.critical_percent),
                ("slow_seconds", self.slow_seconds),
                ("burn_seconds", self.burn_seconds),
                ("gnome_distance", self.gnome_distance),
                ("gnome_radius", self.gnome_radius),
                ("gnome_turns_per_second", self.gnome_turns_per_second),
                ("gnome_damage", self.gnome_damage),
                ("gnome_cooldown", self.gnome_cooldown),
                ("farewell_radius", self.farewell_radius),
                ("farewell_damage", self.farewell_damage),
            ],
        )?;
        unique(file, self.list.iter().map(|upgrade| upgrade.id.as_str()))?;
        if !self.list.iter().any(|upgrade| upgrade.price == 0) {
            return Err(invalid(file, "there must be at least one free upgrade"));
        }
        for upgrade in &self.list {
            upgrade.habit.validate(file)?;
            let plain = Upgrade {
                id: upgrade.id.clone(),
                price: upgrade.price,
                weight: upgrade.weight,
                ..Upgrade::default()
            };
            if upgrade.id.is_empty() || upgrade.weight == 0 || *upgrade == plain {
                return Err(invalid(
                    file,
                    format!("{:?} does nothing or never turns up", upgrade.id),
                ));
            }
        }
        Ok(())
    }
}
