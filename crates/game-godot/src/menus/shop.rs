//! The coffee fund: deposit bottles buy things that can turn up in every run from now on.
//!
//! Pensioners and weapons have their own screen, and so do perks. A new kind of goods is one line in
//! [`SHELVES`]; pictures and models are found by their names, see [`goods`].

use game_data::Balance;
use game_sim::{Topic, Ware, way_to};
use godot::prelude::*;

use super::tiles::{Look, Tile, buy, missing, price};
use super::{Cue, Desk, Screen, Step, hint};
use crate::texts::{condition, fill};
use crate::ui::dossier::Dossier;
use crate::ui::goods;
use crate::ui::grid::{Act, Grid, Layout};
use crate::ui::header::Header;
use crate::ui::nav::Nav;
use crate::ui::preview::Preview;
use crate::ui::sheet::Sheet;
use crate::ui::tabs::Tabs;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;
use crate::wares::Class;

/// Goods of one kind.
struct Shelf {
    /// The first part of the keys of the texts, and of the names of pictures and models.
    kind: &'static str,
    title: &'static str,
    ware: Ware,
    topic: Topic,
    /// What costs nothing belongs to everyone.
    list: fn(&Balance) -> Vec<Goods>,
}

const SHELVES: [Shelf; 1] = [Shelf {
    kind: "upgrade",
    title: "shop.upgrades",
    ware: Ware::Upgrade,
    topic: Topic::Upgrades,
    list: |balance| {
        let list = balance.upgrades.list.iter();
        list.map(|item| Goods {
            id: item.id.clone(),
            price: item.price,
            class: Class::Upgrade(item.rarity),
        })
        .collect()
    },
}];

const CELL: Vector2 = Vector2::new(200.0, 226.0);
const SHELF: Rect2 = Rect2::new(Vector2::new(96.0, 254.0), Vector2::new(1070.0, 706.0));
/// Without index cards, there is room for more.
const HIGHER: f32 = 70.0;
const PAPER: Rect2 = Rect2::new(Vector2::new(1212.0, 184.0), Vector2::new(612.0, 802.0));
const PICTURE: Rect2 = Rect2::new(Vector2::new(34.0, 28.0), Vector2::new(544.0, 280.0));
const LEFT: f32 = 34.0;
const WIDTH: f32 = 544.0;

struct Goods {
    id: String,
    price: u32,
    /// Has the same color as on a crate in the town.
    class: Class,
}

pub(crate) struct Shop {
    /// Goes away together with the shop.
    _sheet: Sheet,
    header: Header,
    tabs: Tabs,
    grid: Grid,
    /// What is on the open shelf: from cheap to expensive, and then what belongs to the player.
    goods: Vec<Goods>,
    dossier: Dossier,
    /// The model of the selected thing, if it has one.
    preview: Option<Preview>,
    news: Vec<String>,
    hint: IconText,
    unseen: bool,
}

fn look(desk: &Desk<'_>, goods: &Goods) -> Look {
    let profile = desk.progress.profile();
    if goods.price == 0 || profile.unlocked(desk.balance).contains(&goods.id) {
        Look::Owned
    } else if goods.price <= profile.bottles {
        Look::Affordable
    } else {
        Look::TooExpensive
    }
}

