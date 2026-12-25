//! The coffee fund: deposit bottles buy weapons, gadgets, and upgrades that can appear from now on.

use game_sim::{Profile, Ware};
use godot::classes::{Label, ResourceLoader};
use godot::prelude::*;

use super::{Cue, Desk, Screen, Step, hint};
use crate::texts::{fill, fill_amounts};
use crate::ui::catalog::{Act, Catalog, Item, State, Tab};
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

/// Something for sale.
struct Goods {
    ware: Ware,
    id: String,
    price: u32,
    item: Item,
}

pub(crate) struct Shop {
    sheet: Sheet,
    title: Gd<Label>,
    catalog: Catalog,
    /// One list per tab, in the order of the tiles.
    goods: Vec<Vec<Goods>>,
    hint: IconText,
}

/// The model of an item. Those without their own one come in a crate.
fn picture(kind: &str, id: &str) -> String {
    let own = format!("{kind}_{id}");
    let path = format!("res://assets/models/{own}.glb");
    if ResourceLoader::singleton().exists(&path) {
        own
    } else {
        "crate".to_owned()
    }
}

/// Everything of a kind, from cheap to expensive.
fn shelf<'a>(
    desk: &Desk<'_>,
    (kind, ware): (&str, Ware),
    list: impl Iterator<Item = (&'a String, u32)>,
) -> Vec<Goods> {
    let root = desk.root;
    let balance = desk.balance;
    let profile = desk.progress.profile();
    let effect = |id: &String| {
        let text = root.tr(&format!("{kind}.{id}.effect"));
        let mut upgrades = balance.upgrades.list.iter();
        let upgrade = upgrades.find(|upgrade| ware == Ware::Upgrade && upgrade.id == *id);
        match upgrade {
            Some(upgrade) => fill_amounts(&text, &balance.upgrade_numbers(upgrade)),
            None => text,
        }
    };
    let mut shelf: Vec<Goods> = list
        .map(|(id, price)| {
            let state = if price == 0 || profile.bought.contains(id) {
                State::Owned
            } else if price > profile.bottles {
                State::Locked
            } else {
                State::Available
            };
            let stamp = match state {
                State::Owned if price == 0 => Some(root.tr("shop.ours")),
                State::Owned => Some(root.tr("shop.paid")),
                State::Locked | State::Available => None,
            };
            let tag = stamp
                .clone()
                .unwrap_or_else(|| fill(&root.tr("shop.price"), "n", &price.to_string()));
            let note = match state {
                State::Owned if price == 0 => root.tr("shop.standard"),
                State::Owned => root.tr("shop.thanks"),
                State::Available => fill(&root.tr("menu.price"), "n", &price.to_string()),
                State::Locked => {
                    let missing = price.saturating_sub(profile.bottles).to_string();
                    let text = fill(&root.tr("shop.missing"), "n", &price.to_string());
                    fill(&text, "missing", &missing)
                }
            };
            let item = Item {
                title: root.tr(&format!("{kind}.{id}")),
                text: effect(id),
                tag,
                note,
                state,
                stamp,
                model: Some(picture(kind, id)),
            };
            Goods {
                ware,
                id: id.clone(),
                price,
                item,
            }
        })
        .collect();
    shelf.sort_by_key(|goods| goods.price);
    shelf
}

fn goods(desk: &Desk<'_>) -> Vec<Vec<Goods>> {
    let weapons = desk.balance.weapons.iter();
    let gadgets = desk.balance.gadgets.iter();
    let upgrades = desk.balance.upgrades.list.iter();
    vec![
        shelf(
            desk,
            ("weapon", Ware::Weapon),
            weapons.map(|own| (&own.id, own.price)),
        ),
        shelf(
            desk,
            ("gadget", Ware::Gadget),
            gadgets.map(|own| (&own.id, own.price)),
        ),
        shelf(
            desk,
            ("upgrade", Ware::Upgrade),
            upgrades.map(|own| (&own.id, own.price)),
        ),
    ]
}

fn tabs(root: &Gd<Node3D>, goods: &[Vec<Goods>]) -> Vec<Tab> {
    let titles = ["shop.weapons", "shop.gadgets", "shop.upgrades"].map(|key| root.tr(key));
    let shelves = titles.into_iter().zip(goods);
    let tabs = shelves.map(|(title, shelf)| Tab {
        title,
        items: shelf.iter().map(|goods| goods.item.clone()).collect(),
    });
    tabs.collect()
}

impl Shop {
    pub(crate) fn new(desk: &Desk<'_>) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.66, Vector2::new(0.0, 70.0));
        let mut title = theme::label(Font::Slab, 58, theme::GOLD);
        theme::outline(&mut title, 14);
        theme::place(
            &mut sheet.page,
            &title,
            theme::rect(96.0, 30.0, 1730.0, 78.0),
        );
        let mut text = theme::label(Font::Text, 28, theme::PAPER);
        theme::outline(&mut text, 8);
        text.set_text(&root.tr("shop.text"));
        theme::place(
            &mut sheet.page,
            &text,
            theme::rect(96.0, 116.0, 1730.0, 44.0),
        );
        let goods = goods(desk);
        let catalog = Catalog::new(&sheet.page, tabs(root, &goods), root.tr("shop.buy"));
        let hint = hint(&mut sheet.page);
        let mut shop = Self {
            sheet,
            title,
            catalog,
            goods,
            hint,
        };
        shop.count(desk);
        shop
    }

    /// How much is left.
    fn count(&mut self, desk: &Desk<'_>) {
        let text = desk.root.tr("shop.title");
        let bottles = desk.progress.profile().bottles.to_string();
        self.title.set_text(&fill(&text, "n", &bottles));
    }

    fn buy(&mut self, desk: &mut Desk<'_>, tab: usize, index: usize) -> Option<()> {
        let goods = self.goods.get(tab)?.get(index)?;
        let balance = desk.balance;
        let paid = |profile: &mut Profile| profile.buy(balance, goods.ware, &goods.id);
        desk.progress.change(paid).ok()?;
        self.goods = self::goods(desk);
        self.catalog.refill(tabs(desk.root, &self.goods));
        self.count(desk);
        Some(())
    }
}

impl Screen for Shop {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_shop"), desk.device);
        if nav.back {
            return Step::Back;
        }
        match self.catalog.update(nav, desk.device) {
            Some(Act::Chose(tab, index)) => {
                let bought = self.buy(desk, tab, index).is_some();
                desk.cue = Some(if bought { Cue::Accept } else { Cue::Refuse });
            }
            Some(Act::Refused) => desk.cue = Some(Cue::Refuse),
            Some(Act::Moved) => desk.cue = Some(Cue::Move),
            None => {}
        }
        Step::Stay
    }
}
