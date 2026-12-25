//! The weapon locker: what the first pensioner of a run brings along.

use game_data::Weapon;
use game_sim::{Ware, way_to};
use godot::prelude::*;

use super::{Desk, Done, Layout, PAPER, Page, SHELF, Set};
use crate::menus::tiles::{Look, Tile, buy, missing, price};
use crate::stats::facts;
use crate::texts::{condition, fill, short};
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const CELL: Vector2 = Vector2::new(163.0, 170.0);
const LEFT: f32 = 34.0;
const WIDTH: f32 = LEFT.mul_add(-2.0, PAPER.size.x);

pub(super) struct Rack {
    /// Those that come from somewhere else than a shop keep their place in the end.
    weapons: Vec<Weapon>,
}

fn look(desk: &Desk<'_>, weapon: &Weapon) -> Look {
    let profile = desk.progress.profile();
    let duty = profile.on_duty(desk.balance);
    if duty.is_some_and(|(_, own)| own.id == weapon.id) {
        Look::Chosen
    } else if weapon.price == 0 || profile.unlocked(desk.balance).contains(&weapon.id) {
        Look::Owned
    } else if weapon.price <= profile.bottles {
        Look::Affordable
    } else {
        Look::TooExpensive
    }
}

impl Rack {
    pub(super) fn new(desk: &Desk<'_>) -> Self {
        let mut weapons = desk.balance.weapons.clone();
        weapons.sort_by_key(|weapon| weapon.price);
        Self { weapons }
    }
}

impl Page for Rack {
    fn layout(&self) -> Layout {
        Layout {
            area: SHELF,
            cell: CELL,
            gap: 12.0,
        }
    }

    fn fill(&mut self, set: &mut Set, desk: &Desk<'_>) {
        let root = desk.root;
        let news = set.news.clone();
        set.grid.fill(self.weapons.len(), |cell, index| {
            let Some(weapon) = self.weapons.get(index) else {
                return theme::PAPER;
            };
            let look = look(desk, weapon);
            let tile = Tile {
                kind: "weapon",
                id: &weapon.id,
                title: root.tr(&format!("weapon.{}", weapon.id)),
                tag: match look {
                    Look::Chosen => root.tr("rack.packed"),
                    Look::Owned | Look::Locked => root.tr("rack.ready"),
                    Look::Affordable | Look::TooExpensive => price(root, weapon.price),
                },
                look,
                is_new: news.contains(&weapon.id),
            };
            tile.paint(cell, CELL)
        });
    }

    fn describe(&mut self, set: &mut Set, desk: &Desk<'_>, hit: bool) {
        let root = desk.root;
        let Some(weapon) = self.weapons.get(set.grid.selected()) else {
            return;
        };
        let look = look(desk, weapon);
        let profile = desk.progress.profile();
        let duty = profile.on_duty(desk.balance);
        let who = duty.map_or("", |(character, _)| character.id.as_str());
        set.podium.show(who, &weapon.id);
        let mut sheet = set.dossier.clear();
        let area = theme::rect(LEFT, 14.0, WIDTH, 60.0);
        Words::line(&mut sheet, (Font::Slab, 38, theme::RED), area)
            .with(&root.tr(&format!("weapon.{}", weapon.id)));
        let area = theme::rect(LEFT, 80.0, WIDTH, 84.0);
        Words::new(&mut sheet, (Font::Text, 28, theme::INK), area)
            .with(&root.tr(&format!("weapon.{}.effect", weapon.id)));
        theme::rule(&mut sheet, LEFT, 172.0, WIDTH);
        for (index, fact) in facts(desk.balance, weapon).iter().enumerate() {
            let top = many(index).mul_add(70.0, 186.0);
            let area = theme::rect(LEFT, top, WIDTH - 130.0, 30.0);
            Words::line(&mut sheet, (Font::Text, 24, theme::INK), area).with(&root.tr(fact.key));
            let amount = short(root, fact.amount);
            let area = theme::rect(LEFT + WIDTH - 130.0, top, 130.0, 30.0);
            Words::line(&mut sheet, (Font::Typewriter, 26, theme::INK), area)
                .right()
                .with(&amount);
            let area = theme::rect(LEFT, top + 34.0, WIDTH, 20.0);
            Meter::new(&mut sheet, area, theme::ORANGE).set(fact.share, fact.share);
        }
        theme::rule(&mut sheet, LEFT, 404.0, WIDTH);
        let mut note = |text: &GString, top: f32, color| {
            let area = theme::rect(LEFT, top, WIDTH, 100.0);
            Words::new(&mut sheet, (Font::Text, 26, color), area).with(text);
        };
        match look {
            Look::Affordable | Look::TooExpensive => {
                note(&root.tr("rack.price.text"), 416.0, theme::INK);
                if look == Look::TooExpensive {
                    let short = weapon.price.saturating_sub(profile.bottles);
                    note(&missing(root, short), 522.0, theme::RED);
                }
                if let Some(source) = way_to(desk.balance, &weapon.id) {
                    let way = condition(root, desk.balance, &source).to_string();
                    let text = fill(&root.tr("price.or"), "way", &way);
                    note(&text, 610.0, theme::FADED_INK);
                }
            }
            _ => note(&root.tr("rack.text"), 416.0, theme::FADED_INK),
        }
        if look == Look::Chosen {
            let area = theme::rect(150.0, 566.0, WIDTH - 210.0, 96.0);
            let text = root.tr("rack.packed");
            let mut stamp = theme::stamp(&mut sheet, &text, 44, theme::GREEN, area);
            if hit {
                theme::slam(&mut stamp);
            }
        }
        set.dossier.offer(
            match look {
                Look::Owned => Some(root.tr("rack.take")),
                Look::Affordable => Some(buy(root, "rack.buy", weapon.price)),
                _ => None,
            },
            None,
        );
    }

    fn confirm(&mut self, index: usize, desk: &mut Desk<'_>) -> Done {
        let Some(weapon) = self.weapons.get(index) else {
            return Done::Refused;
        };
        let (balance, id, look) = (desk.balance, &weapon.id, look(desk, weapon));
        let done = desk.progress.change(|profile| {
            if look == Look::Affordable {
                profile.buy(balance, Ware::Weapon, id)?;
            }
            // Whoever takes their own weapon has no other wish.
            let own = profile.on_duty(balance).is_some_and(|(character, _)| {
                character
                    .weapon
                    .as_ref()
                    .unwrap_or(&balance.pensioner.weapon)
                    == id
            });
            profile.choose_weapon(balance, if own { "" } else { id })
        });
        match (done, look) {
            (Ok(()), Look::Affordable) => Done::Bought,
            (Ok(()), Look::Owned) => Done::Chosen,
            _ => Done::Refused,
        }
    }

    fn favorite(&self, desk: &Desk<'_>) -> usize {
        let chosen = |weapon: &Weapon| look(desk, weapon) == Look::Chosen;
        self.weapons.iter().position(chosen).unwrap_or(0)
    }
}
