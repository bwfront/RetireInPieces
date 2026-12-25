//! The weapon locker and the pockets: what the first pensioner of a run brings along.

use game_data::Balance;
use game_sim::{Profile, Refusal, Ware, way_to};
use godot::prelude::*;

use super::{Desk, Done, Layout, PAPER, Page, SHELF, Set};
use crate::menus::tiles::{Look, Tile, buy, missing, price};
use crate::stats::{Fact, facts, tricks};
use crate::texts::{condition, fill, short};
use crate::ui::goods;
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const CELL: Vector2 = Vector2::new(163.0, 170.0);
const LEFT: f32 = 34.0;
const WIDTH: f32 = LEFT.mul_add(-2.0, PAPER.size.x);

/// What lies in the locker.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Weapon,
    Gadget,
}

struct Thing {
    id: String,
    price: u32,
    facts: Vec<Fact>,
}

/// Everything of one kind.
pub(super) struct Rack {
    kind: Kind,
    /// The cheapest first.
    things: Vec<Thing>,
}

impl Kind {
    /// The first part of the names of texts and models.
    const fn name(self) -> &'static str {
        match self {
            Self::Weapon => "weapon",
            Self::Gadget => "gadget",
        }
    }

    const fn ware(self) -> Ware {
        match self {
            Self::Weapon => Ware::Weapon,
            Self::Gadget => Ware::Gadget,
        }
    }

    /// The first part of the names of texts that differ.
    const fn place(self) -> &'static str {
        match self {
            Self::Weapon => "rack",
            Self::Gadget => "pocket",
        }
    }

    /// The one that comes along on the next run.
    fn packed(self, desk: &Desk<'_>) -> Option<String> {
        let profile = desk.progress.profile();
        match self {
            Self::Weapon => {
                let duty = profile.on_duty(desk.balance);
                duty.map(|(_, weapon)| weapon.id.clone())
            }
            Self::Gadget => {
                let gadget = profile.pocketed(desk.balance);
                gadget.map(|gadget| gadget.id.clone())
            }
        }
    }
}

/// Whoever takes what they have anyway has no other wish.
fn pack(profile: &mut Profile, balance: &Balance, kind: Kind, id: &str) -> Result<(), Refusal> {
    match kind {
        Kind::Weapon => {
            let own = profile.on_duty(balance).is_some_and(|(character, _)| {
                let own = character.weapon.as_ref();
                own.unwrap_or(&balance.pensioner.weapon) == id
            });
            profile.choose_weapon(balance, if own { "" } else { id })
        }
        Kind::Gadget => {
            let own = balance.pensioner.gadget == id;
            profile.choose_gadget(balance, if own { "" } else { id })
        }
    }
}

impl Rack {
    fn new(kind: Kind, mut things: Vec<Thing>) -> Self {
        things.sort_by_key(|thing| thing.price);
        Self { kind, things }
    }

    pub(super) fn weapons(desk: &Desk<'_>) -> Self {
        let balance = desk.balance;
        let things = balance.weapons.iter().map(|weapon| Thing {
            id: weapon.id.clone(),
            price: weapon.price,
            facts: facts(balance, weapon).to_vec(),
        });
        Self::new(Kind::Weapon, things.collect())
    }

    pub(super) fn gadgets(desk: &Desk<'_>) -> Self {
        let balance = desk.balance;
        let things = balance.gadgets.iter().map(|gadget| Thing {
            id: gadget.id.clone(),
            price: gadget.price,
            facts: tricks(balance, gadget),
        });
        Self::new(Kind::Gadget, things.collect())
    }

