use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::arsenal::{Gadget, Mechanics};
use crate::career::{Assignments, Career};
use crate::elites::Elites;
use crate::foes::{Droppings, Enemy};
use crate::gear::{Upgrades, Weapon};
use crate::growth::Growth;
use crate::horde::Horde;
use crate::mission::{Mission, Objective};
use crate::people::{Character, Perks, validate_characters};
use crate::run::RunPlan;
use crate::town::TownPlan;

/// Everything that decides how the game plays.
#[derive(Debug, Clone, PartialEq)]
pub struct Balance {
    pub rules: Rules,
    pub pensioner: Pensioner,
    pub weapons: Vec<Weapon>,
    pub enemies: Vec<Enemy>,
    pub elites: Elites,
    pub upgrades: Upgrades,
    pub horde: Horde,
    pub droppings: Droppings,
    pub mission: Mission,
    pub objectives: Vec<Objective>,
    pub town: TownPlan,
    pub run: RunPlan,
    /// How the special things that weapons can do work.
    pub mechanics: Mechanics,
    pub gadgets: Vec<Gadget>,
    pub growth: Growth,
    pub characters: Vec<Character>,
    pub perks: Perks,
    pub assignments: Assignments,
    pub career: Career,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub tick_rate: f32,
    pub respawn_seconds: f32,
    pub respawn_distance: f32,
    pub pension_saved: u64,
    pub blast_on_pensioners_percent: f32,
    pub arrival_blast_radius: f32,
    pub arrival_blast_damage: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pensioner {
    pub health: f32,
    pub radius: f32,
    pub speed: f32,
    pub acceleration: f32,
    pub dash_speed: f32,
    pub dash_seconds: f32,
    pub dash_cooldown: f32,
    pub arrival_protection_seconds: f32,
    /// Id of the weapon for characters without one of their own.
    pub weapon: String,
    /// Id of the gadget a new pensioner carries.
    pub gadget: String,
}

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("data/{file} cannot be read: {source}")]
    Parse {
        file: &'static str,
        source: toml::de::Error,
    },
    #[error("data/{file}: {problem}")]
    Invalid { file: &'static str, problem: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeaponFile {
    mechanics: Mechanics,
    weapon: Vec<Weapon>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GadgetFile {
    gadget: Vec<Gadget>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectiveFile {
    objective: Vec<Objective>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterFile {
    character: Vec<Character>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnemyFile {
    enemy: Vec<Enemy>,
}

pub(crate) fn parse<T: DeserializeOwned>(file: &'static str, text: &str) -> Result<T, DataError> {
    toml::from_str(text).map_err(|source| DataError::Parse { file, source })
}

pub(crate) fn invalid(file: &'static str, problem: impl Into<String>) -> DataError {
    DataError::Invalid {
        file,
        problem: problem.into(),
    }
}

pub(crate) fn positive(file: &'static str, values: &[(&str, f32)]) -> Result<(), DataError> {
    values
        .iter()
        .find(|(_, value)| !(value.is_finite() && *value > 0.0))
        .map_or(Ok(()), |(name, _)| {
            Err(invalid(file, format!("{name} must be greater than 0")))
        })
}

pub(crate) fn not_negative(file: &'static str, values: &[(&str, f32)]) -> Result<(), DataError> {
    values
        .iter()
        .find(|(_, value)| !(value.is_finite() && *value >= 0.0))
        .map_or(Ok(()), |(name, _)| {
            Err(invalid(file, format!("{name} must not be negative")))
        })
}

pub(crate) fn unique<'a>(
    file: &'static str,
    ids: impl Iterator<Item = &'a str>,
) -> Result<(), DataError> {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(invalid(file, format!("{id} is defined twice")));
        }
    }
    Ok(())
}

impl Balance {
    /// The data that ships with the game. It is part of the binary, so host and players of the
    /// same version always agree on it.
    ///
    /// # Errors
    /// When a file is malformed or contains values that make no sense.
    pub fn builtin() -> Result<Self, DataError> {
        let weapons: WeaponFile =
            parse("weapons.toml", include_str!("../../../data/weapons.toml"))?;
        let gadgets: GadgetFile =
            parse("gadgets.toml", include_str!("../../../data/gadgets.toml"))?;
        let enemies: EnemyFile = parse("enemies.toml", include_str!("../../../data/enemies.toml"))?;
        let objectives: ObjectiveFile = parse(
            "objectives.toml",
            include_str!("../../../data/objectives.toml"),
        )?;
        let characters: CharacterFile = parse(
            "characters.toml",
            include_str!("../../../data/characters.toml"),
        )?;
        let balance = Self {
            rules: parse("rules.toml", include_str!("../../../data/rules.toml"))?,
            pensioner: parse(
                "pensioner.toml",
                include_str!("../../../data/pensioner.toml"),
            )?,
            weapons: weapons.weapon,
            mechanics: weapons.mechanics,
            gadgets: gadgets.gadget,
            enemies: enemies.enemy,
            elites: parse("elites.toml", include_str!("../../../data/elites.toml"))?,
            growth: parse("growth.toml", include_str!("../../../data/growth.toml"))?,
            upgrades: parse("upgrades.toml", include_str!("../../../data/upgrades.toml"))?,
            horde: parse("horde.toml", include_str!("../../../data/horde.toml"))?,
            mission: parse("mission.toml", include_str!("../../../data/mission.toml"))?,
            droppings: parse(
                "droppings.toml",
                include_str!("../../../data/droppings.toml"),
            )?,
            objectives: objectives.objective,
            town: parse("town.toml", include_str!("../../../data/town.toml"))?,
            run: parse("run.toml", include_str!("../../../data/run.toml"))?,
            characters: characters.character,
            perks: parse("perks.toml", include_str!("../../../data/perks.toml"))?,
            assignments: parse(
                "assignments.toml",
                include_str!("../../../data/assignments.toml"),
            )?,
            career: parse("ranks.toml", include_str!("../../../data/ranks.toml"))?,
        };
        balance.validate()?;
        balance.validate_career()?;
        Ok(balance)
    }

    pub fn weapon(&self, id: &str) -> Option<&Weapon> {
        self.weapons.iter().find(|weapon| weapon.id == id)
    }

    /// Checks everything the types cannot express.
    ///
    /// # Errors
    /// Names the file and the first problem in it.
    pub fn validate(&self) -> Result<(), DataError> {
        positive(
            "rules.toml",
            &[
                ("tick_rate", self.rules.tick_rate),
                ("respawn_seconds", self.rules.respawn_seconds),
                ("respawn_distance", self.rules.respawn_distance),
                ("arrival_blast_radius", self.rules.arrival_blast_radius),
                ("arrival_blast_damage", self.rules.arrival_blast_damage),
                (
                    "blast_on_pensioners_percent",
                    self.rules.blast_on_pensioners_percent,
                ),
            ],
        )?;
        self.validate_pensioner()?;
        self.validate_weapons()?;
        self.mechanics.validate()?;
        let gadgets = self.gadgets.iter().map(|gadget| gadget.id.as_str());
        unique("gadgets.toml", gadgets)?;
        self.gadgets.iter().try_for_each(Gadget::validate)?;
        validate_characters(&self.characters, |id| self.weapon(id).is_some())?;
        self.perks.validate()?;
        unique(
            "enemies.toml",
            self.enemies.iter().map(|enemy| enemy.id.as_str()),
        )?;
        self.enemies.iter().try_for_each(Enemy::validate)?;
        self.elites.validate()?;
        let gadgets = self.gadgets.iter().filter(|gadget| gadget.drive.is_some());
        let vehicles: Vec<&str> = gadgets.map(|gadget| gadget.id.as_str()).collect();
        self.horde.validate(&self.enemies, &vehicles)?;
        self.droppings.validate()?;
        self.upgrades.validate()?;
        self.validate_growth()?;
        self.mission.validate()?;
        self.town.validate(&self.enemies)?;
        self.run.validate(&self.enemies)?;
        let ids = self.objectives.iter().map(|item| item.id.as_str());
        unique("objectives.toml", ids)?;
        if self.objectives.is_empty() {
            return Err(invalid("objectives.toml", "there must be an objective"));
        }
        self.objectives
            .iter()
            .try_for_each(|objective| objective.validate(&self.town))
    }

    fn validate_pensioner(&self) -> Result<(), DataError> {
        let file = "pensioner.toml";
        let pensioner = &self.pensioner;
        positive(
            file,
            &[
                ("health", pensioner.health),
                ("radius", pensioner.radius),
                ("speed", pensioner.speed),
                ("acceleration", pensioner.acceleration),
                ("dash_speed", pensioner.dash_speed),
                ("dash_seconds", pensioner.dash_seconds),
                ("dash_cooldown", pensioner.dash_cooldown),
                (
                    "arrival_protection_seconds",
                    pensioner.arrival_protection_seconds,
                ),
            ],
        )?;
        if self.weapon(&pensioner.weapon).is_none() {
            return Err(invalid(
                file,
                format!("unknown weapon {}", pensioner.weapon),
            ));
        }
        if !self.gadgets.iter().any(|item| item.id == pensioner.gadget) {
            let problem = format!("unknown gadget {}", pensioner.gadget);
            return Err(invalid(file, problem));
        }
        Ok(())
    }

    fn validate_weapons(&self) -> Result<(), DataError> {
        let file = "weapons.toml";
        unique(file, self.weapons.iter().map(|weapon| weapon.id.as_str()))?;
        self.weapons
            .iter()
            .try_for_each(|weapon| weapon.validate(self.rules.tick_rate))
    }
}
