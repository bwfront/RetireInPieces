//! What towns are made of.

use serde::Deserialize;

use crate::foes::Enemy;
use crate::model::{DataError, invalid, positive, unique};

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownPlan {
    /// Side length of a tile.
    pub tile: f32,
    pub trees_per_house: u8,
    pub trees_per_grove: u8,
    pub tree_radius: f32,
    #[serde(rename = "structure")]
    pub structures: Vec<Structure>,
    #[serde(rename = "district")]
    pub districts: Vec<District>,
}

/// A building or another solid thing in the middle of its tile.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Structure {
    pub id: String,
    /// Half the size to the left and right, seen from the front.
    pub half_width: f32,
    /// Half the size to the front and back.
    pub half_length: f32,
    #[serde(default)]
    pub ground: Ground,
    /// What can be done in front of it.
    pub spot: Option<SpotKind>,
}

/// A kind of town. Every trip builds a new one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct District {
    pub id: String,
    /// Deposit bottles that unlock it. 0 without `earned` is always open.
    #[serde(default)]
    pub price: u32,
    /// Only an assignment or a rank unlocks it.
    #[serde(default)]
    pub earned: bool,
    pub columns: u16,
    pub rows: u16,
    /// The fewest and most tiles between two streets.
    pub block: [u16; 2],
    pub closed_percent: u8,
    pub cars_percent: u8,
    pub gear: u8,
    pub medicine: u8,
    pub recruits: u8,
    /// Enemies that come more often here.
    #[serde(default)]
    pub locals: Vec<String>,
    pub fill: Vec<Fill>,
}

/// Something that stands along the streets.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    /// A small wood without one.
    pub structure: Option<String>,
    pub weight: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    #[default]
    Grass,
    Road,
    Plaza,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpotKind {
    /// A site of the objective.
    Target,
    /// Upgrades and weapons for everyone.
    Gear,
    /// Heals everyone and holds upgrades.
    Medicine,
    /// More pensioners for the team.
    Recruit,
    /// Calls the bus. Belongs to the bus stop, not to a structure.
    BusStop,
}

impl District {
    pub const fn is_free(&self) -> bool {
        self.price == 0 && !self.earned
    }
}

/// Fewer tiles leave no room for streets and places.
const SMALLEST: u16 = 9;

impl TownPlan {
    /// The first structure with this ID and nothing to do in front of it.
    pub fn plain(&self, id: &str) -> Option<usize> {
        let plain = |item: &Structure| item.id == id && item.spot.is_none();
        self.structures.iter().position(plain)
    }

    pub(crate) fn validate(&self, enemies: &[Enemy]) -> Result<(), DataError> {
        let file = "town.toml";
        positive(
            file,
            &[("tile", self.tile), ("tree_radius", self.tree_radius)],
        )?;
        for item in &self.structures {
            positive(
                file,
                &[
                    ("half_width", item.half_width),
                    ("half_length", item.half_length),
                ],
            )?;
            if item.half_width.max(item.half_length) * 2.0 >= self.tile {
                return Err(invalid(file, format!("{} does not fit on a tile", item.id)));
            }
            if item.spot == Some(SpotKind::BusStop) {
                return Err(invalid(file, "the bus stop is not a structure"));
            }
        }
        for spot in [SpotKind::Gear, SpotKind::Medicine, SpotKind::Recruit] {
            if !self.structures.iter().any(|item| item.spot == Some(spot)) {
                return Err(invalid(file, format!("no structure has the spot {spot:?}")));
            }
        }
        if self.plain("car").is_none() {
            return Err(invalid(file, "there must be a car"));
        }
        if self.districts.is_empty() {
            return Err(invalid(file, "there must be a district"));
        }
        if !self.districts.first().is_some_and(District::is_free) {
            return Err(invalid(file, "the first district must be free"));
        }
        unique(file, self.districts.iter().map(|item| item.id.as_str()))?;
        self.districts
            .iter()
            .try_for_each(|district| self.validate_district(district, enemies))
    }

    fn validate_district(&self, district: &District, enemies: &[Enemy]) -> Result<(), DataError> {
        let wrong = |problem: String| {
            let text = format!("{}: {problem}", district.id);
            Err(invalid("town.toml", text))
        };
        if district.columns.min(district.rows) < SMALLEST {
            return wrong(format!("a side has less than {SMALLEST} tiles"));
        }
        let [fewest, most] = district.block;
        if fewest == 0 || fewest > most || most > 3 {
            return wrong("blocks must have 1 to 3 tiles".to_owned());
        }
        for id in district
            .fill
            .iter()
            .filter_map(|fill| fill.structure.as_ref())
        {
            if self.plain(id).is_none() {
                return wrong(format!("unknown structure {id}"));
            }
        }
        let unknown = |local: &&String| !enemies.iter().any(|enemy| enemy.id == **local);
        if let Some(local) = district.locals.iter().find(unknown) {
            return wrong(format!("unknown enemy {local}"));
        }
        if district.fill.iter().all(|fill| fill.weight == 0) {
            return wrong("nothing stands along the streets".to_owned());
        }
        Ok(())
    }
}
