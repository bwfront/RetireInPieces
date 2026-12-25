//! Keeps the progress of the player at this computer safe. What it means is up to
//! [`game_sim::Profile`]: `progress.change(|profile| profile.buy(…))` does something and saves it.

mod format;
#[cfg(test)]
mod tests;
mod vault;

use game_data::Balance;
use game_sim::Profile;
use godot::classes::ProjectSettings;
use godot::prelude::*;

use format::Saved;
use vault::{Origin, Vault};

/// The care level that the ministry recommends.
const USUAL_LEVEL: usize = 2;

pub(crate) struct Progress {
    vault: Vault,
    saved: Saved,
}

impl Progress {
    pub(crate) fn load(balance: &Balance) -> Self {
        let folder = ProjectSettings::singleton().globalize_path("user://");
        let mut vault = Vault::new(folder.to_string());
        let (mut saved, origin) = vault.load();
        match origin {
            Origin::New | Origin::File | Origin::OldSettings => {}
            Origin::Backup => godot_warn!("The progress was damaged. The backup is used instead."),
            Origin::Remains => {
                godot_warn!("The progress was damaged. Whatever is still readable is used.");
            }
        }
        saved.profile.refresh(balance);
        Self { vault, saved }
    }

    pub(crate) const fn profile(&self) -> &Profile {
        &self.saved.profile
    }

    /// Changes something and saves it right away.
    pub(crate) fn change<R>(&mut self, change: impl FnOnce(&mut Profile) -> R) -> R {
        let result = change(&mut self.saved.profile);
        if let Err(error) = self.vault.store(&self.saved) {
            godot_warn!("The progress cannot be saved: {error}");
        }
        result
    }

    /// The care level to suggest for the next trip, counted from 0.
    pub(crate) fn level(&self) -> usize {
        self.profile().level.unwrap_or(USUAL_LEVEL)
    }
}
