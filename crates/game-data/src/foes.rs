//! Enemies, and what sends them.

use serde::Deserialize;

use crate::model::{DataError, invalid, positive};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    pub id: String,
    pub health: f32,
    pub radius: f32,
    pub speed: f32,
    pub acceleration: f32,
    /// Chance to explode when it dies.
    pub blast_percent: u8,
    pub blast_radius: f32,
    pub blast_damage: f32,
    pub attack: Attack,
    /// Pension points it leaves behind.
    #[serde(default = "one")]
    pub worth: u32,
}

const fn one() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Attack {
    /// Drives into people and bounces off.
    Ram {
        damage: f32,
        cooldown: f32,
        recoil: f32,
    },
    /// Keeps its distance and throws things.
    Throw {
        damage: f32,
        cooldown: f32,
        range: f32,
        speed: f32,
        radius: f32,
    },
    /// Pushes people away.
    Blow {
        damage: f32,
        cooldown: f32,
        range: f32,
        push: f32,
    },
}

impl Attack {
    pub const fn damage_mut(&mut self) -> &mut f32 {
        match self {
            Self::Ram { damage, .. } | Self::Throw { damage, .. } | Self::Blow { damage, .. } => {
                damage
            }
        }
    }
}

/// Decides when and where enemies appear.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Director {
    pub max_alive: usize,
    pub first_delay: f32,
    pub interval: f32,
    pub group_size: u32,
    pub rate: f32,
    pub growth_percent_per_minute: f32,
    pub extra_percent_per_player: f32,
    pub alarm_percent: f32,
    pub spawn_near: f32,
    pub spawn_far: f32,
    pub spawn_arc_degrees: f32,
    pub give_up_distance: f32,
    pub guards: f32,
    pub guard_distance: f32,
    pub guard_spread: f32,
    #[serde(rename = "entry")]
    pub entries: Vec<Entry>,
}

/// An enemy that may appear from some minute on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub enemy: String,
    pub weight: u32,
    pub from_minute: f32,
}

/// The pigeon's visits.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Droppings {
    pub first_visit: f32,
    pub visit_every: f32,
    pub visit_seconds: f32,
    pub interval: f32,
    pub warning_seconds: f32,
    pub radius: f32,
    pub damage: f32,
}

impl Enemy {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        let file = "enemies.toml";
        positive(
            file,
            &[
                ("health", self.health),
                ("radius", self.radius),
                ("speed", self.speed),
                ("acceleration", self.acceleration),
                ("blast_radius", self.blast_radius),
                ("blast_damage", self.blast_damage),
            ],
        )?;
        match &self.attack {
            Attack::Ram {
                damage,
                cooldown,
                recoil,
            } => positive(
                file,
                &[
                    ("damage", *damage),
                    ("cooldown", *cooldown),
                    ("recoil", *recoil),
                ],
            ),
            Attack::Throw {
                damage,
                cooldown,
                range,
                speed,
                radius,
            } => positive(
                file,
                &[
                    ("damage", *damage),
                    ("cooldown", *cooldown),
                    ("range", *range),
                    ("speed", *speed),
                    ("radius", *radius),
                ],
            ),
            Attack::Blow {
                damage,
                cooldown,
                range,
                push,
            } => positive(
                file,
                &[
                    ("damage", *damage),
                    ("cooldown", *cooldown),
                    ("range", *range),
                    ("push", *push),
                ],
            ),
        }?;
        if self.blast_percent > 100 {
            return Err(invalid(
                file,
                format!("{}: blast_percent is above 100", self.id),
            ));
        }
        Ok(())
    }
}

impl Director {
    pub(crate) fn validate(&self, enemies: &[Enemy]) -> Result<(), DataError> {
        let file = "director.toml";
        positive(
            file,
            &[
                ("first_delay", self.first_delay),
                ("interval", self.interval),
                ("rate", self.rate),
                ("alarm_percent", self.alarm_percent),
                ("spawn_near", self.spawn_near),
                ("spawn_arc_degrees", self.spawn_arc_degrees),
                ("guard_distance", self.guard_distance),
                ("guard_spread", self.guard_spread),
            ],
        )?;
        if !(self.spawn_near < self.spawn_far && self.spawn_far < self.give_up_distance) {
            return Err(invalid(
                file,
                "spawn_near < spawn_far < give_up_distance must hold",
            ));
        }
        for entry in &self.entries {
            if !enemies.iter().any(|enemy| enemy.id == entry.enemy) {
                return Err(invalid(file, format!("unknown enemy {}", entry.enemy)));
            }
        }
        let ready = |entry: &Entry| entry.weight > 0 && entry.from_minute <= 0.0;
        if self.max_alive == 0 || self.group_size == 0 || !self.entries.iter().any(ready) {
            return Err(invalid(
                file,
                "groups must not be empty, and some enemy must be allowed from minute 0",
            ));
        }
        Ok(())
    }
}

impl Droppings {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        positive(
            "droppings.toml",
            &[
                ("first_visit", self.first_visit),
                ("visit_every", self.visit_every),
                ("visit_seconds", self.visit_seconds),
                ("interval", self.interval),
                ("warning_seconds", self.warning_seconds),
                ("radius", self.radius),
                ("damage", self.damage),
            ],
        )
    }
}
