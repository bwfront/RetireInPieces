//! A grid of items on the left, and everything about the selected one on the right.
//!
//! The screen decides what is in it: it hands over [`Tab`]s full of [`Item`]s and gets back an
//! [`Act`]. After something has changed, for example because an item was bought, it calls
//! [`Catalog::refill`] with the new tabs; the selection stays where it is.

use godot::classes::{Control, Label, Panel, StyleBoxFlat};
use godot::global::VerticalAlignment;
use godot::prelude::*;

use super::many;
use super::nav::{Nav, cycle};
use super::preview::Preview;
use super::text::IconText;
use super::theme::{self, Font};
use crate::device::Device;

/// Tiles per row, and rows on the screen at the same time.
const COLUMNS: usize = 4;
const ROWS: usize = 3;
const TILE: Vector2 = Vector2::new(250.0, 206.0);
const GAP: f32 = 14.0;
/// The upper left corner of the first tile.
const GRID: Vector2 = Vector2::new(96.0, 262.0);
const TABS_TOP: f32 = 190.0;
const TAB: Vector2 = Vector2::new(270.0, 52.0);
/// The detail panel, and the picture in it.
const DETAIL: Rect2 = Rect2::new(Vector2::new(1200.0, 190.0), Vector2::new(624.0, 732.0));
const PICTURE: Rect2 = Rect2::new(Vector2::new(32.0, 24.0), Vector2::new(560.0, 300.0));

/// What the player can do with an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// Not possible yet. The note says why.
    Locked,
    /// Confirm does something: buy it, or pick it.
    Available,
    /// Already there.
    Owned,
}

/// Something to look at. All texts are translated already.
#[derive(Clone, Debug)]
pub(crate) struct Item {
    pub(crate) title: GString,
    /// What it does.
    pub(crate) text: GString,
    /// The price in short, for the tile.
    pub(crate) tag: GString,
    /// The price or a condition in detail, below the text.
    pub(crate) note: GString,
    pub(crate) state: State,
    /// The word on the stamp, such as "PAID".
    pub(crate) stamp: Option<GString>,
    /// The name of a model without the ending.
    pub(crate) model: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct Tab {
    pub(crate) title: GString,
    pub(crate) items: Vec<Item>,
}

/// What the player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Moved,
    /// Confirmed an available item: tab and index.
    Chose(usize, usize),
    /// Confirmed an item that is locked or owned.
    Refused,
}

struct Tile {
    panel: Gd<Panel>,
    look: Gd<StyleBoxFlat>,
    /// The index of the item.
    item: usize,
}

pub(crate) struct Catalog {
    page: Gd<Control>,
    tabs: Vec<Tab>,
    tab: usize,
    /// The selected item of every tab.
    selected: Vec<usize>,
    headers: Vec<(Gd<Panel>, Gd<StyleBoxFlat>)>,
    grid: Gd<Control>,
    /// The first visible row.
    first: usize,
    tiles: Vec<Tile>,
    scroll: Gd<Label>,
    detail: Gd<Control>,
    preview: Preview,
    title: Gd<Label>,
    text: Gd<Label>,
    note: Gd<Label>,
    action: IconText,
    /// What the confirm button does, with `{confirm}` in it.
    verb: GString,
    stamp: Option<Gd<Control>>,
    age: f32,
}

/// The next selected item. Rows end at the edges, columns start over.
fn step(selected: usize, x: i8, y: i8, count: usize) -> usize {
    let last = count.saturating_sub(1);
    if x != 0 {
        return cycle(selected, x, count);
    }
    match y {
        0 => selected.min(last),
        // The last row may be shorter.
        1.. if selected / COLUMNS < last / COLUMNS => (selected + COLUMNS).min(last),
        1.. => selected % COLUMNS,
        _ => selected.checked_sub(COLUMNS).unwrap_or_else(|| {
            let bottom = last / COLUMNS * COLUMNS + selected % COLUMNS;
            bottom.min(last)
        }),
    }
}

/// Scrolls as little as possible to show the row.
fn scrolled(first: usize, row: usize) -> usize {
    first.min(row).max((row + 1).saturating_sub(ROWS))
}

