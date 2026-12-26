//! The team level: enemies leave pension points behind, everyone collects for the same account, and
//! every level lets each player pick a card. Until all have picked, the world stands still.

use crate::Vec2;

/// Pension points on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub position: Vec2,
    pub worth: u32,
    /// The player it flies to, once somebody came close.
    pub to: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamLevel {
    /// Starts at 1.
    pub number: u32,
    /// Points since the last level.
    pub points: u32,
    /// Points from the last level to the next one.
    pub needed: u32,
}

impl Default for TeamLevel {
    fn default() -> Self {
        Self {
            number: 1,
            points: 0,
            needed: 1,
        }
    }
}

/// A weapon that fires on its own. Players carry several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Armed {
    /// Index into the weapons of the balance data.
    pub weapon: usize,
    /// Starts at 1.
    pub level: u8,
    /// Whether it has become its super version.
    pub evolved: bool,
}

impl Armed {
    pub(crate) const fn new(weapon: usize) -> Self {
        Self {
            weapon,
            level: 1,
            evolved: false,
        }
    }
}

/// What a card brings. Numbers are indexes into the balance data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    /// A new weapon.
    Weapon(usize),
    /// A weapon the player carries reaches this level.
    WeaponLevel(usize, u8),
    /// A weapon the player carries becomes its super version.
    Evolution(usize),
    /// An upgrade reaches this level. 1 is a new one.
    Upgrade(usize, u8),
    /// When nothing else is left.
    Heal,
    Bottles(u32),
}

/// The cards of one player.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Hand {
    pub cards: Vec<Card>,
    /// Which card was picked.
    pub picked: Option<usize>,
    /// How often the player may still swap the cards in this run.
    pub rerolls: u8,
}

/// Everybody picks a card. The world waits.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Draft {
    /// The level that was reached.
    pub level: u32,
    /// Seconds until the game picks for those who have not. Only counts down with several players.
    pub left: f32,
    /// One per player.
    pub hands: Vec<Hand>,
    /// A reward: the cards are better than usual.
    pub is_bonus: bool,
    /// Seconds until a card can be picked, so that nobody takes one by accident.
    pub fresh: f32,
}
