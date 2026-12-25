//! Groups in which enemies come, the tide of a trip, and the stronger ones among them.

use serde::Deserialize;

use crate::foes::Enemy;
use crate::model::{DataError, invalid, not_negative, positive, unique};

/// Enemies that arrive together.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Squad {
    pub weight: u32,
    /// How late into a trip it may come. Care levels and earlier trips bring it forward.
    pub from_minute: f32,
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub enemy: String,
    pub count: u8,
}

/// Quiet moments and waves take turns.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tide {
    pub calm_seconds: f32,
    /// Of the average rate.
    pub calm_percent: f32,
    pub wave_seconds: f32,
    pub wave_percent: f32,
}

/// Which enemies are something special, and what they leave behind.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elites {
    /// Chance of every enemy.
    pub percent: f32,
    pub from_minute: f32,
    /// How many points one costs, compared to an ordinary one.
    pub threat_percent: f32,
    /// Deposit bottles in the bag it drops.
    pub bottles: u32,
    /// It counts as this many kills on the way to the next upgrade.
    pub kills: f32,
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

impl Squad {
    pub fn includes(&self, enemy: &str) -> bool {
        self.members.iter().any(|member| member.enemy == enemy)
    }

    pub(crate) fn validate(&self, enemies: &[Enemy]) -> Result<(), DataError> {
        let file = "director.toml";
        if self.members.is_empty() || self.members.iter().any(|member| member.count == 0) {
            return Err(invalid(file, "a squad needs members"));
        }
        let unknown = |member: &&Member| !enemies.iter().any(|enemy| enemy.id == member.enemy);
        if let Some(member) = self.members.iter().find(unknown) {
            return Err(invalid(file, format!("unknown enemy {}", member.enemy)));
        }
        Ok(())
    }
}

impl Tide {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        positive(
            "director.toml",
            &[
                ("calm_seconds", self.calm_seconds),
                ("calm_percent", self.calm_percent),
                ("wave_seconds", self.wave_seconds),
                ("wave_percent", self.wave_percent),
            ],
        )
    }
}

impl Elites {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        let file = "elites.toml";
        positive(
            file,
            &[
                ("threat_percent", self.threat_percent),
                ("kills", self.kills),
            ],
        )?;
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