impl Shop {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let profile = desk.progress.profile();
        let mut sheet = Sheet::new(root, 0.7, Vector2::new(0.0, 70.0));
        let header = Header::new(
            &mut sheet,
            &root.tr("shop.title"),
            &root.tr("shop.text"),
            profile.bottles,
        );
        let page = &mut sheet.page;
        let titles = SHELVES.map(|shelf| {
            let news = profile.news(desk.balance, shelf.topic);
            (root.tr(shelf.title), !news.is_empty())
        });
        let open = cursor % SHELVES.len();
        let tabs = Tabs::new(page, &titles, open);
        let mut area = SHELF;
        if SHELVES.len() == 1 {
            area.position.y -= HIGHER;
            area.size.y += HIGHER;
        }
        let layout = Layout {
            area,
            cell: CELL,
            gap: 14.0,
        };
        let grid = Grid::new(page, layout);
        let dossier = Dossier::new(page, PAPER);
        let hint = hint(page);
        let mut shop = Self {
            _sheet: sheet,
            header,
            tabs,
            grid,
            goods: Vec::new(),
            dossier,
            preview: None,
            news: Vec::new(),
            hint,
            unseen: true,
        };
        shop.open(desk);
        let selected = (cursor / SHELVES.len()).checked_sub(1);
        shop.grid.select(selected.unwrap_or(0));
        shop.fill(desk);
        shop.describe(desk, false);
        shop
    }

    fn shelf(&self) -> &'static Shelf {
        let [first, ..] = &SHELVES;
        SHELVES.get(self.tabs.open()).unwrap_or(first)
    }

    /// Gets the goods of the open shelf.
    fn open(&mut self, desk: &Desk<'_>) {
        let open = self.shelf();
        self.goods = (open.list)(desk.balance);
        self.goods
            .sort_by_key(|goods| (look(desk, goods) == Look::Owned, goods.price));
        self.news = desk.progress.profile().news(desk.balance, open.topic);
        self.unseen = true;
    }

    fn fill(&mut self, desk: &Desk<'_>) {
        let root = desk.root;
        let open = self.shelf();
        let (goods, news) = (&self.goods, &self.news);
        self.grid.fill(goods.len(), |cell, index| {
            let Some(goods) = goods.get(index) else {
                return theme::PAPER;
            };
            let look = look(desk, goods);
            let tile = Tile {
                kind: open.kind,
                id: &goods.id,
                title: root.tr(&format!("{}.{}", open.kind, goods.id)),
                tag: match look {
                    Look::Affordable | Look::TooExpensive => price(root, goods.price),
                    _ if goods.price == 0 => root.tr("shop.ours"),
                    _ => root.tr("shop.paid"),
                },
                look,
                strip: Some(goods.class.color()),
                is_new: news.contains(&goods.id),
            };
            tile.paint(cell, CELL)
        });
    }

    /// Fills the paper on the right. A new stamp hits it.
    fn describe(&mut self, desk: &Desk<'_>, hit: bool) {
        let root = desk.root;
        let kind = self.shelf().kind;
        let Some(goods) = self.goods.get(self.grid.selected()) else {
            return;
        };
        let look = look(desk, goods);
        let id = &goods.id;
        let mut sheet = self.dossier.clear();
        let mut table = theme::surface(theme::OLD_PAPER, 6);
        let color = goods.class.color();
        table.set_border_color(color.lerp(theme::INK, 0.25));
        table.set_border_width_all(7);
        theme::place(&mut sheet, &theme::panel(&table), PICTURE);
        self.preview = None;
        if theme::picture(&format!("{kind}_{id}")).is_some() {
            goods::picture(&mut sheet, PICTURE.grow(-14.0), kind, id);
        } else {
            let mut preview = Preview::new(&mut sheet, PICTURE.grow(-6.0));
            preview.show(Some(&goods::model(kind, id)));
            self.preview = Some(preview);
        }
        if let Some(class) = goods.class.key() {
            // As on the crates in the town: the color, on something dark.
            let tag = theme::panel(&theme::surface(theme::INK, 8));
            let area = theme::rect(LEFT + 14.0, 278.0, 190.0, 42.0);
            theme::place(&mut sheet, &tag, area);
            Words::line(
                &mut tag.upcast(),
                (Font::Text, 25, color),
                theme::rect(8.0, 0.0, 174.0, 42.0),
            )
            .centered()
            .with(&root.tr(&class));
        }
        let area = theme::rect(LEFT, 324.0, WIDTH, 60.0);
        Words::line(&mut sheet, (Font::Slab, 38, theme::RED), area)
            .with(&root.tr(&format!("{kind}.{id}")));
        theme::rule(&mut sheet, LEFT, 390.0, WIDTH);
        let area = theme::rect(LEFT, 402.0, WIDTH, 150.0);
        Words::new(&mut sheet, (Font::Text, 30, theme::INK), area).with(&goods::effect(
            root,
            desk.balance,
            id,
        ));
        theme::rule(&mut sheet, LEFT, 562.0, WIDTH);
        let mut note = |text: &GString, top: f32, color| {
            let area = theme::rect(LEFT, top, WIDTH, 76.0);
            Words::new(&mut sheet, (Font::Text, 26, color), area).with(text);
        };
        let profile = desk.progress.profile();
        if look == Look::Owned {
            let text = if goods.price == 0 {
                root.tr("shop.standard")
            } else {
                root.tr("shop.thanks")
            };
            note(&text, 574.0, theme::FADED_INK);
        } else {
            note(&root.tr("shop.effect"), 574.0, theme::FADED_INK);
            if look == Look::TooExpensive {
                let short = goods.price.saturating_sub(profile.bottles);
                note(&missing(root, short), 706.0, theme::RED);
            }
            if let Some(source) = way_to(desk.balance, id) {
                let way = condition(root, desk.balance, &source).to_string();
                let text = fill(&root.tr("price.or"), "way", &way);
                note(&text, 640.0, theme::INK);
            }
        }
        if look == Look::Owned && goods.price > 0 {
            let area = theme::rect(136.0, 650.0, 340.0, 104.0);
            let text = root.tr("shop.paid");
            let mut stamp = theme::stamp(&mut sheet, &text, 44, theme::GREEN, area);
            if hit {
                theme::slam(&mut stamp);
            }
        }
        let action = (look == Look::Affordable).then(|| buy(root, "shop.buy", goods.price));
        self.dossier.offer(action, None);
    }

    fn buy(&mut self, desk: &mut Desk<'_>) -> Cue {
        let ware = self.shelf().ware;
        let Some(goods) = self.goods.get(self.grid.selected()) else {
            return Cue::Refuse;
        };
        let balance = desk.balance;
        let paid = desk
            .progress
            .change(|profile| profile.buy(balance, ware, &goods.id));
        if paid.is_err() {
            return Cue::Refuse;
        }
        self.header.pay(desk.progress.profile().bottles);
        self.fill(desk);
        self.describe(desk, true);
        Cue::Buy
    }
}

impl Screen for Shop {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        let hint = if SHELVES.len() > 1 {
            desk.root.tr("menu.controls_shelves")
        } else {
            desk.root.tr("menu.controls_shop")
        };
        self.hint.set(&hint, desk.device);
        self.header.update(nav.seconds);
        if nav.back {
            return Step::Back;
        }
        if std::mem::take(&mut self.unseen) {
            let (balance, topic) = (desk.balance, self.shelf().topic);
            desk.progress
                .change(|profile| profile.look_at(balance, topic));
        }
        if self.tabs.update(nav) {
            self.open(desk);
            self.grid.select(0);
            self.fill(desk);
            self.describe(desk, false);
            desk.cue = Some(Cue::Move);
            return Step::Stay;
        }
        if let Some(preview) = &mut self.preview {
            preview.update(nav.seconds);
        }
        let (chosen, _) = self.dossier.update(nav, desk.device);
        let act = self.grid.update(nav);
        if act == Some(Act::Moved) {
            self.describe(desk, false);
            desk.cue = Some(Cue::Move);
        } else if chosen || act == Some(Act::Chose) {
            desk.cue = Some(self.buy(desk));
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.tabs.open() + SHELVES.len() * (self.grid.selected() + 1)
    }
}
