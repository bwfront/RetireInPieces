//! What weapons, gadgets, and upgrades can do beyond simple shots.

use serde::Deserialize;

use crate::gear::Upgrade;
use crate::model::{Balance, DataError, invalid, not_negative, positive};

/// How the special things that weapons can do work. They are the same for every weapon.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mechanics {
    /// Projectiles bounce to enemies up to this far away, and keep this share of their damage.
    pub bounce_range: f32,
    pub bounce_percent: f32,
    pub homing_range: f32,
    /// Lightning jumps this far and does this share of the damage.
    pub chain_range: f32,
    pub chain_percent: f32,
    /// Enemies that lightning from upgrades jumps to.
    pub chain_jumps: u8,
    /// What comes out of the first enemy a projectile hits.
    pub split_degrees: f32,
    pub split_percent: f32,
    pub split_range: f32,
    /// Bigger enemies cannot be carried along.
    pub pin_radius: f32,
    /// Extra damage for whoever ends up on a wall, as a share of the hit.
    pub pin_wall_percent: f32,
    /// How close enemies come to a mine.
    pub mine_trigger: f32,
    /// Seconds between two hits of a puddle.
    pub puddle_interval: f32,
    /// Where the owner catches what comes back.
    pub catch_radius: f32,
    /// Swings hit thrown things back, with this share of their damage.
    pub bat_percent: f32,
    pub bat_speed: f32,
    /// How far apart projectiles fly when a weapon fires more of them than on its first level.
    pub barrel_degrees: f32,
    /// Swings do not pierce, so every pierced enemy makes them longer.
    pub arc_reach_per_pierce: f32,
}

/// How rare an upgrade is. The presentation has a color for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    #[default]
    Common,
    Rare,
    Legendary,
}

/// How often upgrades of each rarity turn up, compared to each other.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rarities {
    pub common: u32,
    pub rare: u32,
    pub legendary: u32,
}

/// Values behind the effects of upgrades that are the same for all of them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combo {
    /// The fire rate stays higher for so long after a dash.
    pub haste_seconds: f32,
    pub frenzy_seconds: f32,
    pub frenzy_percent: f32,
    pub kill_blast_radius: f32,
    pub kill_blast_damage: f32,
    pub fire_spread_radius: f32,
    pub dash_puddle_radius: f32,
    pub dash_puddle_seconds: f32,
    pub hurt_blast_radius: f32,
    pub hurt_blast_push: f32,
    pub hurt_blast_cooldown: f32,
    /// Refusing to die: health afterwards, protection, and the blast around it.
    pub refusal_health_percent: f32,
    pub refusal_seconds: f32,
    pub refusal_radius: f32,
    pub refusal_damage: f32,
}

/// The second thing every pensioner carries. It is thrown, lies there for a while, and then does
/// something to everyone around it.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Gadget {
    pub id: String,
    /// Deposit bottles that unlock it. 0 is always available.
    pub price: u32,
    /// Seconds until there is another one.
    pub cooldown: f32,
    pub throw_range: f32,
    pub throw_speed: f32,
    /// How long it lies there.
    pub seconds: f32,
    /// Enemies this close run to it while it lies there.
    pub lure_radius: f32,
    /// A wall for enemies and for what they throw, across the direction of the throw.
    pub wall_length: f32,
    /// Who is touched in the end.
    pub radius: f32,
    pub damage: f32,
    pub knockback: f32,
    pub stun_seconds: f32,
    /// Health for pensioners.
    pub heal: f32,
    /// Something that drives through the place in the end.
    pub drive: Option<Drive>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drive {
    pub speed: f32,
    /// Half of its width.
    pub radius: f32,
    pub damage: f32,
    pub knockback: f32,
    /// How far it comes and how far it goes on.
    pub distance: f32,
}

impl Mechanics {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        positive(
            "weapons.toml",
            &[
                ("bounce_range", self.bounce_range),
                ("bounce_percent", self.bounce_percent),
                ("homing_range", self.homing_range),
                ("chain_range", self.chain_range),
                ("chain_percent", self.chain_percent),
                ("split_degrees", self.split_degrees),
                ("split_percent", self.split_percent),
                ("split_range", self.split_range),
                ("pin_radius", self.pin_radius),
                ("pin_wall_percent", self.pin_wall_percent),
                ("mine_trigger", self.mine_trigger),
                ("puddle_interval", self.puddle_interval),
                ("catch_radius", self.catch_radius),
                ("bat_percent", self.bat_percent),
                ("bat_speed", self.bat_speed),
                ("barrel_degrees", self.barrel_degrees),
                ("arc_reach_per_pierce", self.arc_reach_per_pierce),
            ],
        )
    }
}