    fn look(&self, desk: &Desk<'_>, thing: &Thing) -> Look {
        let profile = desk.progress.profile();
        if self.kind.packed(desk).as_ref() == Some(&thing.id) {
            Look::Chosen
        } else if thing.price == 0 || profile.unlocked(desk.balance).contains(&thing.id) {
            Look::Owned
        } else if thing.price <= profile.bottles {
            Look::Affordable
        } else {
            Look::TooExpensive
        }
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
        let (kind, place) = (self.kind.name(), self.kind.place());
        set.grid.fill(self.things.len(), |cell, index| {
            let Some(thing) = self.things.get(index) else {
                return theme::PAPER;
            };
            let look = self.look(desk, thing);
            let tile = Tile {
                kind,
                id: &thing.id,
                title: root.tr(&format!("{kind}.{}", thing.id)),
                tag: match look {
                    Look::Chosen => root.tr("rack.packed"),
                    Look::Owned | Look::Locked => root.tr(&format!("{place}.ready")),
                    Look::Affordable | Look::TooExpensive => price(root, thing.price),
                },
                look,
                strip: None,
                is_new: news.contains(&thing.id),
            };
            tile.paint(cell, CELL)
        });
    }

    fn describe(&mut self, set: &mut Set, desk: &Desk<'_>, hit: bool) {
        let root = desk.root;
        let Some(thing) = self.things.get(set.grid.selected()) else {
            return;
        };
        let look = self.look(desk, thing);
        let (kind, place) = (self.kind.name(), self.kind.place());
        let profile = desk.progress.profile();
        match self.kind {
            Kind::Weapon => {
                let duty = profile.on_duty(desk.balance);
                let who = duty.map_or("", |(character, _)| character.id.as_str());
                set.podium.show(who, &thing.id);
            }
            Kind::Gadget => set.podium.exhibit(&goods::model(kind, &thing.id)),
        }
        let mut sheet = set.dossier.clear();
        let area = theme::rect(LEFT, 14.0, WIDTH, 60.0);
        Words::line(&mut sheet, (Font::Slab, 38, theme::RED), area)
            .with(&root.tr(&format!("{kind}.{}", thing.id)));
        let area = theme::rect(LEFT, 80.0, WIDTH, 84.0);
        Words::new(&mut sheet, (Font::Text, 28, theme::INK), area).with(&goods::effect(
            root,
            desk.balance,
            &thing.id,
        ));
        theme::rule(&mut sheet, LEFT, 172.0, WIDTH);
        for (index, fact) in thing.facts.iter().enumerate() {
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
                note(&root.tr(&format!("{place}.price.text")), 416.0, theme::INK);
                if look == Look::TooExpensive {
                    let short = thing.price.saturating_sub(profile.bottles);
                    note(&missing(root, short), 522.0, theme::RED);
                }
                if let Some(source) = way_to(desk.balance, &thing.id) {
                    let way = condition(root, desk.balance, &source).to_string();
                    let text = fill(&root.tr("price.or"), "way", &way);
                    note(&text, 610.0, theme::FADED_INK);
                }
            }
            _ => note(&root.tr(&format!("{place}.text")), 416.0, theme::FADED_INK),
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
                Look::Affordable => Some(buy(root, "rack.buy", thing.price)),
                _ => None,
            },
            None,
        );
    }

    fn confirm(&mut self, index: usize, desk: &mut Desk<'_>) -> Done {
        let Some(thing) = self.things.get(index) else {
            return Done::Refused;
        };
        let (balance, id, look) = (desk.balance, &thing.id, self.look(desk, thing));
        let kind = self.kind;
        let done = desk.progress.change(|profile| {
            if look == Look::Affordable {
                profile.buy(balance, kind.ware(), id)?;
            }
            pack(profile, balance, kind, id)
        });
        match (done, look) {
            (Ok(()), Look::Affordable) => Done::Bought,
            (Ok(()), Look::Owned) => Done::Chosen,
            _ => Done::Refused,
        }
    }

    fn favorite(&self, desk: &Desk<'_>) -> usize {
        let chosen = |thing: &Thing| self.look(desk, thing) == Look::Chosen;
        self.things.iter().position(chosen).unwrap_or(0)
    }
}
