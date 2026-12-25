//! Index cards at the top of a screen with several pages.

use godot::classes::{Control, Panel, StyleBoxFlat};
use godot::prelude::*;

use super::many;
use super::nav::{Nav, cycle};
use super::theme::{self, Font};
use super::words::Words;

const TOP: f32 = 176.0;
const LEFT: f32 = 96.0;
const TAB: Vector2 = Vector2::new(280.0, 54.0);

pub(crate) struct Tabs {
    headers: Vec<(Gd<Panel>, Gd<StyleBoxFlat>)>,
    open: usize,
}

impl Tabs {
    /// `news` marks the pages with something new. A single page needs no index card.
    pub(crate) fn new(page: &mut Gd<Control>, tabs: &[(GString, bool)], open: usize) -> Self {
        let headers = tabs.iter().enumerate().map(|(index, (title, news))| {
            let look = theme::surface(theme::OLD_PAPER, 8);
            let panel = theme::panel(&look);
            let left = many(index).mul_add(TAB.x + 8.0, LEFT);
            theme::place(page, &panel, Rect2::new(Vector2::new(left, TOP), TAB));
            panel.clone().set_visible(tabs.len() > 1);
            let mut inside = panel.clone().upcast::<Control>();
            let area = theme::rect(12.0, 0.0, TAB.x - 24.0, TAB.y);
            Words::line(&mut inside, (Font::Slab, 25, theme::INK), area)
                .centered()
                .with(title);
            if *news {
                theme::badge(&mut inside, Vector2::new(TAB.x - 10.0, 6.0), 40.0);
            }
            (panel, look)
        });
        let mut tabs = Self {
            headers: headers.collect(),
            open,
        };
        tabs.draw();
        tabs
    }

    pub(crate) const fn open(&self) -> usize {
        self.open
    }

    /// Returns whether another page is open now.
    pub(crate) fn update(&mut self, nav: &Nav) -> bool {
        let before = self.open;
        let on = |panel: &Gd<Panel>| {
            panel.is_visible_in_tree() && panel.get_global_rect().contains_point(nav.mouse)
        };
        let clicked = self.headers.iter().position(|(panel, _)| on(panel));
        self.open = clicked
            .filter(|_| nav.click)
            .unwrap_or_else(|| cycle(self.open, nav.tab, self.headers.len()));
        if self.open != before {
            self.draw();
        }
        self.open != before
    }

    fn draw(&mut self) {
        for (index, (_, look)) in self.headers.iter_mut().enumerate() {
            look.set_bg_color(if index == self.open {
                theme::GOLD
            } else {
                Color {
                    a: 0.6,
                    ..theme::OLD_PAPER
                }
            });
        }
    }
}
