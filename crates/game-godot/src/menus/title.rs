//! The main menu.

use godot::classes::canvas_item::TextureFilter;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::{Control, Label, TextureRect};
use godot::prelude::*;

use super::{Command, Cue, Desk, Page, Screen, Step, hint};
use crate::texts::fill;
use crate::ui::list::{Act, BIG, Entry, List};
use crate::ui::many;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

/// The entries from top to bottom: the key of the text, and what happens. Nine of them fit.
const ENTRIES: [(&str, Step); 4] = [
    ("menu.play", Step::Go(Command::StartRun)),
    ("menu.shop", Step::Open(Page::Shop)),
    ("menu.settings", Step::Open(Page::Settings)),
    ("menu.quit", Step::Go(Command::Quit)),
];

const LOGO: Rect2 = Rect2::new(Vector2::new(84.0, 24.0), Vector2::new(620.0, 350.0));
const FORM: Rect2 = Rect2::new(Vector2::new(100.0, 384.0), Vector2::new(588.0, 74.0));

pub(crate) struct Title {
    sheet: Sheet,
    list: List,
    logo: Gd<TextureRect>,
    /// A note, as soon as there is something to note.
    note: Gd<Control>,
    used_up: Gd<Label>,
    hint: IconText,
    age: f32,
}

impl Title {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.0, Vector2::new(-90.0, 0.0));
        let page = &mut sheet.page;
        let mut logo = TextureRect::new_alloc();
        logo.set_expand_mode(ExpandMode::IGNORE_SIZE);
        logo.set_stretch_mode(StretchMode::KEEP_ASPECT_CENTERED);
        logo.set_texture_filter(TextureFilter::LINEAR_WITH_MIPMAPS);
        // Every language has its own lettering.
        if let Some(picture) = theme::picture(&root.tr("game.logo").to_string()) {
            logo.set_texture(&picture);
        }
        theme::place(page, &logo, LOGO);
        logo.set_pivot_offset(LOGO.size * 0.5);

        let mut form = FORM;
        form.size.y = many(ENTRIES.len()).mul_add(BIG.height, form.size.y);
        let mut paper = theme::panel(&theme::paper());
        theme::place(page, &paper, form);
        paper.set_rotation_degrees(-0.7);
        let mut number = theme::label(Font::Typewriter, 20, theme::FADED_INK);
        number.set_text(&root.tr("menu.form"));
        let line = Rect2::new(
            form.position + Vector2::new(28.0, 16.0),
            Vector2::new(540.0, 26.0),
        );
        theme::place(page, &number, line);
        let bottles = desk.progress.profile().bottles.to_string();
        let entries = ENTRIES.map(|(key, _)| Entry {
            text: fill(&root.tr(key), "n", &bottles),
            value: None,
        });
        let area = theme::rect(form.position.x + 16.0, form.position.y + 50.0, 556.0, 0.0);
        let list = List::new(page, area, &entries, BIG, cursor);

        let note = theme::panel(&theme::paper());
        theme::place(page, &note, theme::rect(1440.0, 40.0, 420.0, 92.0));
        let mut note = note.upcast::<Control>();
        note.set_rotation_degrees(1.4);
        let mut used_up = theme::label(Font::Typewriter, 22, theme::INK);
        theme::center(&mut used_up);
        theme::place(&mut note, &used_up, theme::rect(16.0, 8.0, 388.0, 76.0));
        let hint = hint(page);
        Self {
            sheet,
            list,
            logo,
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
            Some(Act::Chose(index)) => ENTRIES.get(index).map_or(Step::Stay, |(_, step)| *step),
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
