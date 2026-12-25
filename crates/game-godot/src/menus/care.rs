//! The care plan: what a pensioner takes along for good, as long as there is a slot for it.

use game_data::Perk;
use game_sim::{Refusal, Topic, Ware};
use godot::classes::{Control, Panel, StyleBoxFlat};
use godot::prelude::*;

use super::tiles::{Look, buy, missing, price};
use super::{Cue, Desk, Screen, Step, hint};
use crate::device::Device;
use crate::texts::{condition, fill, fill_amounts};
use crate::ui::dossier::Dossier;
use crate::ui::grid::{Act, Grid, Layout};
use crate::ui::header::Header;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;
use crate::ui::{goods, many};

const SLOTS_TOP: f32 = 172.0;
const SLOT_HEIGHT: f32 = 142.0;
const SLOT_GAP: f32 = 16.0;
const LEFT: f32 = 96.0;
const WIDTH: f32 = 1728.0;
const CELL: Vector2 = Vector2::new(140.0, 196.0);
const SHELF: Rect2 = Rect2::new(Vector2::new(LEFT, 348.0), Vector2::new(1064.0, 624.0));
const PAPER: Rect2 = Rect2::new(Vector2::new(1200.0, 340.0), Vector2::new(624.0, 646.0));
const EDGE: f32 = 32.0;
const ROOM: f32 = EDGE.mul_add(-2.0, PAPER.size.x);

pub(crate) struct Care {
    sheet: Sheet,
    header: Header,
    /// The slots at the top.
    row: Gd<Control>,
    grid: Grid,
    dossier: Dossier,
    news: Vec<String>,
    hint: IconText,
    unseen: bool,
}

/// What the player has of a perk.
struct State {
    /// 0 for nothing.
    level: usize,
    equipped: bool,
    look: Look,
    /// The price of the next level, unless there is none or it needs a higher rank.
    price: Option<u32>,
}

fn state(desk: &Desk<'_>, perk: &Perk) -> State {
    let profile = desk.progress.profile();
    let level = profile.perks.get(&perk.id).copied().unwrap_or(0);
    let equipped = profile.equipped.contains(&perk.id);
    let open = perk.rank <= profile.rank(desk.balance).0;
    let price = perk.levels.get(level).map(|level| level.price);
    let affordable = price.is_some_and(|price| price <= profile.bottles);
    let look = match (equipped, level, open) {
        (true, ..) => Look::Chosen,
        (_, 1.., _) => Look::Owned,
        (.., false) => Look::Locked,
        _ if affordable => Look::Affordable,
        _ => Look::TooExpensive,
    };
    State {
        level,
        equipped,
        look,
        price: price.filter(|_| open),
    }
}

/// One dot per level, the bought ones filled.
fn pips(parent: &mut Gd<Control>, middle: Vector2, size: f32, (level, all): (usize, usize)) {
    let width = many(all).mul_add(size + 6.0, -6.0);
    for index in 0..all {
        let color = if index < level {
            theme::ORANGE
        } else {
            theme::OLD_PAPER
        };
        let mut look = theme::surface(color, 20);
        look.set_border_width_all(3);
        let left = many(index).mul_add(size + 6.0, width.mul_add(-0.5, middle.x));
        let area = theme::rect(left, size.mul_add(-0.5, middle.y), size, size);
        theme::place(parent, &theme::panel(&look), area);
    }
}

fn slot(row: &mut Gd<Control>, area: Rect2, look: &Gd<StyleBoxFlat>) -> Gd<Control> {
    let panel: Gd<Panel> = theme::panel(look);
    theme::place(row, &panel, area);
    panel.upcast()
}

