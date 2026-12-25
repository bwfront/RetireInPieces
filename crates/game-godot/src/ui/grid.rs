//! Cells next to and below each other, as many as there are. Scrolls when they do not fit.
//!
//! The screen paints the cells: [`Grid::fill`] calls it once for each of them.

use godot::classes::{Control, Panel, StyleBoxFlat};
use godot::prelude::*;

use super::many;
use super::nav::{Nav, cycle};
use super::theme;
use crate::space::ease;

/// Room around the cells, because the selected one is a little larger.
const MARGIN: f32 = 12.0;
const BAR: f32 = 8.0;

/// Where the cells are. The height of the area decides how many rows are visible.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub(crate) area: Rect2,
    pub(crate) cell: Vector2,
    pub(crate) gap: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Moved,
    /// Confirmed or clicked the selected cell.
    Chose,
}

struct Cell {
    panel: Gd<Panel>,
    look: Gd<StyleBoxFlat>,
}

pub(crate) struct Grid {
    layout: Layout,
    /// Cuts off what is outside of the area.
    window: Gd<Control>,
    shelf: Gd<Control>,
    cells: Vec<Cell>,
    bar: Gd<Panel>,
    selected: usize,
    /// In pixels.
    scroll: f32,
    age: f32,
}

/// How many cells of this size fit into this much room.
fn fitting(room: f32, size: f32, gap: f32) -> usize {
    let fits = |count: &usize| many(*count).mul_add(size + gap, -gap) <= room + 1.0;
    (1..100).take_while(fits).last().unwrap_or(1)
}

/// The next selected cell. Rows go on in the next line, columns start over.
fn step(selected: usize, (x, y): (i8, i8), count: usize, columns: usize) -> usize {
    let last = count.saturating_sub(1);
    if x != 0 && columns > 1 {
        return cycle(selected, x, count);
    }
    match y {
        0 => selected.min(last),
        // The last row may be shorter.
        1.. if selected / columns < last / columns => (selected + columns).min(last),
        1.. => selected % columns,
        _ => selected.checked_sub(columns).unwrap_or_else(|| {
            let bottom = last / columns * columns + selected % columns;
            bottom.min(last)
        }),
    }
}

impl Layout {
    fn columns(&self) -> usize {
        fitting(self.area.size.x, self.cell.x, self.gap)
    }

    fn rows(&self) -> usize {
        fitting(self.area.size.y, self.cell.y, self.gap)
    }

    fn place(&self, index: usize) -> Vector2 {
        let columns = self.columns();
        Vector2::new(
            many(index % columns) * (self.cell.x + self.gap),
            many(index / columns) * (self.cell.y + self.gap),
        )
    }

    /// Scrolls as little as possible to show the row of the selected cell, in pixels.
    fn scrolled(&self, scroll: f32, selected: usize) -> f32 {
        let line = self.cell.y + self.gap;
        let row = selected / self.columns();
        let least = many((row + 1).saturating_sub(self.rows())) * line;
        scroll.max(least).min(many(row) * line)
    }
}

impl Grid {
    pub(crate) fn new(page: &mut Gd<Control>, layout: Layout) -> Self {
        let mut window = Control::new_alloc();
        window.set_clip_contents(true);
        theme::place(page, &window, layout.area.grow(MARGIN));
        let shelf = Control::new_alloc();
        theme::place(&mut window, &shelf, Rect2::default());
        let bar = theme::panel(&theme::surface(theme::GOLD, 4));
        theme::place(page, &bar, Rect2::default());
        Self {
            layout,
            window,
            shelf,
            cells: Vec::new(),
            bar,
            selected: 0,
            scroll: 0.0,
            age: 0.0,
        }
    }

    /// Paints all cells again. `paint` gets an empty cell and its number, and returns its color.
    pub(crate) fn fill(
        &mut self,
        count: usize,
        mut paint: impl FnMut(&mut Gd<Control>, usize) -> Color,
    ) {
        for mut old in self.shelf.get_children().iter_shared() {
            old.queue_free();
        }
        self.cells.clear();
        for index in 0..count {
            let mut look = theme::surface(theme::PAPER, 8);
            look.set_border_color(theme::GOLD);
            let mut panel = theme::panel(&look);
            panel.set_pivot_offset(self.layout.cell * 0.5);
            let place = self.layout.place(index) + Vector2::splat(MARGIN);
            let area = Rect2::new(place, self.layout.cell);
            theme::place(&mut self.shelf, &panel, area);
            let mut inside = panel.clone().upcast::<Control>();
            look.set_bg_color(paint(&mut inside, index));
            self.cells.push(Cell { panel, look });
        }
        self.select(self.selected);
        self.scroll = self.layout.scrolled(self.scroll, self.selected);
        self.draw(1.0);
    }

