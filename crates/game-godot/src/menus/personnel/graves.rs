//! The gravestone. Everybody needs one here, and nobody needs it for long.

use game_sim::Source;
use godot::builtin::Corner;
use godot::classes::Control;
use godot::prelude::*;

use super::{Desk, Done, Layout, PAPER, Page, SHELF, STAND, Set};
use crate::names::heir;
use crate::texts::{condition, fill};
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const CELL: Vector2 = Vector2::new(518.0, 60.0);
const STONE: Color = Color::from_rgb(0.62, 0.63, 0.67);
const LEFT: f32 = 34.0;
const WIDTH: f32 = LEFT.mul_add(-2.0, PAPER.size.x);

pub(super) struct Graves {
    /// The stone, behind the other parts of the screen.
    yard: Gd<Control>,
    stone: Gd<Control>,
}

/// The ID of a text for the grave, and what brings it.
fn texts(desk: &Desk<'_>) -> Vec<(String, Source)> {
    let ranks = desk.balance.career.ranks.iter().enumerate();
    let texts = ranks.filter_map(|(index, rank)| {
        let source = Source::Rank {
            id: rank.id.clone(),
            number: index + 1,
        };
        Some((rank.epitaph.clone()?, source))
    });
    texts.collect()
}

impl Graves {
    pub(super) fn new(page: &mut Gd<Control>) -> Self {
        let yard = Control::new_alloc();
        theme::place(page, &yard, STAND);
        Self {
            stone: Control::new_alloc(),
            yard,
        }
    }

    /// Carves a new stone.
    fn carve(&mut self, name: &GString, dates: &GString, text: &GString, known: bool) {
        self.stone.queue_free();
        let mut grass = theme::surface(theme::GREEN.darkened(0.35), 90);
        grass.set_border_width_all(6);
        let grass = theme::panel(&grass);
        let mut stone = theme::surface(STONE, 10);
        stone.set_border_width_all(9);
        for corner in [Corner::TOP_LEFT, Corner::TOP_RIGHT] {
            stone.set_corner_radius(corner, 210);
        }
        stone.set_shadow_color(Color::from_rgba(0.05, 0.02, 0.04, 0.55));
        stone.set_shadow_size(22);
        let stone = theme::panel(&stone);
        self.stone = Control::new_alloc();
        theme::place(&mut self.yard, &self.stone, Rect2::default());
        theme::place(
            &mut self.stone,
            &grass,
            theme::rect(4.0, 640.0, 566.0, 88.0),
        );
        theme::place(
            &mut self.stone,
            &stone,
            theme::rect(62.0, 20.0, 450.0, 670.0),
        );
        let mut stone = stone.upcast::<Control>();
        let carved = Color::from_rgb(0.2, 0.19, 0.23);
        for (font, size, text, top, height) in [
            (Font::Slab, 76, &GString::from("†"), 40.0, 100.0),
            (Font::Slab, 40, name, 150.0, 104.0),
            (Font::Typewriter, 25, dates, 262.0, 40.0),
            (Font::Slab, 36, text, 330.0, 270.0),
        ] {
            let area = theme::rect(38.0, top, 374.0, height);
            Words::new(&mut stone, (font, size, carved), area)
                .centered()
                .with(text);
        }
        if !known {
            self.stone.set_modulate(Color::from_rgb(0.55, 0.5, 0.55));
        }
    }
}

impl Drop for Graves {
    fn drop(&mut self) {
        // When the whole screen goes away, the yard may be gone already.
        if self.yard.is_instance_valid() {
            self.yard.queue_free();
        }
    }
}

impl Page for Graves {
    fn layout(&self) -> Layout {
        Layout {
            area: SHELF,
            cell: CELL,
            gap: 10.0,
        }
    }

