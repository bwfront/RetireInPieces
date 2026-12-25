//! The task, the way out, and what can be found on the way.

use serde::Deserialize;

use crate::model::{DataError, invalid, not_negative, positive};
use crate::town::{SpotKind, TownPlan};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    pub reserves: u32,
    pub reserves_per_extra_player: u32,
    pub use_radius: f32,
    pub pickup_radius: f32,
    pub kills_per_drop: f32,
    /// How much more the next upgrade of a trip costs.
    pub drop_growth_percent: f32,
    pub bus: Bus,
    pub loot: Loot,
}

/// The reason for a trip: a number of sites that must be dealt with.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub id: String,
    /// The ID of the structure that marks a site.
    pub structure: String,
    pub sites: u8,
    pub use_seconds: f32,
    /// Someone has to wait this long next to it. 0 for no waiting.
    #[serde(default)]
    pub stay_seconds: f32,
    #[serde(default)]
    pub stay_radius: f32,
    /// It blows up after this time. 0 for no explosion.
    #[serde(default)]
    pub fuse_seconds: f32,
    #[serde(default)]
    pub blast_radius: f32,
    #[serde(default)]
    pub blast_damage: f32,
    /// What the presentation shows after the explosion.
    pub ruin: Option<String>,
    /// Euros on top of the saved pensions.
    pub reward: u64,
    /// Deposit bottles for the pensioners.
    pub bottles: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bus {
    pub call_seconds: f32,
    pub arrive_seconds: f32,
    pub wait_seconds: f32,
    pub board_radius: f32,
    pub board_seconds: f32,
    pub half_width: f32,
    pub half_length: f32,
    pub lane: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
    pub open_seconds: f32,
    pub read_seconds: f32,
    pub heal: f32,
    pub recruits: u32,
    pub weapon_percent: u8,
    pub gadget_percent: u8,
    pub pills_percent: f32,
    pub pills_heal: f32,
}

impl Mission {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        positive(
            "mission.toml",
            &[
                ("use_radius", self.use_radius),
                ("pickup_radius", self.pickup_radius),
                ("kills_per_drop", self.kills_per_drop),
                ("drop_growth_percent", self.drop_growth_percent),
                ("bus.call_seconds", self.bus.call_seconds),
                ("bus.arrive_seconds", self.bus.arrive_seconds),
                ("bus.wait_seconds", self.bus.wait_seconds),
                ("bus.board_radius", self.bus.board_radius),
                ("bus.board_seconds", self.bus.board_seconds),
                ("bus.half_width", self.bus.half_width),
                ("bus.half_length", self.bus.half_length),
                ("loot.open_seconds", self.loot.open_seconds),
                ("loot.heal", self.loot.heal),
                ("loot.read_seconds", self.loot.read_seconds),
                ("loot.pills_percent", self.loot.pills_percent),
                ("loot.pills_heal", self.loot.pills_heal),
            ],
        )
    }
}

impl Objective {
    pub(crate) fn validate(&self, town: &TownPlan) -> Result<(), DataError> {
        let file = "objectives.toml";
        positive(file, &[("use_seconds", self.use_seconds)])?;
        not_negative(
            file,
            &[
                ("stay_seconds", self.stay_seconds),
                ("fuse_seconds", self.fuse_seconds),
            ],
        )?;
        let wrong = |problem: &str| Err(invalid(file, format!("{} {problem}", self.id)));
        if self.stay_seconds > 0.0 && self.stay_radius <= 0.0 {
            return wrong("needs a stay_radius");
        }
        if self.fuse_seconds > 0.0 && self.blast_radius.min(self.blast_damage) <= 0.0 {
            return wrong("needs a blast_radius and blast_damage");
        }
        if self.sites == 0 {
            return wrong("has no sites");
        }
        let marks = |item: &crate::Structure| {
            item.id == self.structure && item.spot == Some(SpotKind::Target)
        };
        if !town.structures.iter().any(marks) {
            return wrong("has no structure with the spot \"target\"");
        }
        Ok(())
    }
}
