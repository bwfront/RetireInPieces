//! What is written on a card.

use game_data::{Balance, Boost, Rarity};
use game_sim::{Card, Player};
use godot::prelude::*;

use crate::texts::{fill, fill_amounts};
use crate::ui::goods::model;
use crate::wares::Class;

/// More changes than this would be too much to read.
const MOST_LINES: usize = 4;
/// Cards that replace everything else.
pub(crate) const GOLD: Color = Color::from_rgb(1.0, 0.8, 0.16);

/// How far something is. Counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pips {
    pub(super) before: u8,
    pub(super) after: u8,
    pub(super) most: u8,
}

/// What this card becomes together with something else.
pub(super) struct Partner {
    pub(super) picture: String,
    pub(super) text: GString,
    /// Whether the player carries the other half already.
    pub(super) is_there: bool,
}

/// Everything a card shows.
pub(super) struct Face {
    pub(super) kind: GString,
    pub(super) title: GString,
    pub(super) effect: GString,
    /// The name of a model or a drawn picture.
    pub(super) picture: String,
    pub(super) color: Color,
    pub(super) pips: Option<Pips>,
    pub(super) partner: Option<Partner>,
    pub(super) is_new: bool,
    /// From 0 to 3. The better the card, the more light there is.
    pub(super) glory: u8,
}

const fn glory(rarity: Rarity) -> u8 {
    match rarity {
        Rarity::Common => 0,
        Rarity::Rare => 1,
        Rarity::Legendary => 2,
    }
}

/// The name of the picture of an upgrade.
pub(crate) fn upgrade_picture(balance: &Balance, index: usize) -> String {
    let upgrade = balance.upgrades.list.get(index);
    let id = upgrade.map_or("", |upgrade| upgrade.id.as_str());
    let name = format!("upgrade_{id}");
    // Upgrades nobody has drawn yet come in a crate.
    if crate::ui::theme::picture(&name).is_some() {
        name
    } else {
        "crate".to_owned()
    }
}

/// The name of the picture of a weapon.
pub(crate) fn weapon_picture(balance: &Balance, index: usize) -> String {
    let weapon = balance.weapons.get(index);
    model("weapon", weapon.map_or("", |weapon| weapon.id.as_str()))
}

struct Writer<'a> {
    root: &'a Gd<Node3D>,
    balance: &'a Balance,
    player: &'a Player,
}

