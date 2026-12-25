//! Everything there is to decide before a run, on one screen: the town, the circumstances, and the
//! care level. Whoever only wants to play presses the button.

mod dial;

use game_data::District;
use game_sim::{Refusal, Topic, Ware, way_to};
use godot::classes::{Control, Panel, StyleBoxFlat};
use godot::prelude::*;

use self::dial::{Dial, heat};
use super::tiles::{buy, price};
use super::{Command, Cue, Desk, Screen, Step, hint};
use crate::device::Device;
use crate::names::heir;
use crate::space::ease;
use crate::texts::{condition, fill};
use crate::ui::action::Action;
use crate::ui::goods;
use crate::ui::header::Header;
use crate::ui::many;
use crate::ui::nav::{Nav, cycle};
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const PAGE_WIDTH: f32 = 1920.0;
const CARD: Vector2 = Vector2::new(410.0, 330.0);
const CARD_GAP: f32 = 22.0;
const CARD_TOP: f32 = 172.0;
const CHIP: Vector2 = Vector2::new(234.0, 60.0);
const CHIP_GAP: f32 = 11.0;
const CHIP_TOP: f32 = 536.0;
const DIAL_TOP: f32 = 680.0;
const DUTY: Rect2 = Rect2::new(Vector2::new(96.0, 866.0), Vector2::new(470.0, 126.0));
const GO: Rect2 = Rect2::new(Vector2::new(620.0, 882.0), Vector2::new(680.0, 92.0));
const PAY: Rect2 = Rect2::new(Vector2::new(1354.0, 866.0), Vector2::new(470.0, 126.0));
/// Whoever still holds the button from the last menu must not leave by accident.
const READY_SECONDS: f32 = 0.25;

/// What left and right change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Town,
    Condition,
    Level,
}

struct Card {
    panel: Gd<Panel>,
    look: Gd<StyleBoxFlat>,
    /// Follows the selection, from 0 to 1.
    lift: f32,
}

pub(crate) struct Start {
    sheet: Sheet,
    header: Header,
    row: Row,
    cards: Vec<Card>,
    town: usize,
    chips: Vec<(Gd<Panel>, Gd<StyleBoxFlat>)>,
    /// 0 is an ordinary day.
    condition: usize,
    circumstances: Words,
    dial: Dial,
    level: Words,
    joke: Words,
    pay: Words,
    go: Action,
    hint: IconText,
    unseen: bool,
    age: f32,
}

/// "Level 4: Retire at 67"
fn level_name(desk: &Desk<'_>, level: usize) -> GString {
    let root = desk.root;
    let id = desk.balance.run.care_levels.get(level);
    let name = id.map(|care| root.tr(&format!("level.{}", care.id)).to_string());
    let text = fill(&root.tr("menu.level"), "n", &(level + 1).to_string());
    fill(&text, "name", &name.unwrap_or_default())
}

fn card(
    page: &mut Gd<Control>,
    desk: &Desk<'_>,
    index: usize,
    (district, open): (&District, bool),
) -> Card {
    let root = desk.root;
    let count = desk.balance.town.districts.len();
    let first = many(count).mul_add(-(CARD.x + CARD_GAP), PAGE_WIDTH + CARD_GAP) * 0.5;
    let left = many(index).mul_add(CARD.x + CARD_GAP, first);
    let place = Vector2::new(left, CARD_TOP);
    let look = theme::paper();
    let mut panel = theme::panel(&look);
    panel.set_pivot_offset(CARD * 0.5);
    theme::place(page, &panel, Rect2::new(place, CARD));
    let mut inside = panel.clone().upcast::<Control>();
    let area = theme::rect(14.0, 14.0, CARD.x - 28.0, 196.0);
    let mut picture = Control::new_alloc();
    theme::place(&mut inside, &picture, Rect2::default());
    goods::picture(&mut picture, area, "district", &district.id);
    let area = theme::rect(20.0, 212.0, CARD.x - 40.0, 50.0);
    Words::line(&mut inside, (Font::Slab, 32, theme::RED), area)
        .centered()
        .with(&root.tr(&format!("district.{}", district.id)));
    let area = theme::rect(20.0, 260.0, CARD.x - 40.0, 58.0);
    if open {
        Words::new(&mut inside, (Font::Text, 23, theme::INK), area)
            .centered()
            .with(&root.tr(&format!("district.{}.text", district.id)));
    } else {
        picture.set_modulate(Color::from_rgba(0.3, 0.25, 0.3, 0.75));
        let area_lock = theme::rect(CARD.x.mul_add(0.5, -56.0), 56.0, 112.0, 112.0);
        theme::image(&mut inside, "sign_lock", area_lock);
        let way = way_to(desk.balance, &district.id);
        let way = way.map(|source| condition(root, desk.balance, &source));
        if district.price > 0 {
            let mut tag = IconText::new(&mut inside, 30, theme::INK, area);
            tag.set(&price(root, district.price), Device::Keyboard);
        } else {
            Words::new(&mut inside, (Font::Text, 22, theme::INK), area)
                .centered()
                .with(&way.unwrap_or_default());
        }
    }
    let news = desk.progress.profile();
    if news
        .news(desk.balance, Topic::Districts)
        .contains(&district.id)
    {
        theme::badge(&mut inside, Vector2::new(CARD.x - 18.0, 18.0), 54.0);
    }
    Card {
        panel,
        look,
        lift: 0.0,
    }
}

