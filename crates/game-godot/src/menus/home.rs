//! The retirement home: what lies behind "Play". Everything between two runs starts here, next to
//! whoever has to go next, and to what they are working towards.

use game_sim::{Source, Topic};
use godot::classes::{Control, TextureRect};
use godot::prelude::*;

use super::orders::slip;
use super::{Cue, Desk, Page, Screen, Step, hint, share};
use crate::names::heir;
use crate::texts::{fill, number};
use crate::ui::goods::Prize;
use crate::ui::header::Header;
use crate::ui::list::{Act, Entry, List, Style};
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::nav::Nav;
use crate::ui::podium::Podium;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

/// The entries from top to bottom: the key of the text, where it leads, and what can be new there.
/// Seven of them fit. The first one leads to the fight.
const ENTRIES: [(&str, Page, &[Topic]); 6] = [
    ("menu.play", Page::Start, &[Topic::Districts]),
    (
        "menu.personnel",
        Page::Personnel(0),
        &[Topic::Characters, Topic::Weapons, Topic::Gadgets],
    ),
    ("menu.care", Page::Care, &[Topic::Perks]),
    ("menu.shop", Page::Shop, &[Topic::Upgrades]),
    ("menu.orders", Page::Orders, &[Topic::Assignments]),
    ("menu.file", Page::File, &[Topic::Rank]),
];

const ROWS: Style = Style {
    height: 92.0,
    size: 42,
    split: 1.0,
};
const LIST: Rect2 = Rect2::new(Vector2::new(96.0, 250.0), Vector2::new(520.0, 0.0));
const STAND: Rect2 = Rect2::new(Vector2::new(640.0, 220.0), Vector2::new(560.0, 640.0));
const NAME: Rect2 = Rect2::new(Vector2::new(640.0, 868.0), Vector2::new(560.0, 60.0));
const WEAPON: Rect2 = Rect2::new(Vector2::new(640.0, 926.0), Vector2::new(560.0, 44.0));
const RANK: Rect2 = Rect2::new(Vector2::new(1224.0, 172.0), Vector2::new(600.0, 196.0));
const ORDERS: Rect2 = Rect2::new(Vector2::new(1224.0, 396.0), Vector2::new(600.0, 580.0));

pub(crate) struct Home {
    /// Goes away together with the screen.
    _sheet: Sheet,
    header: Header,
    list: List,
    badges: Vec<Gd<TextureRect>>,
    podium: Podium,
    hint: IconText,
    age: f32,
}

/// The rank, how far the next one is, and what it brings.
fn career(page: &mut Gd<Control>, desk: &Desk<'_>) {
    let root = desk.root;
    let profile = desk.progress.profile();
    let (index, rank, next) = profile.rank(desk.balance);
    let mut paper = theme::panel(&theme::paper());
    theme::place(page, &paper, RANK);
    paper.set_rotation_degrees(0.6);
    let mut paper = paper.upcast::<Control>();
    let area = theme::rect(14.0, 22.0, 150.0, 150.0);
    theme::image(&mut paper, "sign_rank", area);
    let mut line = |look, top: f32, height: f32, text: &GString| {
        let area = theme::rect(178.0, top, 398.0, height);
        Words::line(&mut paper, look, area).with(text);
    };
    let name = rank.map_or_else(GString::new, |rank| root.tr(&format!("rank.{}", rank.id)));
    let text = fill(&root.tr("file.rank"), "n", &index.to_string());
    line((Font::Typewriter, 21, theme::FADED_INK), 14.0, 28.0, &text);
    line((Font::Slab, 34, theme::RED), 42.0, 48.0, &name);
    let start = rank.map_or(0, |rank| rank.experience);
    let (way, text) = next.map_or_else(
        || (1.0, root.tr("file.last_rank")),
        |next| {
            let done = profile.experience.saturating_sub(start);
            let source = Source::Rank {
                id: next.id.clone(),
                number: index + 1,
            };
            let prizes = Prize::promised(desk.balance, &source);
            // An epitaph is too long for the slip, and nobody works towards it.
            let prizes = prizes.iter();
            let prizes = prizes.filter(|prize| !matches!(prize, Prize::Epitaph(_)));
            let prizes = prizes.map(|prize| prize.text(root).to_string());
            let prizes = prizes.collect::<Vec<_>>().join(" + ");
            (
                share(done, next.experience.saturating_sub(start)),
                fill(&root.tr("home.next_rank"), "prize", &prizes),
            )
        },
    );
    line((Font::Text, 24, theme::INK), 138.0, 40.0, &text);
    let area = theme::rect(178.0, 100.0, 398.0, 26.0);
    Meter::new(&mut paper, area, theme::ORANGE).set(way, way);
}

