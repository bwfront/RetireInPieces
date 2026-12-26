//! What the game remembers about the player at this computer.

use godot::classes::ConfigFile;
use godot::global::Error;
use godot::prelude::*;

const FILE: &str = "user://settings.cfg";
const SECTION: &str = "game";

/// Everything that outlasts a run.
#[derive(Default)]
pub(crate) struct Save {
    /// The care level from last time, counted from 0. `None` before the first trip.
    pub(crate) level: Option<usize>,
    /// Deposit bottles to spend.
    pub(crate) bottles: u32,
    /// IDs of weapons and upgrades that are paid for.
    pub(crate) unlocked: Vec<String>,
    /// How many care levels are open.
    pub(crate) open_levels: usize,
}

/// The care level that the ministry recommends.
const USUAL_LEVEL: usize = 2;

impl Save {
    pub(crate) fn level(&self) -> usize {
        self.level.unwrap_or(USUAL_LEVEL)
    }

    pub(crate) fn load() -> Self {
        let mut file = ConfigFile::new_gd();
        // The first start has no file yet.
        if file.load(FILE) != Error::OK {
            return Self::default();
        }
        let read = |key: &str| {
            if file.has_section_key(SECTION, key) {
                file.get_value(SECTION, key).to_string()
            } else {
                String::new()
            }
        };
        let list = |key: &str| {
            let text = read(key);
            let parts = text.split(',').filter(|part| !part.is_empty());
            parts.map(str::to_owned).collect()
        };
        Self {
            level: read("care_level").parse().ok(),
            bottles: read("bottles").parse().unwrap_or(0),
            unlocked: list("unlocked"),
            open_levels: read("open_levels").parse().unwrap_or(0),
        }
    }

    pub(crate) fn store(&self) {
        let mut file = ConfigFile::new_gd();
        for (key, value) in [
            (
                "care_level",
                self.level
                    .map_or_else(String::new, |level| level.to_string()),
            ),
            ("bottles", self.bottles.to_string()),
            ("unlocked", self.unlocked.join(",")),
            ("open_levels", self.open_levels.to_string()),
        ] {
            file.set_value(SECTION, key, &value.to_variant());
        }
        if file.save(FILE) != Error::OK {
            godot_warn!("The settings cannot be saved.");
        }
    }
}
