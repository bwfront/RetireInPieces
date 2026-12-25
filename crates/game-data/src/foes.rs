//! Enemies, and what sends them.

use serde::Deserialize;

use crate::model::{DataError, invalid, not_negative, positive};
use crate::packs::{Squad, Tide};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    pub id: String,
    pub health: f32,
    pub radius: f32,
    pub speed: f32,
    pub acceleration: f32,
    /// How many points the director pays for one.
    pub threat: f32,
    /// Moves above buildings and over the heads of the others.
    #[serde(default)]
    pub flies: bool,
    /// How fast it can turn, in degrees per second. Slow ones can be outflanked.
    #[serde(default = "nimble")]
    pub turn_degrees: f32,
    pub armor: Option<Armor>,
    pub weave: Option<Weave>,
    pub aura: Option<Aura>,
    /// Chance to explode when it dies.
    pub blast_percent: u8,
    pub blast_radius: f32,
    pub blast_damage: f32,
    pub attack: Attack,
}

const fn nimble() -> f32 {
    720.0
}

/// Stops shots from the front. Explosions do not care.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armor {
    /// The whole angle it covers.
    pub arc_degrees: f32,
    /// How much less damage gets through.
    pub percent: f32,
}

/// Runs in a zigzag.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weave {
    /// The largest angle to the straight way.
    pub degrees: f32,
    /// From one side to the other and back.
    pub seconds: f32,
}

/// Helps the others around it, but never itself.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aura {
    pub radius: f32,
    #[serde(default)]
    pub speed_percent: f32,
    /// Health per second.
    #[serde(default)]
    pub heal: f32,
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
        /// Seconds to raise the arm.
        windup: f32,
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
    /// Takes aim, then rushes ahead in a straight line. Walls stop it the hard way.
    Charge {
        damage: f32,
        cooldown: f32,
        range: f32,
        windup: f32,
        speed: f32,
        seconds: f32,
        push: f32,
        /// How long it stands around afterwards when it hits a wall.
        dazed_seconds: f32,
        /// How much more damage it takes meanwhile.
        dazed_percent: f32,
    },
    /// Sends something to a marked place. It explodes there, now or as soon as someone comes close.
    Lob {
        damage: f32,
        cooldown: f32,
        range: f32,
        windup: f32,
        flight: f32,
        radius: f32,
        /// How long it lies there and waits. 0 explodes right away.
        lies_seconds: f32,
        /// Between the beep and the explosion.
        fuse_seconds: f32,
        /// What it looks like: a model.
        cargo: String,
    },
    /// Does nothing itself and stays behind the others.
    Support { range: f32 },
}

impl Attack {
    pub const fn damage(&self) -> f32 {
        match self {
            Self::Ram { damage, .. }
            | Self::Throw { damage, .. }
            | Self::Blow { damage, .. }
            | Self::Charge { damage, .. }
            | Self::Lob { damage, .. } => *damage,
            Self::Support { .. } => 0.0,
        }
    }

    pub fn scale_damage(&mut self, factor: f32) {
        match self {
            Self::Ram { damage, .. }
            | Self::Throw { damage, .. }
            | Self::Blow { damage, .. }
            | Self::Charge { damage, .. }
            | Self::Lob { damage, .. } => *damage *= factor,
            Self::Support { .. } => {}
        }
    }

    /// Seconds between the first sign and the attack.
    pub const fn windup(&self) -> f32 {
        match self {
            Self::Throw { windup, .. } | Self::Charge { windup, .. } | Self::Lob { windup, .. } => {
                *windup
            }
            Self::Ram { .. } | Self::Blow { .. } | Self::Support { .. } => 0.0,
        }
    }

    fn validate(&self) -> Result<(), DataError> {
        let file = "enemies.toml";
        positive(file, &self.numbers())?;
        not_negative(file, &self.extras())
    }

