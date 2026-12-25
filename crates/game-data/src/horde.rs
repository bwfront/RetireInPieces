//! The timeline of a run: how many enemies come when, which kinds, and what happens in between.

use serde::Deserialize;

use crate::foes::Enemy;
use crate::model::{DataError, invalid, not_negative, positive, unique};

const FILE: &str = "horde.toml";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Horde {
    /// Until the finale.
    pub minutes: f32,
    pub first_delay: f32,
    /// Seconds between two looks at how many are missing.
    pub interval: f32,
    /// Never more than this at once, whatever anything else says.
    pub most_alive: usize,
    /// So many take aim or charge at the same time.
    pub most_attacks: usize,
    pub extra_percent_per_player: f32,
    pub clump_spread: f32,
    /// Whoever is farther away from everyone starts again at the edge of the picture.
    pub straggler_distance: f32,
    pub view: View,
    pub breather: Breather,
    pub calendar: Calendar,
    pub giant: Giant,
    pub finale: Finale,
    #[serde(rename = "stage")]
    pub stages: Vec<Stage>,
    #[serde(rename = "flow")]
    pub flows: Vec<Flow>,
    #[serde(rename = "episode")]
    pub episodes: Vec<Episode>,
}

/// What a player sees of the ground, relative to the pensioner. Enemies appear beyond it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub ahead: f32,
    pub behind: f32,
    /// Half the width at the height of the pensioner, and how much wider it gets per meter ahead.
    pub side: f32,
    pub lean: f32,
    /// They appear up to this far beyond the edge.
    pub depth: f32,
}

/// Short moments in which hardly anyone new comes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breather {
    pub every_seconds: f32,
    pub seconds: f32,
    /// Of the usual stream.
    pub percent: f32,
}

/// When episodes begin.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    pub first_minute: f32,
    pub every_seconds: f32,
    /// Every so many episodes, one with a giant.
    pub giant_every: u32,
}

/// What makes a giant out of an ordinary enemy, and what is in the chest it leaves behind.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Giant {
    pub radius: f32,
    /// Its health does not depend on its kind.
    pub health: f32,
    pub damage_percent: f32,
    pub worth: u32,
    pub heal: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finale {
    pub enemy: String,
    pub health: f32,
    pub size_percent: f32,
    pub damage_percent: f32,
    pub speed_percent: f32,
    /// The usual stream during the finale.
    pub crowd_percent: f32,
    /// Below each of these shares of its health, it calls a wave.
    pub calls: Vec<f32>,
    pub wave: Wave,
}

/// How it is at a certain minute. In between, everything changes evenly.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub minute: f32,
    /// So many are there at once.
    pub crowd: f32,
    /// So many come at most.
    pub per_second: f32,
    /// How much more health and damage enemies have.
    pub health_percent: f32,
    pub damage_percent: f32,
    /// The size of waves.
    pub wave_percent: f32,
}

/// One kind of enemy in the stream.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub enemy: String,
    pub weight: f32,
    pub from_minute: f32,
    /// So many come together.
    pub clump: u8,
    /// Kinds that shoot, push, or help would be too much in masses.
    pub most: Option<usize>,
}

/// From where a wave comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// In clumps from everywhere.
    Around,
    /// A wide front that crosses the picture.
    Wall,
    /// Everybody through the same door.
    Stream,
    /// A circle that closes in.
    Ring,
    /// One behind the other, straight through the middle.
    Convoy,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub enemy: String,
    pub count: u16,
    pub form: Form,
    /// Seconds after the beginning of the episode.
    #[serde(default)]
    pub after: f32,
}

/// Something that happens during a run.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Episode {
    pub id: String,
    pub weight: f32,
    pub from_minute: f32,
    pub seconds: f32,
    pub waves: Vec<Wave>,
    /// One of these comes as a giant.
    pub giants: Vec<String>,
    // While it lasts. 100 is twice as much and -100 is half as much.
    pub points_percent: f32,
    pub speed_percent: f32,
    pub crowd_percent: f32,
    pub elites_percent: f32,
    /// Of everyone who is there when it begins.
    pub lost_health_percent: f32,
    /// Lie around when it begins.
    pub pills: u8,
    pub bags: u8,
    /// The pigeon comes and stays.
    pub droppings: bool,
    pub shower: Option<Shower>,
    pub traffic: Option<Traffic>,
}

/// Explosions around the players, announced like all others.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shower {
    pub every_seconds: f32,
    pub fuse_seconds: f32,
    pub spread: f32,
    pub radius: f32,
    /// To pensioners. Enemies feel it as strongly as any other explosion.
    pub damage: f32,
}

/// Vehicles of a gadget drive through the picture.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Traffic {
    pub every_seconds: f32,
    pub gadget: String,
}

