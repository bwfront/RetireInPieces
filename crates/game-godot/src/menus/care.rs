//! The care plan: small things that make every run a little easier, for good.

use game_data::Perk;
use game_sim::{Topic, Ware};
use godot::classes::Control;
use godot::prelude::*;

use super::tiles::{Look, buy, missing, price};
use super::{Cue, Desk, Screen, Step, hint};
use crate::device::Device;
use crate::texts::{fill, fill_amounts};
use crate::ui::dossier::Dossier;
use crate::ui::goods;
use crate::ui::grid::{Act, Grid, Layout};
use crate::ui::header::Header;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const LEFT: f32 = 96.0;
const CELL: Vector2 = Vector2::new(166.0, 186.0);
const SHELF: Rect2 = Rect2::new(Vector2::new(LEFT, 184.0), Vector2::new(1070.0, 788.0));
const PAPER: Rect2 = Rect2::new(Vector2::new(1200.0, 184.0), Vector2::new(624.0, 802.0));
const EDGE: f32 = 32.0;
const ROOM: f32 = EDGE.mul_add(-2.0, PAPER.size.x);

pub(crate) struct Care {
    sheet: Sheet,
    header: Header,
    grid: Grid,
    dossier: Dossier,
    news: Vec<String>,
    hint: IconText,
    unseen: bool,
}

/// What the player has of a perk.
struct State {
    /// 0 for nothing.
    level: u8,
    look: Look,
    /// The price of the next level, unless there is none or it needs a higher rank.
    price: Option<u32>,
}

fn state(desk: &Desk<'_>, perk: &Perk) -> State {
    let profile = desk.progress.profile();
    let level = profile.perks.get(&perk.id).copied().unwrap_or(0);
    let open = perk.rank <= profile.rank(desk.balance).0;
    let price = perk.price_after(level);
    let look = match price {
        None => Look::Chosen,
        Some(_) if !open => Look::Locked,
        Some(price) if price <= profile.bottles => Look::Affordable,
        Some(_) if level > 0 => Look::Owned,
        Some(_) => Look::TooExpensive,
    };
    State {
        level,
        look,
        price: price.filter(|_| open),
    }
}

/// One dot per level, the bought ones filled.
fn pips(parent: &mut Gd<Control>, middle: Vector2, room: f32, (level, all): (u8, u8)) {
    let step = (room / f32::from(all.max(1))).min(24.0);
    let size = step * 0.78;
    let first = step.mul_add(f32::from(all) * -0.5, middle.x);
    for index in 0..all {
        let color = if index < level {
            theme::ORANGE
        } else {
            theme::OLD_PAPER
        };
        let mut look = theme::surface(color, 12);
        look.set_border_width_all(2);
        let left = f32::from(index).mul_add(step, first);
        let area = theme::rect(left, size.mul_add(-0.5, middle.y), size, size);
        theme::place(parent, &theme::panel(&look), area);
    }
}