    pub(crate) const fn selected(&self) -> usize {
        self.selected
    }

    pub(crate) fn select(&mut self, index: usize) {
        self.selected = index.min(self.cells.len().saturating_sub(1));
    }

    pub(crate) fn update(&mut self, nav: &Nav) -> Option<Act> {
        self.age += nav.seconds;
        let before = self.selected;
        let columns = self.layout.columns();
        let steps = (nav.x, if nav.y == 0 { nav.wheel } else { nav.y });
        self.selected = step(self.selected, steps, self.cells.len(), columns);
        let inside = self.window.get_global_rect().contains_point(nav.mouse);
        let pointed = self.cells.iter().position(|cell| {
            let area = cell.panel.get_global_rect();
            inside && area.contains_point(nav.mouse)
        });
        // Cells that move below a resting mouse must not take over the selection.
        if let Some(index) = pointed.filter(|_| nav.mouse_moved || nav.click) {
            self.selected = index;
        }
        self.draw(ease(18.0, nav.seconds));
        if nav.confirm || (nav.click && pointed.is_some()) {
            return (!self.cells.is_empty()).then_some(Act::Chose);
        }
        (before != self.selected).then_some(Act::Moved)
    }

    fn draw(&mut self, share: f32) {
        let layout = self.layout;
        let wanted = layout.scrolled(self.scroll, self.selected);
        self.scroll = (wanted - self.scroll).mul_add(share, self.scroll);
        if (wanted - self.scroll).abs() < 0.5 {
            self.scroll = wanted;
        }
        self.shelf.set_position(Vector2::new(0.0, -self.scroll));
        let pulse = (self.age * 5.0).sin().mul_add(0.006, 1.024);
        for (index, cell) in self.cells.iter_mut().enumerate() {
            let chosen = index == self.selected;
            cell.look.set_border_width_all(if chosen { 7 } else { 0 });
            let size = if chosen { pulse } else { 1.0 };
            cell.panel.set_scale(Vector2::splat(size));
            cell.panel.set_z_index(i32::from(chosen));
        }
        let rows = self.cells.len().div_ceil(layout.columns());
        let shown = many(layout.rows()) / many(rows).max(1.0);
        if shown >= 1.0 {
            self.bar.set_size(Vector2::ZERO);
            return;
        }
        let height = layout.area.size.y;
        let all = many(rows).mul_add(layout.cell.y + layout.gap, -layout.gap);
        let top = height.mul_add(self.scroll / all, layout.area.position.y);
        let left = layout.area.end().x + 10.0;
        self.bar.set_position(Vector2::new(left, top));
        self.bar.set_size(Vector2::new(BAR, height * shown));
    }
}

#[cfg(test)]
mod tests {
    use super::{Layout, Rect2, Vector2, step};

    #[test]
    fn the_selection_stays_on_the_cells() {
        // Two full rows and one with a single cell.
        let (columns, count) = (4, 9);
        let go = |from, way| step(from, way, count, columns);
        assert_eq!(go(0, (1, 0)), 1);
        assert_eq!(go(0, (-1, 0)), count - 1);
        assert_eq!(go(1, (0, 1)), 5);
        assert_eq!(go(5, (0, 1)), count - 1);
        assert_eq!(go(count - 1, (0, 1)), 0);
        assert_eq!(go(2, (0, -1)), count - 1);
        for way in [(1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)] {
            for selected in 0..count {
                assert!(go(selected, way) < count);
            }
            assert_eq!(step(0, way, 0, columns), 0);
        }
        assert_eq!(step(3, (1, 0), 9, 1), 3, "a list has no sides");
    }

    #[test]
    fn scrolling_shows_the_selected_row() {
        let layout = Layout {
            area: Rect2::new(Vector2::ZERO, Vector2::new(320.0, 320.0)),
            cell: Vector2::new(100.0, 100.0),
            gap: 10.0,
        };
        assert_eq!((layout.columns(), layout.rows()), (3, 3));
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(near(layout.scrolled(0.0, 8), 0.0));
        assert!(near(layout.scrolled(0.0, 9), 110.0));
        assert!(near(layout.scrolled(330.0, 3), 110.0));
    }
}
