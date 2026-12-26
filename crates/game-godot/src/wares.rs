//! What kind of thing lies on a crate, and the color that says so everywhere.

use game_data::Rarity;
use godot::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Upgrade(Rarity),
    Weapon,
    /// Money instead of anything useful.
    Bottles,
}

impl Class {
    pub(crate) const fn color(self) -> Color {
        match self {
            Self::Upgrade(Rarity::Common) => Color::from_rgb(1.0, 1.0, 1.0),
            Self::Upgrade(Rarity::Rare) => Color::from_rgb(0.42, 0.78, 1.0),
            Self::Upgrade(Rarity::Legendary) => Color::from_rgb(1.0, 0.66, 0.08),
            Self::Weapon => Color::from_rgb(1.0, 0.45, 0.32),
            Self::Bottles => Color::from_rgb(0.86, 0.86, 0.36),
        }
    }

    /// What it is called. The name of bottles says it already.
    pub(crate) fn key(self) -> Option<String> {
        match self {
            Self::Upgrade(rarity) => Some(format!("rarity.{}", rarity.id())),
            Self::Weapon => Some("ware.weapon".to_owned()),
            Self::Bottles => None,
        }
    }
}