/// Who goes, with which weapon.
fn duty(page: &mut Gd<Control>, desk: &Desk<'_>) {
    let root = desk.root;
    let paper = theme::panel(&theme::paper());
    theme::place(page, &paper, DUTY);
    let mut paper = paper.upcast::<Control>();
    paper.set_rotation_degrees(-0.8);
    let Some((character, weapon)) = desk.progress.profile().on_duty(desk.balance) else {
        return;
    };
    let area = theme::rect(8.0, 6.0, 114.0, 114.0);
    goods::picture(&mut paper, area, "character", &character.id);
    let area = theme::rect(130.0, 16.0, 324.0, 46.0);
    Words::line(&mut paper, (Font::Slab, 29, theme::RED), area)
        .with(&GString::from(heir(&character.id, 0).as_str()));
    let area = theme::rect(130.0, 64.0, 324.0, 40.0);
    Words::line(&mut paper, (Font::Text, 25, theme::INK), area)
        .with(&root.tr(&format!("weapon.{}", weapon.id)));
}

/// The circumstances next to each other. The first one is an ordinary day.
fn chips(page: &mut Gd<Control>, desk: &Desk<'_>) -> Vec<(Gd<Panel>, Gd<StyleBoxFlat>)> {
    let root = desk.root;
    let conditions = desk.balance.run.conditions.iter();
    let names = conditions.map(|item| root.tr(&format!("condition.{}", item.id)));
    let names: Vec<GString> = std::iter::once(root.tr("start.ordinary"))
        .chain(names)
        .collect();
    let width = many(names.len()).mul_add(CHIP.x + CHIP_GAP, -CHIP_GAP);
    let first = (PAGE_WIDTH - width) * 0.5;
    let chips = names.iter().enumerate().map(|(index, name)| {
        let look = theme::surface(theme::PAPER, 30);
        let panel = theme::panel(&look);
        let left = many(index).mul_add(CHIP.x + CHIP_GAP, first);
        let place = Vector2::new(left, CHIP_TOP);
        theme::place(page, &panel, Rect2::new(place, CHIP));
        let area = theme::rect(16.0, 0.0, CHIP.x - 32.0, CHIP.y);
        Words::line(
            &mut panel.clone().upcast(),
            (Font::Text, 25, theme::INK),
            area,
        )
        .centered()
        .with(name);
        (panel, look)
    });
    chips.collect()
}

impl Start {
    pub(crate) fn new(desk: &Desk<'_>) -> Self {
        let root = desk.root;
        let profile = desk.progress.profile();
        let place = profile.place(desk.balance);
        let mut sheet = Sheet::new(root, 0.66, Vector2::new(0.0, 70.0));
        let header = Header::new(
            &mut sheet,
            &root.tr("start.title"),
            &root.tr("start.text"),
            profile.bottles,
        );
        let page = &mut sheet.page;
        let districts = profile.districts(desk.balance).into_iter().enumerate();
        let cards = districts.map(|(index, item)| card(page, desk, index, item));
        let cards: Vec<Card> = cards.collect();
        let chips = chips(page, desk);
        let mut line = |kind, size, top: f32, height: f32| {
            let area = theme::rect(260.0, top, PAGE_WIDTH - 520.0, height);
            Words::line(page, (kind, size, theme::PAPER), area)
                .centered()
                .outlined(10)
        };
        let circumstances = line(Font::Text, 28, CHIP_TOP + 68.0, 44.0);
        let level = line(Font::Slab, 38, DIAL_TOP + 66.0, 56.0);
        let joke = line(Font::Text, 27, DIAL_TOP + 122.0, 40.0);
        let who = profile.on_duty(desk.balance);
        let who = who.map_or("", |(character, _)| character.id.as_str());
        let stamped = profile.stamps.get(who).copied().unwrap_or(0);
        let count = desk.balance.run.care_levels.len();
        let levels = (count, profile.levels(desk.balance), stamped);
        let dial = Dial::new(page, DIAL_TOP, levels, place.level);
        duty(page, desk);
        let paper = theme::panel(&theme::paper());
        theme::place(page, &paper, PAY);
        let mut paper = paper.upcast::<Control>();
        paper.set_rotation_degrees(0.8);
        theme::image(
            &mut paper,
            "sign_bottle",
            theme::rect(8.0, 10.0, 104.0, 104.0),
        );
        let area = theme::rect(118.0, 14.0, 336.0, 54.0);
        let pay = Words::line(&mut paper, (Font::Slab, 42, theme::GREEN), area);
        let area = theme::rect(118.0, 68.0, 336.0, 44.0);
        Words::line(&mut paper, (Font::Text, 24, theme::INK), area).with(&root.tr("start.pay"));
        let go = Action::new(page, GO);
        let hint = hint(page);
        let mut start = Self {
            sheet,
            header,
            row: Row::Town,
            cards,
            town: place.district,
            chips,
            condition: place.condition.map_or(0, |index| index + 1),
            circumstances,
            dial,
            level,
            joke,
            pay,
            go,
            hint,
            unseen: true,
            age: 0.0,
        };
        start.describe(desk);
        start.draw(1.0);
        start
    }