/// The slots of the care plan: filled, free, and those that somebody has to earn.
fn plan(desk: &Desk<'_>, row: &mut Gd<Control>, hit: Option<&str>) {
    let root = desk.root;
    let profile = desk.progress.profile();
    let balance = desk.balance;
    let all = balance.perks.most_slots.max(1);
    let open = profile.slots(balance);
    let ways = profile.ways_to_slots(balance);
    let width = (WIDTH + SLOT_GAP) / many(all) - SLOT_GAP;
    let picture = theme::rect(16.0, 13.0, 116.0, 116.0);
    let words = |top: f32, height: f32| theme::rect(146.0, top, width - 162.0, height);
    for index in 0..all {
        let left = many(index).mul_add(width + SLOT_GAP, LEFT);
        let area = theme::rect(left, SLOTS_TOP, width, SLOT_HEIGHT);
        let mut perks = balance.perks.list.iter();
        let id = profile.equipped.get(index).filter(|_| index < open);
        let perk = id.and_then(|id| perks.find(|perk| perk.id == *id));
        if let Some(perk) = perk {
            let mut look = theme::paper();
            look.set_bg_color(Look::Chosen.color());
            look.set_border_width_all(5);
            look.set_border_color(theme::GOLD);
            let mut slot = slot(row, area, &look);
            goods::picture(&mut slot, picture, "perk", &perk.id);
            Words::new(&mut slot, (Font::Slab, 27, theme::INK), words(14.0, 76.0))
                .level()
                .with(&root.tr(&format!("perk.{}", perk.id)));
            let level = state(desk, perk).level;
            let shift = many(perk.levels.len()) * 14.0;
            let middle = Vector2::new(146.0 + shift, 112.0);
            pips(&mut slot, middle, 22.0, (level, perk.levels.len()));
            if hit == Some(perk.id.as_str()) {
                slot.set_pivot_offset(area.size * 0.5);
                theme::slam(&mut slot);
            }
        } else if index < open {
            let mut look = theme::surface(Color::from_rgba(1.0, 0.95, 0.85, 0.16), 8);
            look.set_border_width_all(4);
            look.set_border_color(theme::OLD_PAPER);
            let mut slot = slot(row, area, &look);
            let mut plus = theme::image(&mut slot, "sign_slot", picture.grow(-14.0));
            plus.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.6));
            Words::new(
                &mut slot,
                (Font::Slab, 27, theme::PAPER),
                words(14.0, 114.0),
            )
            .level()
            .outlined(8)
            .with(&root.tr("care.free_slot"));
        } else {
            let look = theme::surface(Color::from_rgba(0.1, 0.05, 0.09, 0.75), 8);
            let mut slot = slot(row, area, &look);
            theme::image(&mut slot, "sign_lock", picture.grow(-20.0));
            let way = ways.get(index.saturating_sub(open));
            let way = way.map(|source| condition(root, balance, source).to_string());
            let text = fill(
                &root.tr("care.locked_slot"),
                "way",
                &way.unwrap_or_default(),
            );
            Words::new(
                &mut slot,
                (Font::Text, 25, theme::PAPER),
                words(10.0, 122.0),
            )
            .level()
            .with(&text);
        }
    }
}

fn paint(cell: &mut Gd<Control>, desk: &Desk<'_>, perk: &Perk, is_new: bool) -> Color {
    let state = state(desk, perk);
    let root = desk.root;
    let mut icon = theme::image(
        cell,
        &format!("perk_{}", perk.id),
        theme::rect(10.0, 6.0, 120.0, 120.0),
    );
    let tag = match state.look {
        Look::Chosen => root.tr("care.equipped"),
        Look::Owned => root.tr("care.owned"),
        Look::Affordable | Look::TooExpensive => price(root, state.price.unwrap_or(0)),
        Look::Locked => {
            icon.set_modulate(Color::from_rgba(0.16, 0.12, 0.14, 0.7));
            theme::image(cell, "sign_lock", theme::rect(42.0, 38.0, 56.0, 56.0));
            fill(&root.tr("care.rank"), "n", &perk.rank.to_string())
        }
    };
    let middle = Vector2::new(CELL.x * 0.5, 142.0);
    pips(cell, middle, 18.0, (state.level, perk.levels.len()));
    let area = theme::rect(2.0, 156.0, CELL.x - 4.0, 36.0);
    IconText::new(cell, 21, theme::INK, area).set(&tag, Device::Keyboard);
    if is_new {
        theme::badge(cell, Vector2::new(CELL.x - 12.0, 14.0), 46.0);
    }
    state.look.color()
}