/// Shows where the player finds something new.
fn badges(page: &mut Gd<Control>, desk: &Desk<'_>) -> Vec<Gd<TextureRect>> {
    let profile = desk.progress.profile();
    let news = ENTRIES.iter().enumerate().filter(|(_, (_, _, topics))| {
        let mut topics = topics.iter();
        topics.any(|topic| !profile.news(desk.balance, *topic).is_empty())
    });
    let badges = news.map(|(index, _)| {
        let place = Vector2::new(
            LIST.end().x - 34.0,
            (many(index) + 0.46).mul_add(ROWS.height, LIST.position.y),
        );
        let mut badge = theme::badge(page, place, 52.0);
        badge.set_pivot_offset(Vector2::splat(26.0));
        badge
    });
    badges.collect()
}

impl Home {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let profile = desk.progress.profile();
        let mut sheet = Sheet::new(root, 0.6, Vector2::new(0.0, 70.0));
        let header = Header::new(
            &mut sheet,
            &root.tr("home.title"),
            &root.tr("home.text"),
            profile.bottles,
        );
        let page = &mut sheet.page;
        let mut form = LIST.grow_individual(16.0, 22.0, 16.0, 22.0);
        form.size.y = many(ENTRIES.len()).mul_add(ROWS.height, form.size.y);
        let mut paper = theme::panel(&theme::paper());
        theme::place(page, &paper, form);
        paper.set_rotation_degrees(-0.7);
        let bottles = number(root, u64::from(profile.bottles)).to_string();
        let entries = ENTRIES.map(|(key, ..)| Entry {
            text: fill(&root.tr(key), "n", &bottles),
            value: None,
        });
        let list = List::new(page, LIST, &entries, ROWS, cursor);
        let badges = badges(page, desk);
        let duty = profile.on_duty(desk.balance);
        let who = duty.map_or(("", ""), |(character, weapon)| {
            (character.id.as_str(), weapon.id.as_str())
        });
        let podium = Podium::new(page, STAND, who);
        let (character, weapon) = who;
        Words::line(page, (Font::Slab, 42, theme::GOLD), NAME)
            .centered()
            .outlined(12)
            .with(&GString::from(&heir(character, 0)));
        Words::line(page, (Font::Text, 29, theme::PAPER), WEAPON)
            .centered()
            .outlined(8)
            .with(&root.tr(&format!("weapon.{weapon}")));
        career(page, desk);
        slip(page, desk, ORDERS, true);
        let hint = hint(page);
        Self {
            _sheet: sheet,
            header,
            list,
            badges,
            podium,
            hint,
            age: 0.0,
        }
    }
}

impl Screen for Home {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.age += nav.seconds;
        self.hint.set(&desk.root.tr("menu.controls"), desk.device);
        self.header.update(nav.seconds);
        for badge in &mut self.badges {
            let size = (self.age * 4.0).sin().mul_add(0.08, 1.0);
            badge.set_scale(Vector2::splat(size));
        }
        if nav.back {
            return Step::Back;
        }
        self.podium.update(nav);
        match self.list.update(nav) {
            Some(Act::Chose(index)) => ENTRIES
                .get(index)
                .map_or(Step::Stay, |(_, page, _)| Step::Open(*page)),
            Some(_) => {
                desk.cue = Some(Cue::Move);
                Step::Stay
            }
            None => Step::Stay,
        }
    }

    fn cursor(&self) -> usize {
        self.list.selected()
    }
}