    fn describe(&mut self, desk: &Desk<'_>) {
        let root = desk.root;
        let plan = &desk.balance.run;
        let condition = self.condition.checked_sub(1);
        let condition = condition.and_then(|index| plan.conditions.get(index));
        self.circumstances.set(&condition.map_or_else(
            || root.tr("start.ordinary.text"),
            |item| {
                let text = root.tr(&format!("condition.{}.text", item.id));
                let more = root.tr("start.more");
                let more = fill(&more, "n", &item.bottles_percent.to_string());
                GString::from(format!("{text}  {more}").as_str())
            },
        ));
        let level = self.dial.level();
        self.level.set(&level_name(desk, level));
        let count = plan.care_levels.len();
        let color = heat(level, count).lightened(0.25);
        self.level.label().set_modulate(color);
        let care = plan.care_levels.get(level);
        let joke = care.map(|care| root.tr(&format!("level.{}.text", care.id)));
        let joke = joke.unwrap_or_default();
        let open = desk.progress.profile().levels(desk.balance);
        self.joke.set(&if level + 1 == open && open < count {
            let next = fill(&root.tr("start.opens"), "n", &(open + 1).to_string());
            GString::from(format!("{joke}  {next}").as_str())
        } else {
            joke
        });
        let both = care.into_iter().chain(condition);
        let bonus: u32 = both.map(|twist| twist.bottles_percent).sum();
        let all = (bonus + 100).to_string();
        self.pay.set(&fill(&root.tr("options.percent"), "n", &all));
    }

    /// Remembers everything, so that the next run starts with the same.
    fn store(&self, desk: &mut Desk<'_>) {
        let plan = &desk.balance.run;
        let condition = self.condition.checked_sub(1);
        let condition = condition.and_then(|index| plan.conditions.get(index));
        let condition = condition.map_or_else(String::new, |item| item.id.clone());
        let districts = desk.progress.profile().districts(desk.balance);
        let town = districts.get(self.town).filter(|(_, open)| *open);
        let town = town.map(|(district, _)| district.id.clone());
        let level = Some(self.dial.level());
        let profile = desk.progress.profile();
        let is_new = profile.level != level
            || profile.condition != condition
            || town.as_ref().is_some_and(|town| *town != profile.district);
        if is_new {
            desk.progress.change(|profile| {
                profile.level = level;
                profile.condition = condition;
                if let Some(town) = town {
                    profile.district = town;
                }
            });
        }
    }

    /// Off to the town, or a payment for it.
    fn confirm(&mut self, desk: &mut Desk<'_>) -> Step {
        let districts = desk.progress.profile().districts(desk.balance);
        let Some((district, open)) = districts.get(self.town).copied() else {
            return Step::Stay;
        };
        if open {
            self.store(desk);
            return Step::Go(Command::StartRun);
        }
        let (balance, id) = (desk.balance, district.id.as_str());
        let paid: Result<(), Refusal> = desk
            .progress
            .change(|profile| profile.buy(balance, Ware::District, id));
        if paid.is_err() {
            if let Some(card) = self.cards.get_mut(self.town) {
                theme::shake(&mut card.panel.clone().upcast());
            }
            desk.cue = Some(Cue::Refuse);
            return Step::Stay;
        }
        desk.cue = Some(Cue::Buy);
        self.header.pay(desk.progress.profile().bottles);
        let districts = desk.progress.profile().districts(desk.balance);
        if let Some(item) = districts.get(self.town) {
            let new = card(&mut self.sheet.page, desk, self.town, *item);
            theme::slam(&mut new.panel.clone().upcast());
            if let Some(old) = self.cards.get_mut(self.town) {
                old.panel.queue_free();
                *old = new;
            }
        }
        self.store(desk);
        Step::Stay
    }