    fn fill(&mut self, set: &mut Set, desk: &Desk<'_>) {
        let root = desk.root;
        set.podium.set_visible(false);
        let profile = desk.progress.profile();
        let known = profile.epitaphs(desk.balance);
        let chosen = profile.grave_text(desk.balance);
        let texts = texts(desk);
        set.grid.fill(texts.len(), |cell, index| {
            let Some((id, source)) = texts.get(index) else {
                return theme::PAPER;
            };
            let area = theme::rect(20.0, 0.0, CELL.x - 40.0, CELL.y);
            if known.contains(&id.as_str()) {
                Words::line(cell, (Font::Text, 26, theme::INK), area)
                    .with(&root.tr(&format!("epitaph.{id}")));
                if chosen == Some(id) {
                    return Color::from_rgb(1.0, 0.87, 0.5);
                }
                return theme::PAPER;
            }
            theme::image(cell, "sign_lock", theme::rect(14.0, 8.0, 44.0, 44.0));
            let area = theme::rect(70.0, 0.0, CELL.x - 90.0, CELL.y);
            Words::line(cell, (Font::Text, 23, theme::INK), area).with(&condition(
                root,
                desk.balance,
                source,
            ));
            Color::from_rgb(0.62, 0.57, 0.55)
        });
    }

    fn describe(&mut self, set: &mut Set, desk: &Desk<'_>, hit: bool) {
        let root = desk.root;
        let texts = texts(desk);
        let Some((id, source)) = texts.get(set.grid.selected()) else {
            return;
        };
        let profile = desk.progress.profile();
        let known = profile.epitaphs(desk.balance).contains(&id.as_str());
        let duty = profile.on_duty(desk.balance);
        let who = duty.map_or("", |(character, _)| character.id.as_str());
        let name = heir(who, 0);
        let text = root.tr(&format!("epitaph.{id}"));
        let shown = if known {
            text
        } else {
            root.tr("graves.unknown")
        };
        let name = GString::from(name.as_str());
        self.carve(&name, &root.tr("graves.dates"), &shown, known);
        let mut sheet = set.dossier.clear();
        let area = theme::rect(LEFT, 14.0, WIDTH, 60.0);
        Words::line(&mut sheet, (Font::Slab, 38, theme::RED), area).with(&root.tr("graves.title"));
        theme::rule(&mut sheet, LEFT, 84.0, WIDTH);
        let area = theme::rect(LEFT, 100.0, WIDTH, 230.0);
        Words::new(&mut sheet, (Font::Text, 28, theme::INK), area).with(&root.tr("graves.text"));
        let chosen = profile.grave_text(desk.balance) == Some(id);
        if !known {
            let way = condition(root, desk.balance, source).to_string();
            let area = theme::rect(LEFT, 350.0, WIDTH, 120.0);
            Words::new(&mut sheet, (Font::Text, 28, theme::RED), area).with(&fill(
                &root.tr("price.needs"),
                "way",
                &way,
            ));
        } else if chosen {
            let area = theme::rect(150.0, 480.0, WIDTH - 210.0, 96.0);
            let mut stamp = theme::stamp(
                &mut sheet,
                &root.tr("graves.carved"),
                44,
                theme::GREEN,
                area,
            );
            if hit {
                theme::slam(&mut stamp);
            }
        }
        let action = (known && !chosen).then(|| root.tr("graves.carve"));
        set.dossier.offer(action, None);
    }

    fn confirm(&mut self, index: usize, desk: &mut Desk<'_>) -> Done {
        let texts = texts(desk);
        let Some((id, _)) = texts.get(index) else {
            return Done::Refused;
        };
        let balance = desk.balance;
        if desk.progress.profile().grave_text(balance) == Some(id) {
            return Done::Refused;
        }
        let done = desk
            .progress
            .change(|profile| profile.choose_epitaph(balance, id));
        done.map_or(Done::Refused, |()| Done::Chosen)
    }

    fn favorite(&self, desk: &Desk<'_>) -> usize {
        let chosen = desk.progress.profile().grave_text(desk.balance);
        let texts = texts(desk);
        let place = texts.iter().position(|(id, _)| Some(id.as_str()) == chosen);
        place.unwrap_or(0)
    }
}
