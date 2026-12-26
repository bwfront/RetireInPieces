//! The main menu.

use game_sim::Topic;
use godot::classes::{Control, Label, TextureRect};
use godot::prelude::*;

use super::{Command, Cue, Desk, Page, Screen, Step, hint, share};
use crate::names::heir;
use crate::texts::{fill, number};
use crate::ui::goods;
use crate::ui::list::{Act, BIG, Entry, List};
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

/// The entries from top to bottom: the key of the text, what happens, and what can be new there.
/// Nine of them fit. The first one leads to the first fight with two presses.
const ENTRIES: [(&str, Step, &[Topic]); 8] = [
    ("menu.play", Step::Open(Page::Start), &[Topic::Districts]),
    (
        "menu.personnel",
        Step::Open(Page::Personnel(0)),
        &[Topic::Characters, Topic::Weapons, Topic::Gadgets],
    ),
    ("menu.care", Step::Open(Page::Care), &[Topic::Perks]),
    ("menu.shop", Step::Open(Page::Shop), &[Topic::Upgrades]),
    (
        "menu.orders",
        Step::Open(Page::Orders),
        &[Topic::Assignments],
    ),
    ("menu.file", Step::Open(Page::File), &[Topic::Rank]),
    ("menu.settings", Step::Open(Page::Settings), &[]),
    ("menu.quit", Step::Go(Command::Quit), &[]),
];

const LOGO: Rect2 = Rect2::new(Vector2::new(96.0, 10.0), Vector2::new(596.0, 336.0));
const FORM: Rect2 = Rect2::new(Vector2::new(100.0, 356.0), Vector2::new(588.0, 74.0));
const NOTE: Rect2 = Rect2::new(Vector2::new(1316.0, 34.0), Vector2::new(560.0, 176.0));

pub(crate) struct Title {
    sheet: Sheet,
    list: List,
    logo: Gd<TextureRect>,
    badges: Vec<Gd<TextureRect>>,
    /// A note, as soon as there is something to note.
    note: Gd<Control>,
    used_up: Gd<Label>,
    hint: IconText,
    age: f32,
}

/// Who is next, on a slip of paper.
fn next_in_line(page: &mut Gd<Control>, desk: &Desk<'_>) {
    let root = desk.root;
    let profile = desk.progress.profile();
    let Some((character, _)) = profile.on_duty(desk.balance) else {
        return;
    };
    let mut paper = theme::panel(&theme::paper());
    theme::place(page, &paper, NOTE);
    paper.set_rotation_degrees(0.8);
    let mut paper = paper.upcast::<Control>();
    let area = theme::rect(10.0, 14.0, 148.0, 148.0);
    goods::picture(&mut paper, area, "character", &character.id);
    let name = heir(&character.id, 0);
    let (index, rank, next) = profile.rank(desk.balance);
    let title = rank.map(|rank| root.tr(&format!("rank.{}", rank.id)).to_string());
    let text = fill(&root.tr("career.rank"), "n", &index.to_string());
    let text = fill(&text, "name", &title.unwrap_or_default());
    let mut line = |font, size, color, top: f32, height: f32, text: &GString| {
        let area = theme::rect(172.0, top, 362.0, height);
        Words::line(&mut paper, (font, size, color), area).with(text);
    };
    let head = root.tr("menu.next_in_line");
    line(Font::Typewriter, 20, theme::FADED_INK, 14.0, 26.0, &head);
    line(
        Font::Slab,
        32,
        theme::RED,
        40.0,
        44.0,
        &GString::from(&name),
    );
    line(Font::Text, 23, theme::INK, 86.0, 32.0, &text);
    let start = rank.map_or(0, |rank| rank.experience);
    let way = next.map_or(1.0, |next| {
        let all = next.experience.saturating_sub(start);
        share(profile.experience.saturating_sub(start), all)
    });
    let area = theme::rect(172.0, 128.0, 362.0, 20.0);
    Meter::new(&mut paper, area, theme::ORANGE).set(way, way);
}

impl Title {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let profile = desk.progress.profile();
        let mut sheet = Sheet::new(root, 0.0, Vector2::new(-90.0, 0.0));
        let page = &mut sheet.page;
        // Every language has its own lettering.
        let mut logo = theme::image(page, &root.tr("game.logo").to_string(), LOGO);
        logo.set_pivot_offset(LOGO.size * 0.5);

        let mut form = FORM;
        form.size.y = many(ENTRIES.len()).mul_add(BIG.height, form.size.y);
        let mut paper = theme::panel(&theme::paper());
        theme::place(page, &paper, form);
        paper.set_rotation_degrees(-0.7);
        let head = Rect2::new(
            form.position + Vector2::new(28.0, 16.0),
            Vector2::new(540.0, 26.0),
        );
        Words::line(page, (Font::Typewriter, 20, theme::FADED_INK), head)
            .with(&root.tr("menu.form"));
        let bottles = number(root, u64::from(profile.bottles)).to_string();
        let entries = ENTRIES.map(|(key, ..)| Entry {
            text: fill(&root.tr(key), "n", &bottles),
            value: None,
        });
        let area = theme::rect(form.position.x + 16.0, form.position.y + 50.0, 556.0, 0.0);
        let list = List::new(page, area, &entries, BIG, cursor);
        let news = ENTRIES.iter().enumerate().filter(|(_, (_, _, topics))| {
            let mut topics = topics.iter();
            topics.any(|topic| !profile.news(desk.balance, *topic).is_empty())
        });
        let badges = news.map(|(index, _)| {
            let place = Vector2::new(
                area.end().x - 26.0,
                (many(index) + 0.46).mul_add(BIG.height, area.position.y),
            );
            let mut badge = theme::badge(page, place, 52.0);
            badge.set_pivot_offset(Vector2::splat(26.0));
            badge
        });
        let badges = badges.collect();

        let note = theme::panel(&theme::paper());
        theme::place(page, &note, theme::rect(1446.0, 234.0, 420.0, 84.0));
        let mut note = note.upcast::<Control>();
        note.set_rotation_degrees(-1.2);
        let mut used_up = theme::label(Font::Typewriter, 22, theme::INK);
        theme::center(&mut used_up);
        theme::place(&mut note, &used_up, theme::rect(16.0, 4.0, 388.0, 76.0));
        next_in_line(page, desk);
        let hint = hint(page);
        Self {
            sheet,
            list,
            logo,
            badges,
            note,
            used_up,
            hint,
            age: 0.0,
        }
    }
}

impl Screen for Title {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.age += nav.seconds;
        // The sun breathes. Unlike others.
        let swell = (self.age * 1.3).sin();
        self.logo
            .set_scale(Vector2::splat(swell.mul_add(0.008, 1.0)));
        self.logo.set_rotation((self.age * 0.8).sin() * 0.006);
        for badge in &mut self.badges {
            let size = (self.age * 4.0).sin().mul_add(0.08, 1.0);
            badge.set_scale(Vector2::splat(size));
        }
        let used_up = fill(
            &desk.root.tr("menu.used_up"),
            "n",
            &desk.used_up.to_string(),
        );
        self.used_up.set_text(&used_up);
        self.note.set_visible(desk.used_up > 0);
        self.hint
            .set(&self.sheet.page.tr("menu.controls_first"), desk.device);
        match self.list.update(nav) {
            Some(Act::Chose(index)) => ENTRIES.get(index).map_or(Step::Stay, |(_, step, _)| *step),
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
