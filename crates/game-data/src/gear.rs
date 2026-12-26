//! What pensioners carry: weapons and upgrades.

use serde::Deserialize;

use crate::arsenal::{Combo, Rarities, Rarity};
use crate::growth::{Aim, Boost, Evolution};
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
    /// A swing or a wave that hits everyone within these degrees and `range` at once. With 0, the
    /// weapon fires projectiles.
    #[serde(default)]
    pub arc_degrees: f32,
    /// Seconds a shot has to be charged.
    #[serde(default)]
    pub charge_seconds: f32,
    /// How often a projectile jumps on to another enemy or off a wall.
    #[serde(default)]
    pub bounces: u8,
    /// How far a projectile turns towards enemies in a second.
    #[serde(default)]
    pub homing_degrees: f32,
    /// Enemies the lightning of a hit jumps to.
    #[serde(default)]
    pub chain: u8,
    /// Whoever is hit stands still for so long.
    #[serde(default)]
    pub stun_seconds: f32,
    /// Projectiles carry enemies along and pin them for so long.
    #[serde(default)]
    pub pin_seconds: f32,
    /// Damage per second to whoever is hit.
    #[serde(default)]
    pub burn_damage: f32,
    /// What a projectile leaves on the ground. The damage is per second.
    #[serde(default)]
    pub puddle_radius: f32,
    #[serde(default)]
    pub puddle_seconds: f32,
    #[serde(default)]
    pub puddle_damage: f32,
    /// Projectiles lie down and wait for enemies for so long.
    #[serde(default)]
    pub mine_seconds: f32,
    /// Projectiles come back, and hit again on their way.
    #[serde(default)]
    pub returns: bool,
    #[serde(default)]
    pub through_walls: bool,
    /// How much better the owner withstands hits, for weapons that only work up close.
    #[serde(default)]
    pub armor_percent: f32,
    /// Projectiles that come out of the first enemy a projectile hits.
    #[serde(default)]
    pub split: u8,
    #[serde(default)]
    pub aim: Aim,
    /// What the second level and every one after it bring.
    #[serde(default, rename = "level")]
    pub levels: Vec<Boost>,
    pub evolution: Option<Evolution>,
}

const fn one() -> u8 {
    1
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrades {
    /// The highest level of upgrades that do not say it themselves.
    pub most: u8,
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
    pub rarity: Rarities,
    pub combo: Combo,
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
    /// How often a player can take it. 0 is as often as most others.
    pub most: u8,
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
    pub rarity: Rarity,
    /// Enemies or walls a projectile bounces off.
    pub bounces: u8,
    /// How far projectiles turn towards enemies in a second. Swings get wider.
    pub homing_degrees: f32,
    /// Chance that the lightning of a hit jumps on.
    pub chain_percent: u8,
    /// Projectiles that come out of the first enemy a projectile hits.
    pub split: u8,
    /// Shots that also go backwards.
    pub rear_shots: u8,
    /// Bigger projectiles, swings, and puddles.
    pub size_percent: f32,
    /// More damage to enemies that are slowed, stunned, or pinned.
    pub helpless_damage_percent: f32,
    /// Higher fire rate for a moment after a dash.
    pub dash_haste_percent: f32,
    /// Chance that a kill explodes.
    pub kill_blast_percent: u8,
    /// Chance that fire jumps from the dead to everyone around them.
    pub fire_spread_percent: u8,
    /// After so many kills, the weapon goes wild for a moment.
    pub frenzy_kills: u16,
    /// Damage per second of the puddles that a dash leaves behind.
    pub dash_puddle_damage: f32,
    /// Damage of the explosion when the owner gets hurt.
    pub hurt_blast_damage: f32,
    /// How often the owner refuses to die.
    pub extra_lives: u8,
    pub gadget_cooldown_percent: f32,
    /// Gadgets in stock on top of the first one.
    pub extra_gadgets: u8,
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
                ("arc_degrees", self.arc_degrees),
                ("charge_seconds", self.charge_seconds),
                ("homing_degrees", self.homing_degrees),
                ("stun_seconds", self.stun_seconds),
                ("pin_seconds", self.pin_seconds),
                ("burn_damage", self.burn_damage),
                ("puddle_radius", self.puddle_radius),
                ("puddle_seconds", self.puddle_seconds),
                ("puddle_damage", self.puddle_damage),
                ("mine_seconds", self.mine_seconds),
                ("armor_percent", self.armor_percent),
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
        if self.arc_degrees > 360.0 {
            return wrong("swings more than all the way around");
        }
        if (self.puddle_radius > 0.0) != (self.puddle_seconds > 0.0) {
            return wrong("has a puddle without a size or without a duration");
        }
        if self.mine_seconds > 0.0 && self.blast_radius <= 0.0 {
            return wrong("lays mines that do not explode");
        }
        Ok(())
    }
}

impl Upgrades {
    /// How often a player can take this upgrade.
    pub const fn highest_level(&self, upgrade: &Upgrade) -> u8 {
        if upgrade.most == 0 {
            self.most
        } else {
            upgrade.most
        }
    }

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
        if self.most == 0 {
            return Err(invalid(file, "most must be greater than 0"));
        }
        self.rarity.validate()?;
        self.combo.validate()?;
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
                most: upgrade.most,
                rarity: upgrade.rarity,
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
