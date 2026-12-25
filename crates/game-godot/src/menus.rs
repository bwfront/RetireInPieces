//! The choices between the trips: destination, care level, and what to buy for deposit bottles.

use game_data::Balance;
use game_sim::{Destination, Ending, Run};
use godot::prelude::*;

use crate::cards::{Card, Cards};
use crate::settings::Save;
use crate::texts::fill;

/// Goods in the shop at the same time.
const GOODS: usize = 3;

/// What the cards on the screen mean.
pub(crate) enum Menu {
    /// One per card. `None` goes home.
    Destinations(Vec<Option<usize>>),
    /// IDs and prices. The card after the last one leaves the shop.
    Shop(Vec<(String, u32)>),
}

/// What stands on the card of a destination.
fn describe(root: &Gd<Node3D>, run: &Run, destination: Destination, level: usize) -> GString {
    let plan = &run.balance().run;
    let objective = run.balance().objectives.get(destination.objective);
    let task = objective.map(|objective| root.tr(&format!("task.{}", objective.id)).to_string());
    let mut lines = vec![task.unwrap_or_default(), String::new()];
    let condition = destination.condition;
    if let Some(condition) = condition.and_then(|index| plan.conditions.get(index)) {
        lines.push(root.tr(&format!("condition.{}", condition.id)).to_string());
        let effect = root.tr(&format!("condition.{}.text", condition.id));
        lines.extend([effect.to_string(), String::new()]);
    }
    if let Some(reward) = plan.rewards.get(destination.reward) {
        let goods = root.tr(&format!("reward.{}", reward.id)).to_string();
        lines.push(fill(&root.tr("menu.reward"), "reward", &goods).to_string());
    }
    let bottles = run.bottles(destination, level).to_string();
    lines.push(fill(&root.tr("menu.bottles"), "n", &bottles).to_string());
    GString::from(lines.join("\n").as_str())
}

/// "Level 4: Retire at 67"
pub(crate) fn level_name(root: &Gd<Node3D>, balance: &Balance, level: usize) -> GString {
    let id = balance.run.care_levels.get(level).map(|level| &level.id);
    let name = id.map(|id| root.tr(&format!("level.{id}")).to_string());
    let text = fill(&root.tr("menu.level"), "n", &(level + 1).to_string());
    fill(&text, "name", &name.unwrap_or_default())
}

/// Shows what the care level changes. Call it whenever another one is selected.
pub(crate) fn show_level(root: &Gd<Node3D>, run: &Run, cards: &mut Cards) {
    let level = cards.level();
    for (index, destination) in run.destinations().iter().enumerate() {
        cards.set_text(index, &describe(root, run, *destination, level));
    }
    let levels = &run.balance().run.care_levels;
    let Some(care) = levels.get(level) else {
        return;
    };
    let mut lines = vec![root.tr(&format!("level.{}.text", care.id)).to_string()];
    let mut notes = Vec::new();
    if care.offers > 0 {
        let offers = care.offers.to_string();
        notes.push(fill(&root.tr("menu.level_offers"), "n", &offers).to_string());
    }
    if level + 1 == run.open_levels() && run.open_levels() < levels.len() {
        let next = (level + 2).to_string();
        notes.push(fill(&root.tr("menu.level_opens"), "n", &next).to_string());
    }
    lines.push(notes.join("  "));
    let text = GString::from(lines.join("\n").as_str());
    cards.describe_level(&level_name(root, run.balance(), level), &text);
}

pub(crate) fn destinations(root: &Gd<Node3D>, run: &Run, level: usize) -> (Menu, Cards) {
    let mut votes = Vec::new();
    let mut cards = Vec::new();
    for (index, destination) in run.destinations().iter().enumerate() {
        let district = run.balance().town.districts.get(destination.district);
        let title = district.map(|district| root.tr(&format!("district.{}", district.id)));
        votes.push(Some(index));
        cards.push(Card {
            title: title.unwrap_or_default(),
            text: GString::new(),
            locked: false,
        });
    }
    if run.trips() > 0 {
        let bottles = run.team().score.bottles.to_string();
        votes.push(None);
        cards.push(Card {
            title: root.tr("menu.go_home"),
            text: fill(&root.tr("menu.go_home.text"), "n", &bottles),
            locked: false,
        });
    }
    let title = root.tr("menu.choose_destination");
    let title = fill(&title, "n", &(run.trips() + 1).to_string());
    let title = fill(&title, "all", &run.balance().run.missions.to_string());
    let mut cards = Cards::new(&mut root.clone(), &title, &cards, 0);
    let levels = run.balance().run.care_levels.len();
    cards.add_dial(levels, run.open_levels(), level);
    show_level(root, run, &mut cards);
    (Menu::Destinations(votes), cards)
}

/// The cheapest things nobody has paid for yet.
fn goods(balance: &Balance, save: &Save) -> Vec<(String, u32, &'static str)> {
    let weapons = balance.weapons.iter();
    let weapons = weapons.map(|weapon| (&weapon.id, weapon.price, "weapon"));
    let upgrades = balance.upgrades.list.iter();
    let upgrades = upgrades.map(|upgrade| (&upgrade.id, upgrade.price, "upgrade"));
    let gadgets = balance.gadgets.iter();
    let gadgets = gadgets.map(|gadget| (&gadget.id, gadget.price, "gadget"));
    let mut found: Vec<_> = weapons
        .chain(gadgets)
        .chain(upgrades)
        .filter(|(id, price, _)| *price > 0 && !save.unlocked.contains(id))
        .map(|(id, price, kind)| (id.clone(), price, kind))
        .collect();
    found.sort_by_key(|(_, price, _)| *price);
    found.truncate(GOODS);
    found
}

pub(crate) fn shop(
    root: &Gd<Node3D>,
    balance: &Balance,
    save: &Save,
    ending: Option<Ending>,
) -> (Menu, Cards) {
    let goods = goods(balance, save);
    let mut cards: Vec<Card> = goods
        .iter()
        .map(|(id, price, kind)| {
            let effect = root.tr(&format!("{kind}.{id}.effect")).to_string();
            let price_text = fill(&root.tr("menu.price"), "n", &price.to_string());
            let mut lines = vec![effect, String::new(), price_text.to_string()];
            let locked = *price > save.bottles;
            if locked {
                lines.push(root.tr("menu.too_expensive").to_string());
            }
            Card {
                title: root.tr(&format!("{kind}.{id}")),
                text: GString::from(lines.join("\n").as_str()),
                locked,
            }
        })
        .collect();
    cards.push(Card {
        title: root.tr("menu.leave_shop"),
        text: root.tr("menu.leave_shop.text"),
        locked: false,
    });
    let title = root.tr(match ending {
        Some(Ending::Finished) => "menu.run_finished",
        Some(Ending::WentHome) => "menu.run_went_home",
        Some(Ending::Lost) => "menu.run_lost",
        None => "menu.shop",
    });
    let title = fill(&title, "n", &save.bottles.to_string());
    let last = cards.len().saturating_sub(1);
    let shown = Cards::new(&mut root.clone(), &title, &cards, last);
    let prices = goods.into_iter().map(|(id, price, _)| (id, price));
    (Menu::Shop(prices.collect()), shown)
}
