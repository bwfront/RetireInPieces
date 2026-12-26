//! Sound, picture, and controls. Every change can be heard, seen, or felt at once.

use godot::classes::{Control, Label};
use godot::prelude::*;

use super::{Cue, Desk, Screen, Step, hint};
use crate::controls::rumble;
use crate::options::{Options, Setting};
use crate::texts::fill;
use crate::ui::list::{Act, Entry, List, SMALL, Value};
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

pub(crate) struct Settings {
    sheet: Sheet,
    list: List,
    text: Gd<Label>,
    hint: IconText,
}

fn value(root: &Gd<Node3D>, options: &Options, setting: Setting) -> Value {
    if setting.choices().is_empty() {
        let percent = options.get(setting).to_string();
        let text = fill(&root.tr("options.percent"), "n", &percent);
        Value::Share(options.share(setting), text)
    } else {
        let choice = options.choice(setting);
        Value::Choice(root.tr(&format!("options.{}.{choice}", setting.id())))
    }
}

impl Settings {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.55, Vector2::new(0.0, 60.0));
        let page = &mut sheet.page;
        let paper = theme::panel(&theme::paper());
        theme::place(page, &paper, theme::rect(410.0, 24.0, 1100.0, 992.0));
        let mut paper = paper.upcast::<Control>();
        let mut title = theme::label(Font::Slab, 52, theme::RED);
        title.set_text(&root.tr("menu.settings"));
        theme::place(&mut paper, &title, theme::rect(44.0, 26.0, 700.0, 72.0));
        let mut number = theme::label(Font::Typewriter, 20, theme::FADED_INK);
        number.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
        number.set_text(&root.tr("options.form"));
        theme::place(&mut paper, &number, theme::rect(560.0, 40.0, 496.0, 52.0));
        theme::rule(&mut paper, 44.0, 104.0, 1012.0);
        let entries = Setting::ALL.map(|setting| Entry {
            text: root.tr(&format!("options.{}", setting.id())),
            value: Some(value(root, desk.options, setting)),
        });
        let area = theme::rect(30.0, 122.0, 1040.0, 0.0);
        let list = List::new(&mut paper, area, &entries, SMALL, cursor);
        theme::rule(&mut paper, 44.0, 836.0, 1012.0);
        let mut text = theme::label(Font::Typewriter, 25, theme::INK);
        theme::center(&mut text);
        theme::place(&mut paper, &text, theme::rect(60.0, 844.0, 980.0, 130.0));
        let hint = hint(page);
        Self {
            sheet,
            list,
            text,
            hint,
        }
    }
}

impl Screen for Settings {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_settings"), desk.device);
        if nav.back {
            return Step::Back;
        }
        let act = self.list.update(nav);
        let selected = Setting::ALL.get(self.list.selected()).copied();
        let Some(setting) = selected else {
            return Step::Stay;
        };
        let text = desk.root.tr(&format!("options.{}.text", setting.id()));
        self.text.set_text(&text);
        let before = desk.options.get(setting);
        match act {
            Some(Act::Changed(_, steps)) => desk.options.change(setting, steps),
            Some(Act::Set(_, share)) => desk.options.set_share(setting, share),
            // Confirm goes through the choices as well.
            Some(Act::Chose(_)) if !setting.choices().is_empty() => {
                desk.options.change(setting, 1);
            }
            Some(_) => desk.cue = Some(Cue::Move),
            None => {}
        }
        if desk.options.get(setting) != before {
            desk.cue = Some(Cue::Move);
            let value = value(desk.root, desk.options, setting);
            self.list.set_value(self.list.selected(), &value);
            if setting == Setting::Rumble {
                let strength = desk.options.share(setting);
                rumble(0.6 * strength, 0.8 * strength, 0.25);
            }
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.list.selected()
    }
}
