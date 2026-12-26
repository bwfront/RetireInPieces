//! The main menu.

use godot::classes::{Control, Label, TextureRect};
use godot::prelude::*;

use super::{Command, Cue, Desk, Page, Screen, Step, hint};
use crate::texts::fill;
use crate::ui::list::{Act, Entry, List, Style};
use crate::ui::many;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

/// The entries from top to bottom: the key of the text, and what happens. Everything about the next
/// run is in the retirement home.
const ENTRIES: [(&str, Step); 3] = [
    ("menu.enter", Step::Open(Page::Home)),
    ("menu.settings", Step::Open(Page::Settings)),
    ("menu.quit", Step::Go(Command::Quit)),
];

const ROWS: Style = Style {
    height: 104.0,
    size: 54,
    split: 1.0,
};
const LOGO: Rect2 = Rect2::new(Vector2::new(96.0, 10.0), Vector2::new(596.0, 336.0));
const FORM: Rect2 = Rect2::new(Vector2::new(100.0, 356.0), Vector2::new(588.0, 74.0));
const NOTE: Rect2 = Rect2::new(Vector2::new(1446.0, 34.0), Vector2::new(420.0, 84.0));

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
        // Every language has its own lettering.
        let mut logo = theme::image(page, &root.tr("game.logo").to_string(), LOGO);
        logo.set_pivot_offset(LOGO.size * 0.5);

        let mut form = FORM;
        form.size.y = many(ENTRIES.len()).mul_add(ROWS.height, form.size.y);
        let mut paper = theme::panel(&theme::paper());
        theme::place(page, &paper, form);
        paper.set_rotation_degrees(-0.7);
        let head = Rect2::new(
            form.position + Vector2::new(28.0, 16.0),
            Vector2::new(540.0, 26.0),
        );
        Words::line(page, (Font::Typewriter, 20, theme::FADED_INK), head)
            .with(&root.tr("menu.form"));
        let entries = ENTRIES.map(|(key, ..)| Entry {
            text: root.tr(key),
            value: None,
        });
        let area = theme::rect(form.position.x + 16.0, form.position.y + 50.0, 556.0, 0.0);
        let list = List::new(page, area, &entries, ROWS, cursor);
        let note = theme::panel(&theme::paper());
        theme::place(page, &note, NOTE);
        let mut note = note.upcast::<Control>();
        note.set_rotation_degrees(-1.2);
        let mut used_up = theme::label(Font::Typewriter, 22, theme::INK);
        theme::center(&mut used_up);
        theme::place(&mut note, &used_up, theme::rect(16.0, 4.0, 388.0, 76.0));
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
