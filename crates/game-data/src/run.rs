//! What a run consists of: trips, their conditions and rewards, and the care levels.

use serde::Deserialize;

use crate::foes::Enemy;
use crate::model::{DataError, invalid, unique};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunPlan {
    pub missions: u32,
    pub options: usize,
    pub lost_percent: u32,
    pub condition_percent: u8,
    /// Stronger enemies come this much earlier with every trip.
    pub head_start_per_trip: f32,
    pub fresh_reserves: u32,
    pub fresh_reserves_per_extra_player: u32,
    /// Care levels that are open from the start.
    pub open_levels: usize,
    /// From easy to hard. The team picks one for every trip.
    #[serde(rename = "care_level")]
    pub care_levels: Vec<Twist>,
    #[serde(rename = "condition")]
    pub conditions: Vec<Twist>,
    #[serde(rename = "reward")]
    pub rewards: Vec<Reward>,
}

/// Something that makes a trip different. 100 is twice as much and -100 is half as much.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Twist {
    pub id: String,
    pub enemies_percent: f32,
    pub health_percent: f32,
    pub damage_percent: f32,
    pub speed_percent: f32,
    /// How often something happens.
    pub episodes_percent: f32,
    /// How often enemies are something special.
    pub elites_percent: f32,
    pub droppings_percent: f32,
    /// Stronger enemies come this much earlier.
    pub head_start_minutes: f32,
    /// This enemy comes far more often.
    pub crowd: Option<String>,
    pub bottles_percent: u32,
    /// More choices of upgrades at the start of the next trip, once the job is done.
    pub offers: u32,
}

/// What a finished job brings.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Reward {
    pub id: String,
    /// Choices of upgrades at the start of the next trip.
    pub offers: u32,
    /// Choices of weapons at the start of the next trip.
    pub weapon_offers: u32,
    pub reserves: u32,
    pub bottles_percent: u32,
}

impl Twist {
    fn validate(&self, enemies: &[Enemy]) -> Result<(), DataError> {
        let file = "run.toml";
        let percentages = [
            self.enemies_percent,
            self.health_percent,
            self.damage_percent,
            self.speed_percent,
            self.episodes_percent,
            self.elites_percent,
            self.droppings_percent,
        ];
        if percentages.iter().any(|value| !value.is_finite()) {
            return Err(invalid(file, "percentages must be real numbers"));
        }
        if let Some(crowd) = &self.crowd
            && !enemies.iter().any(|enemy| enemy.id == *crowd)
        {
            return Err(invalid(file, format!("unknown enemy {crowd}")));
        }
        Ok(())
    }
}

impl RunPlan {
    pub(crate) fn validate(&self, enemies: &[Enemy]) -> Result<(), DataError> {
        let file = "run.toml";
        if self.missions == 0 || self.options == 0 {
            return Err(invalid(file, "a run needs missions and options"));
        }
        if self.care_levels.is_empty() || self.rewards.is_empty() {
            return Err(invalid(file, "care levels and rewards must not be empty"));
        }
        if self.lost_percent > 100 {
            return Err(invalid(file, "lost_percent must be between 0 and 100"));
        }
        if !(1..=self.care_levels.len()).contains(&self.open_levels) {
            return Err(invalid(
                file,
                "open_levels must be the number of a care level",
            ));
        }
        unique(file, self.care_levels.iter().map(|item| item.id.as_str()))?;
        unique(file, self.conditions.iter().map(|item| item.id.as_str()))?;
        unique(file, self.rewards.iter().map(|item| item.id.as_str()))?;
        self.care_levels
            .iter()
            .chain(&self.conditions)
            .try_for_each(|twist| twist.validate(enemies))
    }
}
