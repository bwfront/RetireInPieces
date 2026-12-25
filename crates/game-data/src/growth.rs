//! How players get stronger during a run: levels and super versions of weapons, pension points, and
//! the cards of a team level.

use serde::Deserialize;

use crate::arsenal::Rarity;
use crate::gear::Weapon;
use crate::model::{Balance, DataError, invalid, not_negative, positive};

/// Where a weapon fires on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aim {
    #[default]
    Closest,
    /// Where most enemies stand close to each other.
    Crowd,
    Strongest,
    Random,
    /// All projectiles spread evenly around the pensioner.
    Around,
    /// Away from where the pensioner walks.
    Behind,
}

/// What a weapon gains. Percentages of all levels add up.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Boost {
    pub pellets: u8,
    pub pierce: u8,
    pub bounces: u8,
    pub chain: u8,
    pub split: u8,
    pub damage_percent: f32,
    pub fire_rate_percent: f32,
    /// Bigger projectiles, explosions, puddles, and swings.
    pub size_percent: f32,
    pub range_percent: f32,
    /// Everything that sticks or stays lasts longer.
    pub duration_percent: f32,
    pub homing_degrees: f32,
    pub arc_degrees: f32,
}

/// The super version of a weapon on its highest level.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evolution {
    /// ID of the upgrade the owner has to carry.
    pub needs: String,
    /// Where it aims from now on, if that changes.
    pub aim: Option<Aim>,
    #[serde(default)]
    pub returns: bool,
    #[serde(default)]
    pub through_walls: bool,
    #[serde(default)]
    pub boost: Boost,
}

/// Points, levels, and cards. Rarer cards are in `upgrades.toml`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    /// Weapons and kinds of upgrades one player can carry.
    pub most_weapons: usize,
    pub most_upgrades: usize,
    pub points: Points,
    pub level: LevelCurve,
    pub cards: Cards,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Points {
    /// From how far away points fly to someone, and how fast.
    pub pickup_radius: f32,
    pub fly_speed: f32,
    /// Points closer to each other than this become one.
    pub merge_radius: f32,
    /// With this many on the ground, the most distant one moves to where the next one drops.
    pub most: usize,
    /// Seconds until an enemy leaves the next magnet behind, which collects everything.
    pub magnet_seconds: f32,
    /// The same for medicine.
    pub pills_seconds: f32,
}

/// Points for the next level.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelCurve {
    pub first: f32,
    /// How many more every level needs, and how many percent more on top.
    pub more: f32,
    pub growth_percent: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cards {
    pub count: usize,
    /// How often a kind of card turns up, compared to the others.
    pub weapon_level: u32,
    pub weapon: u32,
    pub upgrade: u32,
    /// Upgrades the player already has, or that a super weapon needs, turn up this much more often.
    pub wanted_percent: u32,
    /// As long as someone has fewer weapons than this, one card is a new one.
    pub weapons_wanted: usize,
    /// How often everyone may swap their cards in a run.
    pub rerolls: u8,
    /// Seconds before a card can be picked, and until the game picks for a team.
    pub read_seconds: f32,
    pub pick_seconds: f32,
    /// Nobody can hurt the players for so long afterwards.
    pub protection_seconds: f32,
    /// When nothing else is left.
    pub heal: f32,
    pub bottles: u32,
}

impl Boost {
    #[must_use]
    pub fn and(&self, other: &Self) -> Self {
        Self {
            pellets: self.pellets.saturating_add(other.pellets),
            pierce: self.pierce.saturating_add(other.pierce),
            bounces: self.bounces.saturating_add(other.bounces),
            chain: self.chain.saturating_add(other.chain),
            split: self.split.saturating_add(other.split),
            damage_percent: self.damage_percent + other.damage_percent,
            fire_rate_percent: self.fire_rate_percent + other.fire_rate_percent,
            size_percent: self.size_percent + other.size_percent,
            range_percent: self.range_percent + other.range_percent,
            duration_percent: self.duration_percent + other.duration_percent,
            homing_degrees: self.homing_degrees + other.homing_degrees,
            arc_degrees: self.arc_degrees + other.arc_degrees,
        }
    }