impl Stage {
    /// Between this one and another one. `share` is 0 here and 1 there.
    fn blend(&self, other: &Self, share: f32) -> Self {
        let mix = |here: f32, there: f32| (there - here).mul_add(share, here);
        Self {
            minute: mix(self.minute, other.minute),
            crowd: mix(self.crowd, other.crowd),
            per_second: mix(self.per_second, other.per_second),
            health_percent: mix(self.health_percent, other.health_percent),
            damage_percent: mix(self.damage_percent, other.damage_percent),
            wave_percent: mix(self.wave_percent, other.wave_percent),
        }
    }
}

impl Horde {
    /// How it is at this minute. `None` only when there are no stages.
    pub fn stage(&self, minute: f32) -> Option<Stage> {
        let after = self.stages.iter().position(|stage| stage.minute > minute);
        let Some(after) = after else {
            return self.stages.last().copied();
        };
        let next = self.stages.get(after)?;
        let Some(last) = after.checked_sub(1).and_then(|last| self.stages.get(last)) else {
            return Some(*next);
        };
        let share = (minute - last.minute) / (next.minute - last.minute);
        Some(last.blend(next, share))
    }

    pub(crate) fn validate(&self, enemies: &[Enemy], gadgets: &[&str]) -> Result<(), DataError> {
        positive(
            FILE,
            &[
                ("minutes", self.minutes),
                ("first_delay", self.first_delay),
                ("interval", self.interval),
                ("clump_spread", self.clump_spread),
                ("view.ahead", self.view.ahead),
                ("view.behind", self.view.behind),
                ("view.side", self.view.side),
                ("view.depth", self.view.depth),
                ("breather.every_seconds", self.breather.every_seconds),
                ("breather.seconds", self.breather.seconds),
                ("calendar.every_seconds", self.calendar.every_seconds),
                ("giant.radius", self.giant.radius),
                ("giant.health", self.giant.health),
                ("finale.health", self.finale.health),
            ],
        )?;
        let known = |id: &str| {
            let found = enemies.iter().any(|enemy| enemy.id == id);
            let problem = || invalid(FILE, format!("unknown enemy {id}"));
            found.then_some(()).ok_or_else(problem)
        };
        let far = self.view.ahead.max(self.view.side) + self.view.depth;
        if self.straggler_distance <= far {
            return Err(invalid(FILE, "straggler_distance is inside of the view"));
        }
        self.validate_stages()?;
        self.flows.iter().try_for_each(|flow| known(&flow.enemy))?;
        let ready = |flow: &Flow| flow.weight > 0.0 && flow.from_minute <= 0.0 && flow.clump > 0;
        if self.most_alive == 0 || !self.flows.iter().any(ready) {
            return Err(invalid(FILE, "some enemy must come from the start"));
        }
        known(&self.finale.enemy)?;
        self.finale.wave.validate(&known)?;
        unique(FILE, self.episodes.iter().map(|item| item.id.as_str()))?;
        let mut episodes = self.episodes.iter();
        episodes.try_for_each(|episode| episode.validate(&known, gadgets))
    }

    fn validate_stages(&self) -> Result<(), DataError> {
        if self.stages.is_empty() || !self.stages.is_sorted_by(|a, b| a.minute < b.minute) {
            return Err(invalid(FILE, "stages must follow one another"));
        }
        self.stages.iter().try_for_each(|stage| {
            positive(
                FILE,
                &[
                    ("stage.crowd", stage.crowd),
                    ("stage.per_second", stage.per_second),
                    ("stage.wave_percent", stage.wave_percent),
                ],
            )
        })
    }
}

impl Wave {
    fn validate(&self, known: &impl Fn(&str) -> Result<(), DataError>) -> Result<(), DataError> {
        known(&self.enemy)?;
        not_negative(FILE, &[("after", self.after)])?;
        if self.count == 0 {
            return Err(invalid(FILE, "a wave needs enemies"));
        }
        Ok(())
    }
}

impl Episode {
    /// Whether this kind of enemy has a part in it.
    pub fn includes(&self, enemy: &str) -> bool {
        self.waves.iter().any(|wave| wave.enemy == enemy)
            || self.giants.iter().any(|id| id == enemy)
    }

    fn validate(
        &self,
        known: &impl Fn(&str) -> Result<(), DataError>,
        gadgets: &[&str],
    ) -> Result<(), DataError> {
        positive(FILE, &[("weight", self.weight), ("seconds", self.seconds)])?;
        self.waves
            .iter()
            .try_for_each(|wave| wave.validate(known))?;
        self.giants.iter().try_for_each(|id| known(id))?;
        if let Some(shower) = self.shower {
            positive(
                FILE,
                &[
                    ("shower.every_seconds", shower.every_seconds),
                    ("shower.fuse_seconds", shower.fuse_seconds),
                    ("shower.spread", shower.spread),
                    ("shower.radius", shower.radius),
                    ("shower.damage", shower.damage),
                ],
            )?;
        }
        if let Some(traffic) = &self.traffic {
            positive(FILE, &[("traffic.every_seconds", traffic.every_seconds)])?;
            if !gadgets.contains(&traffic.gadget.as_str()) {
                let problem = format!("no gadget {} that drives", traffic.gadget);
                return Err(invalid(FILE, problem));
            }
        }
        Ok(())
    }
}
