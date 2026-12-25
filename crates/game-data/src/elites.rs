//! Enemies that are something special.

use serde::Deserialize;

use crate::model::{DataError, invalid, not_negative, positive, unique};

/// Which enemies are something special, and what they leave behind.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elites {
    /// Chance of every enemy.
    pub percent: f32,
    pub from_minute: f32,
    /// Pension points, compared to an ordinary one.
    pub worth_percent: f32,
    /// Deposit bottles in the bag it drops.
    pub bottles: u32,
    #[serde(rename = "elite")]
    pub list: Vec<Elite>,
}

/// What makes an enemy special. 100 is twice as much and -100 is half as much.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Elite {
    pub id: String,
    pub weight: u32,
    pub size_percent: f32,
    pub health_percent: f32,
    pub speed_percent: f32,
    pub damage_percent: f32,
    /// How much less damage it takes, from all sides.
    pub armor_percent: f32,
    /// How many smaller ones it leaves behind, and their share of its ordinary health.
    pub heirs: u8,
    pub heir_health_percent: f32,
    /// It blows up this long after its death.
    pub blast_seconds: f32,
    pub blast_radius: f32,
    pub blast_damage: f32,
}

impl Elites {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        let file = "elites.toml";
        positive(file, &[("worth_percent", self.worth_percent)])?;
        not_negative(
            file,
            &[("percent", self.percent), ("from_minute", self.from_minute)],
        )?;
        unique(file, self.list.iter().map(|elite| elite.id.as_str()))?;
        if self.list.iter().all(|elite| elite.weight == 0) {
            return Err(invalid(file, "there must be an elite with a weight"));
        }
        self.list.iter().try_for_each(|elite| {
            let wrong = |problem: &str| Err(invalid(file, format!("{} {problem}", elite.id)));
            let percentages = [
                elite.size_percent,
                elite.health_percent,
                elite.speed_percent,
                elite.damage_percent,
            ];
            if percentages.iter().any(|value| !value.is_finite()) {
                return wrong("has a percentage that is not a real number");
            }
            if !(0.0..100.0).contains(&elite.armor_percent) {
                return wrong("needs an armor_percent from 0 to below 100");
            }
            if elite.heirs > 0 && elite.heir_health_percent <= 0.0 {
                return wrong("needs a heir_health_percent");
            }
            if elite.blast_seconds > 0.0 && elite.blast_radius.min(elite.blast_damage) <= 0.0 {
                return wrong("needs a blast_radius and blast_damage");
            }
            Ok(())
        })
    }
}
