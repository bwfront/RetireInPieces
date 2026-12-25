//! What everything that can be bought or earned looks like and is called.
//!
//! Upgrades and perks have drawn pictures, weapons and gadgets are 3D models, and pensioners have
//! their portrait taken. Whatever has neither comes in a crate, so new things never break a menu.

use game_data::Balance;
use game_sim::{Award, Source};
use godot::classes::{Control, ResourceLoader};
use godot::prelude::*;

use super::podium::Podium;
use super::preview::Preview;
use super::theme;
use crate::texts::{fill, fill_amounts, number};

/// Something good for the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Prize {
    Bottles(u32),
    /// Kind and ID, as in the keys of the texts.
    Thing(&'static str, String),
    /// One more slot in the care plan.
    Slot,
    Epitaph(String),
    /// A care level, counted from 1.
    Level(usize),
}

/// What an ID belongs to: the first part of the keys for its texts.
pub(crate) fn kind(balance: &Balance, id: &str) -> &'static str {
    if balance.weapon(id).is_some() {
        "weapon"
    } else if balance.characters.iter().any(|item| item.id == id) {
        "character"
    } else if balance.perks.list.iter().any(|item| item.id == id) {
        "perk"
    } else if balance.gadgets.iter().any(|item| item.id == id) {
        "gadget"
    } else {
        "upgrade"
    }
}

/// What a thing does, with all numbers. Of a perk, only the first level counts.
pub(crate) fn effect(root: &Gd<impl Inherits<Node>>, balance: &Balance, id: &str) -> GString {
    let kind = kind(balance, id);
    let numbers = match kind {
        "upgrade" => {
            let mut upgrades = balance.upgrades.list.iter();
            let upgrade = upgrades.find(|item| item.id == id);
            upgrade.map(|item| balance.upgrade_numbers(item))
        }
        "perk" => {
            let perk = balance.perks.list.iter().find(|item| item.id == id);
            let level = perk.and_then(|perk| perk.levels.first());
            level.map(|level| level.effect.numbers())
        }
        "character" => {
            let mut characters = balance.characters.iter();
            let character = characters.find(|item| item.id == id);
            character.map(|item| item.effect.numbers())
        }
        _ => None,
    };
    let root = root.clone().upcast::<Node>();
    let text = root.tr(&format!("{kind}.{id}.effect"));
    fill_amounts(&text, &numbers.unwrap_or_default())
}

/// The model of a thing without a drawn picture.
pub(crate) fn model(kind: &str, id: &str) -> String {
    let own = format!("{kind}_{id}");
    let path = format!("res://assets/models/{own}.glb");
    if ResourceLoader::singleton().exists(&path) {
        own
    } else {
        "crate".to_owned()
    }
}

/// Places the picture of a thing.
pub(crate) fn picture(parent: &mut Gd<Control>, area: Rect2, kind: &str, id: &str) {
    let name = format!("{kind}_{id}");
    if theme::picture(&name).is_some() {
        theme::image(parent, &name, area);
    } else if kind == "character" {
        Podium::portrait(parent, area, id);
    } else {
        Preview::still(parent, area, &model(kind, id));
    }
}

impl Prize {
    /// Everything that a rank or a step of an assignment brings.
    fn list(
        balance: &Balance,
        bottles: u32,
        unlock: Option<&String>,
        slot: bool,
        epitaph: Option<&String>,
    ) -> Vec<Self> {
        let thing = unlock.map(|id| Self::Thing(kind(balance, id), id.clone()));
        let slot = slot.then_some(Self::Slot);
        let epitaph = epitaph.map(|id| Self::Epitaph(id.clone()));
        let bottles = (bottles > 0).then_some(Self::Bottles(bottles));
        let all = [thing, slot, epitaph, bottles];
        all.into_iter().flatten().collect()
    }

    /// What a source will bring, the best first.
    pub(crate) fn promised(balance: &Balance, source: &Source) -> Vec<Self> {
        match source {
            Source::Rank { number, .. } => {
                let ranks = &balance.career.ranks;
                let rank = number.checked_sub(1).and_then(|index| ranks.get(index));
                rank.map_or_else(Vec::new, |rank| {
                    let (unlock, epitaph) = (rank.unlock.as_ref(), rank.epitaph.as_ref());
                    Self::list(balance, rank.bottles, unlock, rank.slot, epitaph)
                })
            }
            Source::Assignment { id, step } => {
                let mut list = balance.assignments.list.iter();
                let assignment = list.find(|item| item.id == *id);
                let step = assignment.and_then(|item| item.steps.get(*step));
                step.map_or_else(Vec::new, |step| {
                    Self::list(balance, step.bottles, step.unlock.as_ref(), step.slot, None)
                })
            }
        }
    }

    /// What an award has brought.
    pub(crate) fn given(balance: &Balance, award: &Award) -> Vec<Self> {
        let (unlock, epitaph) = (award.unlock.as_ref(), award.epitaph.as_ref());
        Self::list(balance, award.bottles, unlock, award.slot, epitaph)
    }

    pub(crate) fn text(&self, root: &Gd<impl Inherits<Node>>) -> GString {
        let root = root.clone().upcast::<Node>();
        match self {
            Self::Bottles(count) => {
                let count = number(&root, u64::from(*count)).to_string();
                fill(&root.tr("shop.price"), "n", &count)
            }
            Self::Thing(kind, id) => root.tr(&format!("{kind}.{id}")),
            Self::Slot => root.tr("prize.slot"),
            Self::Epitaph(id) => {
                let words = root.tr(&format!("epitaph.{id}")).to_string();
                fill(&root.tr("prize.epitaph"), "text", &words)
            }
            Self::Level(number) => fill(&root.tr("prize.level"), "n", &number.to_string()),
        }
    }

    pub(crate) fn picture(&self, parent: &mut Gd<Control>, area: Rect2) {
        match self {
            Self::Bottles(_) => {
                theme::image(parent, "sign_bottle", area);
            }
            Self::Thing(kind, id) => picture(parent, area, kind, id),
            Self::Slot => {
                theme::image(parent, "sign_slot", area);
            }
            Self::Epitaph(_) => {
                theme::image(parent, "sign_grave", area);
            }
            Self::Level(_) => {
                theme::image(parent, "sign_level", area);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use game_data::Balance;
    use game_sim::Source;

    use super::Prize;

    #[test]
    fn ranks_and_assignments_say_what_they_bring() -> Result<(), game_data::DataError> {
        let balance = Balance::builtin()?;
        let nurse = Source::Assignment {
            id: "hospital_regular".to_owned(),
            step: 0,
        };
        let prizes = Prize::promised(&balance, &nurse);
        let who = Prize::Thing("character", "nurse".to_owned());
        assert_eq!(prizes.first(), Some(&who));
        assert!(matches!(prizes.last(), Some(Prize::Bottles(_))));
        for (index, rank) in balance.career.ranks.iter().enumerate() {
            let rank = Source::Rank {
                id: rank.id.clone(),
                number: index + 1,
            };
            assert!(!Prize::promised(&balance, &rank).is_empty(), "{rank:?}");
        }
        let nothing = Source::Rank {
            id: String::new(),
            number: 0,
        };
        assert_eq!(Prize::promised(&balance, &nothing), []);
        Ok(())
    }
}