impl Rarities {
    /// Rarities from common to legendary, with their weights.
    pub const fn weights(&self) -> [(Rarity, u32); 3] {
        [
            (Rarity::Common, self.common),
            (Rarity::Rare, self.rare),
            (Rarity::Legendary, self.legendary),
        ]
    }

    pub(crate) fn validate(&self) -> Result<(), DataError> {
        if self.weights().iter().any(|(_, weight)| *weight == 0) {
            return Err(invalid("upgrades.toml", "every rarity must turn up"));
        }
        Ok(())
    }
}

impl Rarity {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Rare => "rare",
            Self::Legendary => "legendary",
        }
    }
}

impl Combo {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        positive(
            "upgrades.toml",
            &[
                ("haste_seconds", self.haste_seconds),
                ("frenzy_seconds", self.frenzy_seconds),
                ("frenzy_percent", self.frenzy_percent),
                ("kill_blast_radius", self.kill_blast_radius),
                ("kill_blast_damage", self.kill_blast_damage),
                ("fire_spread_radius", self.fire_spread_radius),
                ("dash_puddle_radius", self.dash_puddle_radius),
                ("dash_puddle_seconds", self.dash_puddle_seconds),
                ("hurt_blast_radius", self.hurt_blast_radius),
                ("hurt_blast_push", self.hurt_blast_push),
                ("hurt_blast_cooldown", self.hurt_blast_cooldown),
                ("refusal_health_percent", self.refusal_health_percent),
                ("refusal_seconds", self.refusal_seconds),
                ("refusal_radius", self.refusal_radius),
                ("refusal_damage", self.refusal_damage),
            ],
        )
    }
}

impl Gadget {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        let file = "gadgets.toml";
        positive(
            file,
            &[
                ("cooldown", self.cooldown),
                ("seconds", self.seconds),
                ("throw_speed", self.throw_speed),
            ],
        )?;
        not_negative(
            file,
            &[
                ("throw_range", self.throw_range),
                ("lure_radius", self.lure_radius),
                ("wall_length", self.wall_length),
                ("radius", self.radius),
                ("damage", self.damage),
                ("knockback", self.knockback),
                ("stun_seconds", self.stun_seconds),
                ("heal", self.heal),
            ],
        )?;
        if let Some(drive) = &self.drive {
            positive(
                file,
                &[
                    ("drive.speed", drive.speed),
                    ("drive.radius", drive.radius),
                    ("drive.damage", drive.damage),
                    ("drive.distance", drive.distance),
                ],
            )?;
        }
        let touches =
            self.radius > 0.0 && (self.damage > 0.0 || self.stun_seconds > 0.0 || self.heal > 0.0);
        if self.id.is_empty() || !(touches || self.wall_length > 0.0 || self.drive.is_some()) {
            return Err(invalid(file, format!("{:?} does nothing", self.id)));
        }
        Ok(())
    }
}

impl Balance {
    /// Every amount of an upgrade, by the name that texts use as a placeholder, together with what is
    /// the same for all upgrades of its kind.
    pub fn upgrade_numbers(&self, upgrade: &Upgrade) -> Vec<(&'static str, f32)> {
        let shared = [
            (
                "critical_times",
                self.upgrades.critical_percent / 100.0,
                upgrade.critical_chance > 0,
            ),
            (
                "chain_jumps",
                self.mechanics.chain_jumps.into(),
                upgrade.chain_percent > 0,
            ),
            (
                "frenzy_seconds",
                self.upgrades.combo.frenzy_seconds,
                upgrade.frenzy_kills > 0,
            ),
        ];
        let shared = shared.into_iter().filter(|(.., matters)| *matters);
        let mut numbers = upgrade.numbers();
        numbers.extend(shared.map(|(name, amount, _)| (name, amount)));
        numbers
    }
}