    /// Everything that changes, by the name that texts use. They have keys like `boost.pellets`.
    pub fn numbers(&self) -> Vec<(&'static str, f32)> {
        let all: [(&'static str, f32); 12] = [
            ("pellets", self.pellets.into()),
            ("damage_percent", self.damage_percent),
            ("fire_rate_percent", self.fire_rate_percent),
            ("size_percent", self.size_percent),
            ("range_percent", self.range_percent),
            ("pierce", self.pierce.into()),
            ("bounces", self.bounces.into()),
            ("chain", self.chain.into()),
            ("split", self.split.into()),
            ("duration_percent", self.duration_percent),
            ("homing_degrees", self.homing_degrees),
            ("arc_degrees", self.arc_degrees),
        ];
        let changes = all.into_iter().filter(|(_, amount)| *amount != 0.0);
        changes.collect()
    }

    fn validate(&self, weapon: &str) -> Result<(), DataError> {
        let numbers = self.numbers();
        not_negative("weapons.toml", &numbers)?;
        if numbers.is_empty() {
            let problem = format!("{weapon}: a level changes nothing");
            return Err(invalid("weapons.toml", problem));
        }
        Ok(())
    }
}

impl Weapon {
    /// The highest level it can reach without becoming something else.
    pub fn highest_level(&self) -> u8 {
        u8::try_from(self.levels.len() + 1).unwrap_or(u8::MAX)
    }

    /// Everything the levels up to this one bring together. The first one brings nothing.
    pub fn boost(&self, level: u8) -> Boost {
        let levels = self.levels.iter().take(level.saturating_sub(1).into());
        levels.fold(Boost::default(), |all, level| all.and(level))
    }
}

impl Balance {
    pub(crate) fn validate_growth(&self) -> Result<(), DataError> {
        let file = "growth.toml";
        let Growth {
            most_weapons,
            most_upgrades,
            points,
            level,
            cards,
        } = &self.growth;
        positive(
            file,
            &[
                ("points.pickup_radius", points.pickup_radius),
                ("points.fly_speed", points.fly_speed),
                ("points.merge_radius", points.merge_radius),
                ("points.magnet_seconds", points.magnet_seconds),
                ("points.pills_seconds", points.pills_seconds),
                ("level.first", level.first),
                ("cards.pick_seconds", cards.pick_seconds),
                ("cards.heal", cards.heal),
            ],
        )?;
        not_negative(
            file,
            &[
                ("level.more", level.more),
                ("level.growth_percent", level.growth_percent),
                ("cards.read_seconds", cards.read_seconds),
                ("cards.protection_seconds", cards.protection_seconds),
            ],
        )?;
        let kinds = [cards.weapon_level, cards.weapon, cards.upgrade];
        let counts = [*most_weapons, *most_upgrades, points.most, cards.count];
        if kinds.contains(&0) || counts.contains(&0) {
            return Err(invalid(file, "every kind of card must turn up"));
        }
        for weapon in &self.weapons {
            let id = &weapon.id;
            weapon
                .levels
                .iter()
                .try_for_each(|boost| boost.validate(id))?;
            let Some(evolution) = &weapon.evolution else {
                continue;
            };
            evolution.boost.validate(id)?;
            let mut upgrades = self.upgrades.list.iter();
            if !upgrades.any(|upgrade| upgrade.id == evolution.needs) {
                let problem = format!("{id} needs an unknown upgrade {}", evolution.needs);
                return Err(invalid("weapons.toml", problem));
            }
        }
        Ok(())
    }

    /// How rare a card for this weapon is, for its color.
    pub fn weapon_rarity(&self, index: usize) -> Rarity {
        match self.weapons.get(index).map_or(0, |weapon| weapon.price) {
            0 => Rarity::Common,
            1..300 => Rarity::Rare,
            _ => Rarity::Legendary,
        }
    }
}