fn paint(cell: &mut Gd<Control>, desk: &Desk<'_>, perk: &Perk, is_new: bool) -> Color {
    let state = state(desk, perk);
    let root = desk.root;
    let area = theme::rect(20.0, 8.0, CELL.x - 40.0, 116.0);
    let mut icon = Control::new_alloc();
    theme::place(cell, &icon, Rect2::default());
    goods::picture(&mut icon, area, "perk", &perk.id);
    let tag = match (state.look, state.price) {
        (Look::Locked, _) => {
            icon.set_modulate(Color::from_rgba(0.16, 0.12, 0.14, 0.7));
            theme::image(cell, "sign_lock", theme::rect(55.0, 38.0, 56.0, 56.0));
            fill(&root.tr("care.rank"), "n", &perk.rank.to_string())
        }
        (_, Some(bottles)) => price(root, bottles),
        (_, None) => root.tr("care.complete"),
    };
    if !perk.is_special() {
        let middle = Vector2::new(CELL.x * 0.5, 133.0);
        pips(cell, middle, CELL.x - 20.0, (state.level, perk.levels));
    }
    let area = theme::rect(2.0, 146.0, CELL.x - 4.0, 36.0);
    IconText::new(cell, 23, theme::INK, area).set(&tag, Device::Keyboard);
    if perk.is_special() {
        let mut strip = theme::surface(theme::GOLD, 4);
        strip.set_border_width_all(0);
        let area = theme::rect(8.0, 128.0, CELL.x - 16.0, 8.0);
        theme::place(cell, &theme::panel(&strip), area);
    }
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
            grid,
            dossier,
            news: profile.news(desk.balance, Topic::Perks),
            hint,
            unseen: true,
        };
        care.fill(desk);
        care.describe(desk);
        care
    }

    fn fill(&mut self, desk: &Desk<'_>) {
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
        let area = theme::rect(EDGE + 140.0, 14.0, ROOM - 280.0, 250.0);
        goods::picture(&mut sheet, area, "perk", id);
        let area = theme::rect(EDGE, 268.0, ROOM, 62.0);
        Words::line(&mut sheet, (Font::Slab, 40, theme::RED), area)
            .centered()
            .with(&root.tr(&format!("perk.{id}")));
        if !perk.is_special() {
            let middle = Vector2::new(PAPER.size.x * 0.5, 352.0);
            pips(&mut sheet, middle, ROOM, (state.level, perk.levels));
        }
        theme::rule(&mut sheet, EDGE, 376.0, ROOM);
        let text = |level: u8| {
            let mut numbers = perk.effect.numbers_of(level);
            // Several levels together are never even.
            let percent = numbers.iter_mut();
            for (_, number) in percent.filter(|(name, _)| name.ends_with("_percent")) {
                *number = number.round();
            }
            fill_amounts(&root.tr(&format!("perk.{id}.effect")), &numbers)
        };
        let now = state.level.max(1);
        let color = if state.level > 0 {
            theme::INK
        } else {
            theme::GREEN
        };
        let area = theme::rect(EDGE, 386.0, ROOM, 110.0);
        Words::new(&mut sheet, (Font::Text, 30, color), area).with(&text(now));
        if state.level > 0 && state.level < perk.levels {
            theme::rule(&mut sheet, EDGE, 500.0, ROOM);
            let next = (state.level + 1).to_string();
            let area = theme::rect(EDGE, 508.0, ROOM, 30.0);
            Words::line(&mut sheet, (Font::Typewriter, 22, theme::FADED_INK), area).with(&fill(
                &root.tr("care.next_level"),
                "n",
                &next,
            ));
            let area = theme::rect(EDGE, 540.0, ROOM, 106.0);
            Words::new(&mut sheet, (Font::Text, 30, theme::GREEN), area)
                .with(&text(state.level + 1));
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
        } else {
            (short > 0).then(|| missing(root, short))
        };
        if let Some(text) = note {
            let area = theme::rect(EDGE, 654.0, ROOM, 60.0);
            Words::new(&mut sheet, (Font::Text, 26, theme::RED), area)
                .level()
                .with(&text);
        }
        if state.look == Look::Chosen {
            let area = theme::rect(142.0, 680.0, 340.0, 96.0);
            theme::stamp(
                &mut sheet,
                &root.tr("care.complete"),
                42,
                theme::GREEN,
                area,
            );
        }
        let affordable = state.price.filter(|_| short == 0);
        self.dossier
            .offer(affordable.map(|price| buy(root, "care.buy", price)), None);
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
        self.fill(desk);
        self.describe(desk);
        self.dossier.bounce();
        Cue::Buy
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
        let (confirm, _) = self.dossier.update(nav, desk.device);
        let act = self.grid.update(nav);
        if act == Some(Act::Moved) {
            self.describe(desk);
            desk.cue = Some(Cue::Move);
        } else if confirm || act == Some(Act::Chose) {
            desk.cue = Some(self.improve(desk));
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.grid.selected()
    }
}