    /// What must be greater than 0.
    fn numbers(&self) -> Vec<(&'static str, f32)> {
        let (damage, cooldown) = match self {
            Self::Ram {
                damage, cooldown, ..
            }
            | Self::Throw {
                damage, cooldown, ..
            }
            | Self::Blow {
                damage, cooldown, ..
            }
            | Self::Charge {
                damage, cooldown, ..
            }
            | Self::Lob {
                damage, cooldown, ..
            } => (*damage, *cooldown),
            Self::Support { range } => return vec![("range", *range)],
        };
        let mut numbers = vec![("damage", damage), ("cooldown", cooldown)];
        numbers.extend(match self {
            Self::Ram { recoil, .. } => vec![("recoil", *recoil)],
            Self::Throw {
                range,
                windup,
                speed,
                radius,
                ..
            } => vec![
                ("range", *range),
                ("windup", *windup),
                ("speed", *speed),
                ("radius", *radius),
            ],
            Self::Blow { range, push, .. } => vec![("range", *range), ("push", *push)],
            Self::Charge {
                range,
                windup,
                speed,
                seconds,
                ..
            } => vec![
                ("range", *range),
                ("windup", *windup),
                ("speed", *speed),
                ("seconds", *seconds),
            ],
            Self::Lob {
                range,
                windup,
                flight,
                radius,
                ..
            } => vec![
                ("range", *range),
                ("windup", *windup),
                ("flight", *flight),
                ("radius", *radius),
            ],
            Self::Support { .. } => Vec::new(),
        });
        numbers
    }

    /// What may also be 0.
    fn extras(&self) -> Vec<(&'static str, f32)> {
        match self {
            Self::Charge {
                push,
                dazed_seconds,
                dazed_percent,
                ..
            } => vec![
                ("push", *push),
                ("dazed_seconds", *dazed_seconds),
                ("dazed_percent", *dazed_percent),
            ],
            Self::Lob {
                lies_seconds,
                fuse_seconds,
                ..
            } => vec![
                ("lies_seconds", *lies_seconds),
                ("fuse_seconds", *fuse_seconds),
            ],
            Self::Ram { .. } | Self::Throw { .. } | Self::Blow { .. } | Self::Support { .. } => {
                Vec::new()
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
    pub rate: f32,
    pub growth_percent_per_minute: f32,
    pub extra_percent_per_player: f32,
    pub alarm_percent: f32,
    pub spawn_near: f32,
    pub spawn_far: f32,
    pub spawn_arc_degrees: f32,
    pub give_up_distance: f32,
    /// Points for the guards of every place, and how late into a trip their kinds may come.
    pub guards: f32,
    pub guard_minute: f32,
    pub guard_distance: f32,
    pub guard_spread: f32,
    pub tide: Tide,
    #[serde(rename = "squad")]
    pub squads: Vec<Squad>,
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
                ("threat", self.threat),
                ("turn_degrees", self.turn_degrees),
                ("blast_radius", self.blast_radius),
                ("blast_damage", self.blast_damage),
            ],
        )?;
        self.attack.validate()?;
        self.validate_extras()?;
        if self.blast_percent > 100 {
            return Err(invalid(
                file,
                format!("{}: blast_percent is above 100", self.id),
            ));
        }
        Ok(())
    }

    /// Armor, zigzag, and help for others.
    fn validate_extras(&self) -> Result<(), DataError> {
        let file = "enemies.toml";
        if let Some(armor) = self.armor
            && !((0.0..=360.0).contains(&armor.arc_degrees)
                && (0.0..=100.0).contains(&armor.percent))
        {
            return Err(invalid(file, format!("{}: impossible armor", self.id)));
        }
        if let Some(weave) = self.weave {
            positive(
                file,
                &[("degrees", weave.degrees), ("seconds", weave.seconds)],
            )?;
        }
        if let Some(aura) = self.aura {
            positive(file, &[("aura.radius", aura.radius)])?;
            not_negative(
                file,
                &[("speed_percent", aura.speed_percent), ("heal", aura.heal)],
            )?;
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
        self.tide.validate()?;
        self.squads
            .iter()
            .try_for_each(|squad| squad.validate(enemies))?;
        let ready = |squad: &Squad| squad.weight > 0 && squad.from_minute <= 0.0;
        if self.max_alive == 0 || !self.squads.iter().any(ready) {
            return Err(invalid(file, "some squad must be allowed from the start"));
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