impl Catalog {
    /// `verb` explains the confirm button, such as "{confirm} buy".
    pub(crate) fn new(page: &Gd<Control>, tabs: Vec<Tab>, verb: GString) -> Self {
        let mut page = page.clone();
        let detail = theme::panel(&theme::paper());
        theme::place(&mut page, &detail, DETAIL);
        let mut detail = detail.upcast::<Control>();
        let mut desk = theme::surface(theme::OLD_PAPER, 6);
        desk.set_border_width_all(3);
        theme::place(&mut detail, &theme::panel(&desk), PICTURE);
        let preview = Preview::new(&mut detail, PICTURE.grow(-6.0));
        let mut line = |kind, size, color, top: f32, height: f32| {
            let mut label = theme::label(kind, size, color);
            label.set_vertical_alignment(VerticalAlignment::CENTER);
            theme::place(&mut detail, &label, theme::rect(36.0, top, 552.0, height));
            label
        };
        let title = line(Font::Slab, 38, theme::RED, 338.0, 100.0);
        let text = line(Font::Text, 29, theme::INK, 450.0, 130.0);
        let note = line(Font::Typewriter, 25, theme::FADED_INK, 590.0, 66.0);
        theme::rule(&mut detail, 36.0, 442.0, 552.0);
        theme::rule(&mut detail, 36.0, 588.0, 552.0);
        let area = theme::rect(36.0, 664.0, 552.0, 56.0);
        let action = IconText::new(&mut detail, 30, theme::INK, area);
        let grid = Control::new_alloc();
        theme::place(&mut page, &grid, Rect2::default());
        let mut scroll = theme::label(Font::Typewriter, 24, theme::PAPER);
        theme::center(&mut scroll);
        let width = many(COLUMNS).mul_add(TILE.x + GAP, -GAP);
        let below = many(ROWS).mul_add(TILE.y + GAP, GRID.y);
        let area = theme::rect(GRID.x, below - 4.0, width, 34.0);
        theme::place(&mut page, &scroll, area);
        let mut catalog = Self {
            page,
            selected: vec![0; tabs.len()],
            tabs,
            tab: 0,
            headers: Vec::new(),
            grid,
            first: 0,
            tiles: Vec::new(),
            scroll,
            detail,
            preview,
            title,
            text,
            note,
            action,
            verb,
            stamp: None,
            age: 0.0,
        };
        catalog.head();
        catalog.lay();
        catalog.describe(false);
        catalog
    }

    /// Shows other items after something has changed. A new stamp hits the paper.
    pub(crate) fn refill(&mut self, tabs: Vec<Tab>) {
        self.tabs = tabs;
        self.selected.resize(self.tabs.len(), 0);
        self.lay();
        self.describe(true);
    }

    /// The selected tab and item.
    pub(crate) fn selected(&self) -> (usize, usize) {
        (self.tab, self.selected.get(self.tab).copied().unwrap_or(0))
    }

    fn items(&self) -> &[Item] {
        self.tabs.get(self.tab).map_or(&[], |tab| &tab.items)
    }

    /// The titles of the tabs.
    fn head(&mut self) {
        for (index, tab) in self.tabs.iter().enumerate() {
            let look = theme::surface(theme::OLD_PAPER, 8);
            let panel = theme::panel(&look);
            let left = many(index).mul_add(TAB.x + 8.0, GRID.x);
            let area = Rect2::new(Vector2::new(left, TABS_TOP), TAB);
            theme::place(&mut self.page, &panel, area);
            let mut title = theme::label(Font::Slab, 25, theme::INK);
            theme::center(&mut title);
            title.set_text(&tab.title);
            let mut header = panel.clone().upcast::<Control>();
            theme::place(&mut header, &title, Rect2::new(Vector2::ZERO, TAB));
            self.headers.push((panel, look));
        }
    }

    /// Puts the visible tiles on the page.
    fn lay(&mut self) {
        for mut old in self.grid.get_children().iter_shared() {
            old.queue_free();
        }
        self.tiles.clear();
        for (index, (_, look)) in self.headers.iter_mut().enumerate() {
            let open = index == self.tab;
            look.set_bg_color(if open {
                theme::GOLD
            } else {
                Color {
                    a: 0.6,
                    ..theme::OLD_PAPER
                }
            });
        }
        let (_, selected) = self.selected();
        self.first = scrolled(self.first, selected / COLUMNS);
        let count = self.items().len();
        let shown = self.first * COLUMNS..(self.first + ROWS) * COLUMNS;
        let mut tiles = Vec::new();
        let mut grid = self.grid.clone();
        for (index, item) in self.items().iter().enumerate() {
            if shown.contains(&index) {
                let place = index - shown.start;
                let shift = Vector2::new(
                    many(place % COLUMNS) * (TILE.x + GAP),
                    many(place / COLUMNS) * (TILE.y + GAP),
                );
                tiles.push(tile(&mut grid, item, index, GRID + shift));
            }
        }
        self.tiles = tiles;
        let rows = count.div_ceil(COLUMNS);
        self.scroll.set_visible(rows > ROWS);
        let text = format!("{} / {count}", selected + 1);
        self.scroll.set_text(&text);
    }

    /// Fills the detail panel.
    fn describe(&mut self, hit: bool) {
        if let Some(mut old) = self.stamp.take() {
            old.queue_free();
        }
        let (_, selected) = self.selected();
        let Some(item) = self.items().get(selected).cloned() else {
            return;
        };
        self.preview.show(item.model.as_deref());
        self.title.set_text(&item.title);
        self.text.set_text(&item.text);
        self.note.set_text(&item.note);
        self.note.add_theme_color_override(
            "font_color",
            if item.state == State::Locked {
                theme::RED
            } else {
                theme::FADED_INK
            },
        );
        self.action
            .label()
            .set_visible(item.state == State::Available);
        if let Some(text) = &item.stamp {
            let color = if item.state == State::Locked {
                theme::RED
            } else {
                theme::GREEN
            };
            let area = theme::rect(300.0, 252.0, 290.0, 84.0);
            let mut stamp = theme::stamp(&mut self.detail, text, 38, color, area);
            if hit {
                theme::slam(&mut stamp);
            }
            self.stamp = Some(stamp);
        }
    }