    /// The selected card comes closer.
    fn draw(&mut self, share: f32) {
        let pulse = (self.age * 4.0).sin().mul_add(0.5, 0.5);
        let glow = theme::GOLD.lerp(theme::PAPER, f64::from(pulse * 0.5));
        for (index, card) in self.cards.iter_mut().enumerate() {
            let chosen = index == self.town;
            let wanted = if chosen { 1.0 } else { 0.0 };
            card.lift = (wanted - card.lift).mul_add(share, card.lift);
            let size = card.lift.mul_add(0.07, 0.95);
            card.panel.set_scale(Vector2::splat(size));
            card.panel.set_z_index(i32::from(chosen));
            let resting = Color::from_rgb(0.7, 0.65, 0.65);
            card.panel
                .set_modulate(resting.lerp(Color::WHITE, f64::from(card.lift)));
            card.look.set_border_width_all(if chosen { 8 } else { 0 });
            card.look.set_border_color(if self.row == Row::Town {
                glow
            } else {
                theme::ORANGE
            });
        }
        for (index, (_, look)) in self.chips.iter_mut().enumerate() {
            let chosen = index == self.condition;
            look.set_bg_color(if chosen {
                theme::ORANGE.lightened(0.45)
            } else {
                Color::from_rgb(0.7, 0.65, 0.62)
            });
            look.set_border_width_all(if chosen { 6 } else { 0 });
            look.set_border_color(if self.row == Row::Condition {
                glow
            } else {
                theme::PAPER
            });
        }
    }

    /// What the mouse points at counts as selected.
    fn point(&mut self, nav: &Nav) {
        if nav.mouse_moved || nav.click {
            let mut cards = self.cards.iter();
            let on = |card: &Card| card.panel.get_global_rect().contains_point(nav.mouse);
            if let Some(index) = cards.position(on).filter(|_| nav.click) {
                (self.town, self.row) = (index, Row::Town);
            }
            let mut chips = self.chips.iter();
            let on = |(chip, _): &(Gd<Panel>, _)| chip.get_global_rect().contains_point(nav.mouse);
            if let Some(index) = chips.position(on).filter(|_| nav.click) {
                (self.condition, self.row) = (index, Row::Condition);
            }
        }
    }
}

impl Screen for Start {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_start"), desk.device);
        self.header.update(nav.seconds);
        self.age += nav.seconds;
        if nav.back {
            self.store(desk);
            return Step::Back;
        }
        if std::mem::take(&mut self.unseen) {
            let balance = desk.balance;
            desk.progress
                .change(|profile| profile.look_at(balance, Topic::Districts));
        }
        let before = (self.row, self.town, self.condition, self.dial.level());
        self.row = match (self.row, nav.y) {
            (Row::Town, 1..) | (Row::Level, ..=-1) => Row::Condition,
            (Row::Condition, 1..) => Row::Level,
            (Row::Condition, ..=-1) => Row::Town,
            (row, _) => row,
        };
        let steps = |row: Row, own: Row| if row == own { nav.x } else { 0 };
        self.town = cycle(self.town, steps(self.row, Row::Town), self.cards.len());
        let turn = steps(self.row, Row::Condition);
        self.condition = cycle(self.condition, turn, self.chips.len());
        self.point(nav);
        let turn = steps(self.row, Row::Level);
        if self.dial.update(nav, turn, self.row == Row::Level) {
            self.row = Row::Level;
        }
        let after = (self.row, self.town, self.condition, self.dial.level());
        if before != after {
            desk.cue = Some(Cue::Move);
            self.describe(desk);
        }
        self.draw(ease(16.0, nav.seconds));
        let districts = desk.progress.profile().districts(desk.balance);
        let town = districts.get(self.town).copied();
        let text = match town {
            Some((district, false)) if district.price > 0 => {
                buy(desk.root, "start.buy", district.price)
            }
            Some((_, false)) => desk.root.tr("start.locked"),
            _ => desk.root.tr("start.go"),
        };
        self.go.set(Some(&text), desk.device);
        let clicked = self.go.clicked(nav);
        if (nav.confirm || clicked) && self.age > READY_SECONDS {
            return self.confirm(desk);
        }
        Step::Stay
    }
}