impl Care {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let profile = desk.progress.profile();
        let mut sheet = Sheet::new(root, 0.74, Vector2::new(0.0, 70.0));
        let header = Header::new(
            &mut sheet,
            &root.tr("care.title"),
            &root.tr("care.text"),
            profile.bottles,
        );
        let page = &mut sheet.page;
        let row = Control::new_alloc();
        theme::place(page, &row, Rect2::default());
        let layout = Layout {
            area: SHELF,
            cell: CELL,
            gap: 14.0,
        };
        let mut grid = Grid::new(page, layout);
        grid.select(cursor);
        let dossier = Dossier::new(page, PAPER);
        let hint = hint(page);
        let mut care = Self {
            sheet,
            header,
            row,
            grid,
            dossier,
            news: profile.news(desk.balance, Topic::Perks),
            hint,
            unseen: true,
        };
        care.fill(desk, None);
        care.describe(desk);
        care
    }

    /// Shows everything again. The perk with the ID `hit` falls into its slot.
    fn fill(&mut self, desk: &Desk<'_>, hit: Option<&str>) {
        for mut old in self.row.get_children().iter_shared() {
            old.queue_free();
        }
        plan(desk, &mut self.row, hit);
        let perks = &desk.balance.perks.list;
        let news = &self.news;
        self.grid.fill(perks.len(), |cell, index| {
            perks.get(index).map_or(theme::PAPER, |perk| {
                let is_new = news.iter().any(|name| {
                    let name = name.split_once(':').map(|(id, _)| id);
                    name == Some(perk.id.as_str())
                });
                paint(cell, desk, perk, is_new)
            })
        });
    }

    fn describe(&mut self, desk: &Desk<'_>) {
        let root = desk.root;
        let Some(perk) = desk.balance.perks.list.get(self.grid.selected()) else {
            return;
        };
        let state = state(desk, perk);
        let id = &perk.id;
        let mut sheet = self.dossier.clear();
        let area = theme::rect(EDGE - 6.0, 14.0, 128.0, 128.0);
        goods::picture(&mut sheet, area, "perk", id);
        let area = theme::rect(EDGE + 138.0, 14.0, ROOM - 138.0, 84.0);
        Words::new(&mut sheet, (Font::Slab, 36, theme::RED), area)
            .level()
            .with(&root.tr(&format!("perk.{id}")));
        let count = perk.levels.len();
        let middle = Vector2::new(many(count).mul_add(17.0, EDGE + 138.0), 122.0);
        pips(&mut sheet, middle, 28.0, (state.level, count));
        theme::rule(&mut sheet, EDGE, 152.0, ROOM);
        let text = |level: usize| {
            let level = perk.levels.get(level).or_else(|| perk.levels.last());
            let numbers = level.map_or_else(Vec::new, |level| level.effect.numbers());
            fill_amounts(&root.tr(&format!("perk.{id}.effect")), &numbers)
        };
        let area = theme::rect(EDGE, 162.0, ROOM, 164.0);
        Words::new(&mut sheet, (Font::Text, 28, theme::INK), area)
            .with(&text(state.level.saturating_sub(1)));
        let more = state.level > 0 && state.level < count;
        if more {
            theme::rule(&mut sheet, EDGE, 332.0, ROOM);
            let next = (state.level + 1).to_string();
            let area = theme::rect(EDGE, 338.0, ROOM, 30.0);
            Words::line(&mut sheet, (Font::Typewriter, 22, theme::FADED_INK), area).with(&fill(
                &root.tr("care.next_level"),
                "n",
                &next,
            ));
            let area = theme::rect(EDGE, 370.0, ROOM, 116.0);
            Words::new(&mut sheet, (Font::Text, 23, theme::GREEN), area).with(&text(state.level));
        }
        let profile = desk.progress.profile();
        let short = state.price.unwrap_or(0).saturating_sub(profile.bottles);
        let note = if state.look == Look::Locked {
            let mut ranks = desk.balance.career.ranks.iter();
            let rank = ranks.nth(perk.rank.saturating_sub(1));
            let rank = rank.map(|rank| root.tr(&format!("rank.{}", rank.id)).to_string());
            let text = fill(&root.tr("career.rank"), "n", &perk.rank.to_string());
            let text = fill(&text, "name", &rank.unwrap_or_default()).to_string();
            Some(fill(&root.tr("price.needs"), "way", &text))
        } else if state.price.is_some() && short > 0 {
            Some(missing(root, short))
        } else if state.level == 0 && profile.equipped.len() >= profile.slots(desk.balance) {
            Some(root.tr("care.full"))
        } else {
            None
        };
        if let Some(text) = note {
            // Above the buttons, of which there may be one.
            let top = if state.level > 0 { 486.0 } else { 420.0 };
            let area = theme::rect(EDGE, top, ROOM, 72.0);
            Words::new(&mut sheet, (Font::Text, 26, theme::RED), area)
                .level()
                .with(&text);
        }
        let affordable = state.price.filter(|_| short == 0);
        let improve = affordable.map(|price| {
            let key = if state.level == 0 {
                "care.buy"
            } else {
                "care.improve"
            };
            buy(root, key, price)
        });
        if state.level == 0 {
            self.dossier.offer(improve, None);
        } else {
            let confirm = if state.equipped {
                root.tr("care.remove")
            } else {
                root.tr("care.equip")
            };
            self.dossier.offer(Some(confirm), improve);
        }
    }

    /// Buys the next level of the selected perk.
    fn improve(&mut self, desk: &mut Desk<'_>) -> Cue {
        let balance = desk.balance;
        let Some(perk) = balance.perks.list.get(self.grid.selected()) else {
            return Cue::Refuse;
        };
        let id = &perk.id;
        let paid = desk
            .progress
            .change(|profile| profile.buy(balance, Ware::Perk, id));
        if paid.is_err() {
            return Cue::Refuse;
        }
        self.header.pay(desk.progress.profile().bottles);
        self.fill(desk, Some(id));
        self.describe(desk);
        Cue::Buy
    }

    /// Puts the selected perk into a slot, or takes it out.
    fn swap(&mut self, desk: &mut Desk<'_>) -> Cue {
        let balance = desk.balance;
        let Some(perk) = balance.perks.list.get(self.grid.selected()) else {
            return Cue::Refuse;
        };
        let state = state(desk, perk);
        if state.level == 0 {
            return self.improve(desk);
        }
        let id = &perk.id;
        let done = desk.progress.change(|profile| {
            if state.equipped {
                profile.unequip(id);
                return Ok::<_, Refusal>(());
            }
            profile.equip(balance, id)
        });
        if done.is_err() {
            // The slots shake their heads.
            theme::shake(&mut self.row);
            return Cue::Refuse;
        }
        self.fill(desk, Some(id));
        self.describe(desk);
        if state.equipped {
            Cue::Back
        } else {
            Cue::Accept
        }
    }
}

impl Screen for Care {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_care"), desk.device);
        self.header.update(nav.seconds);
        if nav.back {
            return Step::Back;
        }
        if std::mem::take(&mut self.unseen) {
            let balance = desk.balance;
            desk.progress
                .change(|profile| profile.look_at(balance, Topic::Perks));
        }
        let (confirm, extra) = self.dossier.update(nav, desk.device);
        let act = self.grid.update(nav);
        if act == Some(Act::Moved) {
            self.describe(desk);
            desk.cue = Some(Cue::Move);
        } else if confirm || act == Some(Act::Chose) {
            desk.cue = Some(self.swap(desk));
        } else if extra {
            desk.cue = Some(self.improve(desk));
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.grid.selected()
    }
}