    pub(crate) fn update(&mut self, nav: &Nav, device: Device) -> Option<Act> {
        self.age += nav.seconds;
        self.preview.update(nav.seconds);
        self.action.set(&self.verb, device);
        let before = self.selected();
        let on = |panel: &Gd<Panel>| panel.get_global_rect().contains_point(nav.mouse);
        let clicked = self.headers.iter().position(|(panel, _)| on(panel));
        self.tab = clicked
            .filter(|_| nav.click)
            .unwrap_or_else(|| cycle(self.tab, nav.tab, self.tabs.len()));
        let count = self.items().len();
        let pointed = self.tiles.iter().find(|tile| on(&tile.panel));
        let pointed = pointed
            .map(|tile| tile.item)
            .filter(|_| self.tab == before.0);
        if let Some(selected) = self.selected.get_mut(self.tab) {
            *selected = step(*selected, nav.x, nav.y, count);
            if let Some(index) = pointed.filter(|_| nav.mouse_moved || nav.click) {
                *selected = index;
            }
        }
        let now = self.selected();
        if now != before {
            if now.0 != before.0 {
                self.first = 0;
            }
            self.lay();
            self.describe(false);
        }
        self.draw();
        if nav.confirm || (nav.click && pointed.is_some()) {
            let open = self.items().get(now.1).map(|item| item.state);
            return Some(match open? {
                State::Available => Act::Chose(now.0, now.1),
                State::Locked | State::Owned => Act::Refused,
            });
        }
        (now != before).then_some(Act::Moved)
    }

    fn draw(&mut self) {
        let (_, selected) = self.selected();
        let pulse = (self.age * 5.0).sin().mul_add(0.008, 1.035);
        for tile in &mut self.tiles {
            let chosen = tile.item == selected;
            tile.look.set_border_width_all(if chosen { 7 } else { 0 });
            let size = if chosen { pulse } else { 1.0 };
            tile.panel.set_scale(Vector2::splat(size));
            tile.panel.set_z_index(i32::from(chosen));
        }
    }
}

fn tile(grid: &mut Gd<Control>, item: &Item, index: usize, place: Vector2) -> Tile {
    let color = match item.state {
        State::Locked => Color::from_rgb(0.62, 0.57, 0.53),
        State::Available => theme::PAPER,
        State::Owned => Color::from_rgb(0.85, 0.89, 0.74),
    };
    let mut look = theme::surface(color, 8);
    look.set_border_color(theme::GOLD);
    let mut panel = theme::panel(&look);
    panel.set_pivot_offset(TILE * 0.5);
    theme::place(grid, &panel, Rect2::new(place, TILE));
    let mut inside = panel.clone().upcast::<Control>();
    let picture = theme::rect(12.0, 6.0, TILE.x - 24.0, 104.0);
    if let Some(name) = &item.model {
        Preview::still(&mut inside, picture, name);
    }
    let mut title = theme::label(Font::Text, 24, theme::INK);
    theme::center(&mut title);
    title.set_text(&item.title);
    let area = theme::rect(10.0, 108.0, TILE.x - 20.0, 60.0);
    theme::place(&mut inside, &title, area);
    let mut note = theme::label(Font::Typewriter, 19, theme::FADED_INK);
    theme::center(&mut note);
    note.set_text(&item.tag);
    let area = theme::rect(8.0, 170.0, TILE.x - 16.0, 30.0);
    theme::place(&mut inside, &note, area);
    Tile {
        panel,
        look,
        item: index,
    }
}

#[cfg(test)]
mod tests {
    use super::{COLUMNS, ROWS, scrolled, step};

    #[test]
    fn the_selection_stays_on_the_items() {
        // Two full rows and one with a single item.
        let count = COLUMNS * 2 + 1;
        assert_eq!(step(0, 1, 0, count), 1);
        assert_eq!(step(0, -1, 0, count), count - 1);
        assert_eq!(step(1, 0, 1, count), 1 + COLUMNS);
        assert_eq!(step(1 + COLUMNS, 0, 1, count), count - 1);
        assert_eq!(step(count - 1, 0, 1, count), 0);
        assert_eq!(step(2, 0, -1, count), count - 1);
        for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)] {
            for selected in 0..count {
                assert!(step(selected, x, y, count) < count);
            }
            assert_eq!(step(0, x, y, 0), 0);
        }
    }

    #[test]
    fn scrolling_shows_the_selected_row() {
        assert_eq!(scrolled(0, ROWS - 1), 0);
        assert_eq!(scrolled(0, ROWS), 1);
        assert_eq!(scrolled(3, 1), 1);
    }
}