impl Writer<'_> {
    fn tr(&self, key: &str) -> GString {
        self.root.tr(key)
    }

    /// What the levels between these two add, one change per line.
    fn changes(&self, weapon: usize, before: u8, after: u8) -> GString {
        let levels = self.balance.weapons.get(weapon).map(|own| &own.levels);
        let levels = levels.into_iter().flatten();
        let skipped = usize::from(before.saturating_sub(1));
        let steps = usize::from(after.saturating_sub(before));
        let levels = levels.skip(skipped).take(steps);
        let boost = levels.fold(Boost::default(), |all, level| all.and(level));
        let numbers = boost.numbers();
        let lines = numbers.iter().take(MOST_LINES).map(|(name, amount)| {
            let text = self.tr(&format!("boost.{name}"));
            fill_amounts(&text, &[(*name, *amount)]).to_string()
        });
        let lines: Vec<String> = lines.collect();
        GString::from(lines.join("\n").as_str())
    }

    /// The upgrade that turns this weapon into its super version.
    fn weapon_partner(&self, weapon: usize) -> Option<Partner> {
        let needs = &self.balance.weapons.get(weapon)?.evolution.as_ref()?.needs;
        let mut upgrades = self.balance.upgrades.list.iter();
        let index = upgrades.position(|upgrade| upgrade.id == *needs)?;
        let name = self.tr(&format!("upgrade.{needs}")).to_string();
        Some(Partner {
            picture: upgrade_picture(self.balance, index),
            text: fill(&self.tr("draft.partner"), "name", &name),
            is_there: self.player.level_of(index) > 0,
        })
    }

    /// The weapon in the hands of the player that this upgrade turns into its super version.
    fn upgrade_partner(&self, id: &str) -> Option<Partner> {
        let open = self.player.armed.iter().filter(|own| !own.evolved);
        let weapon = open.map(|own| own.weapon).find(|index| {
            let weapon = self.balance.weapons.get(*index);
            let evolution = weapon.and_then(|weapon| weapon.evolution.as_ref());
            evolution.is_some_and(|evolution| evolution.needs == id)
        })?;
        let own = self.balance.weapons.get(weapon)?;
        let name = self.tr(&format!("weapon.{}", own.id)).to_string();
        Some(Partner {
            picture: weapon_picture(self.balance, weapon),
            text: fill(&self.tr("draft.partner"), "name", &name),
            is_there: true,
        })
    }

    fn weapon(&self, index: usize, level: u8) -> Option<Face> {
        let weapon = self.balance.weapons.get(index)?;
        let mut carried = self.player.armed.iter();
        let before = carried.find(|own| own.weapon == index);
        let before = before.map_or(0, |own| own.level);
        let is_new = before == 0;
        let rarity = self.balance.weapon_rarity(index);
        Some(Face {
            kind: self.tr("ware.weapon"),
            title: self.tr(&format!("weapon.{}", weapon.id)),
            effect: if is_new {
                self.tr(&format!("weapon.{}.effect", weapon.id))
            } else {
                self.changes(index, before, level)
            },
            picture: weapon_picture(self.balance, index),
            color: Class::Weapon.color(),
            pips: Some(Pips {
                before,
                after: level,
                most: weapon.highest_level(),
            }),
            partner: self.weapon_partner(index),
            is_new,
            glory: glory(rarity),
        })
    }

    fn evolution(&self, index: usize) -> Option<Face> {
        let weapon = self.balance.weapons.get(index)?;
        Some(Face {
            kind: self.tr("draft.super"),
            title: self.tr(&format!("weapon.{}.super", weapon.id)),
            effect: self.tr(&format!("weapon.{}.super.effect", weapon.id)),
            picture: weapon_picture(self.balance, index),
            color: GOLD,
            pips: None,
            partner: None,
            is_new: false,
            glory: 3,
        })
    }

    fn upgrade(&self, index: usize, level: u8) -> Option<Face> {
        let upgrade = self.balance.upgrades.list.get(index)?;
        let effect = self.tr(&format!("upgrade.{}.effect", upgrade.id));
        Some(Face {
            kind: self.tr(&format!("rarity.{}", upgrade.rarity.id())),
            title: self.tr(&format!("upgrade.{}", upgrade.id)),
            effect: fill_amounts(&effect, &self.balance.upgrade_numbers(upgrade)),
            picture: upgrade_picture(self.balance, index),
            color: Class::Upgrade(upgrade.rarity).color(),
            pips: Some(Pips {
                before: self.player.level_of(index),
                after: level,
                most: self.balance.upgrades.highest_level(upgrade),
            }),
            partner: self.upgrade_partner(&upgrade.id),
            is_new: self.player.level_of(index) == 0,
            glory: glory(upgrade.rarity),
        })
    }

    fn comfort(&self, id: &str, amount: &str, picture: &str) -> Face {
        Face {
            kind: self.tr("draft.comfort"),
            title: self.tr(&format!("draft.{id}")),
            effect: fill(&self.tr(&format!("draft.{id}.effect")), "n", amount),
            picture: picture.to_owned(),
            color: Class::Bottles.color(),
            pips: None,
            partner: None,
            is_new: false,
            glory: 0,
        }
    }
}

pub(super) fn face(
    root: &Gd<Node3D>,
    balance: &Balance,
    player: &Player,
    card: Card,
) -> Option<Face> {
    let writer = Writer {
        root,
        balance,
        player,
    };
    match card {
        Card::Weapon(index) => writer.weapon(index, 1),
        Card::WeaponLevel(index, level) => writer.weapon(index, level),
        Card::Evolution(index) => writer.evolution(index),
        Card::Upgrade(index, level) => writer.upgrade(index, level),
        Card::Heal => {
            let amount = format!("{:.0}", balance.growth.cards.heal);
            Some(writer.comfort("heal", &amount, "pills"))
        }
        Card::Bottles(count) => Some(writer.comfort("bottles", &count.to_string(), "sign_bottle")),
    }
}
