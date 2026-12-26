//! Finds the enemies around a place without looking at all of them.

use std::ops::Range;

use game_data::Enemy as Stats;

use crate::{Enemy, Vec2};

/// Side of a cell in meters.
const CELL: f32 = 2.0;
/// Cells repeat after this many in both directions, so a town can have any size. A power of 2.
const CELLS: u32 = 64; // not-balance: fast search
/// Whoever is larger than this is on an extra list, or everyone would have to search farther.
const LARGE: f32 = 0.8; // not-balance: fast search

/// Who is where.
#[derive(Debug)]
pub(crate) struct Herd {
    /// Where each cell begins in the list, and one more for the end.
    starts: Vec<usize>,
    /// Indexes into the enemies, cell by cell, except for the large ones.
    list: Vec<usize>,
    large: Vec<usize>,
}

/// The number of the cell along one direction. Only the difference between two numbers matters.
fn along(at: f32) -> u32 {
    // Between 2^23 and 2^24, the last bits of a number are the number itself.
    const SHIFT: f32 = 12_582_912.0; // not-balance: 1.5 * 2^23
    (at / CELL + SHIFT).to_bits()
}

fn slot(column: u32, row: u32) -> usize {
    let slot = (row % CELLS) * CELLS + column % CELLS;
    usize::try_from(slot).unwrap_or(0)
}

impl Herd {
    pub(crate) fn new(enemies: &[Enemy], kinds: &[Stats]) -> Self {
        let mut large = Vec::new();
        let mut small = Vec::with_capacity(enemies.len());
        // First the end of every cell, and then each enemy takes the place before it.
        let mut starts = vec![0_usize; slot(CELLS - 1, CELLS - 1) + 2];
        for (index, enemy) in enemies.iter().enumerate() {
            let kind = kinds.get(enemy.kind);
            if kind.is_some_and(|kind| kind.radius * enemy.size > LARGE) {
                large.push(index);
                continue;
            }
            let slot = slot(along(enemy.position.x), along(enemy.position.y));
            small.push((index, slot));
            if let Some(count) = starts.get_mut(slot) {
                *count += 1;
            }
        }
        let mut sum = 0;
        for start in &mut starts {
            sum += *start;
            *start = sum;
        }
        let mut list = vec![0; small.len()];
        for (index, slot) in small.into_iter().rev() {
            if let Some(start) = starts.get_mut(slot) {
                *start = start.saturating_sub(1);
                if let Some(place) = list.get_mut(*start) {
                    *place = index;
                }
            }
        }
        Self {
            starts,
            list,
            large,
        }
    }

    /// Indexes of everyone in the order of the cells, and of the large ones.
    pub(crate) fn lists(&self) -> (&[usize], &[usize]) {
        (&self.list, &self.large)
    }

    /// The parts of the first list with everyone who may touch the rectangle around these two
    /// points, grown by `reach`, and with some others.
    pub(crate) fn parts(
        &self,
        from: Vec2,
        to: Vec2,
        reach: f32,
    ) -> impl Iterator<Item = Range<usize>> {
        let reach = reach + LARGE;
        let range = |a: f32, b: f32| {
            let first = along(a.min(b) - reach);
            let last = along(a.max(b) + reach);
            // Never the same cell twice.
            (first, last.min(first + CELLS - 1))
        };
        let (west, east) = range(from.x, to.x);
        let (south, north) = range(from.y, to.y);
        let start = |slot: usize| self.starts.get(slot).copied().unwrap_or(0);
        (south..=north).flat_map(move |row| {
            let (first, last) = (slot(west, row), slot(east, row));
            if first <= last {
                [start(first)..start(last + 1), 0..0]
            } else {
                // The row goes on at its beginning.
                let (begin, end) = (slot(0, row), slot(CELLS - 1, row));
                [start(first)..start(end + 1), start(begin)..start(last + 1)]
            }
        })
    }

    /// Indexes of everyone who may touch this rectangle, and of some others.
    pub(crate) fn around(&self, from: Vec2, to: Vec2, reach: f32) -> impl Iterator<Item = usize> {
        let parts = self.parts(from, to, reach);
        let close = parts.flat_map(|part| self.list.get(part).unwrap_or_default());
        self.large.iter().chain(close).copied()
    }
}

/// Finds someone by ID. Enemies are always in the order of their IDs, because every new one gets a
/// higher number and comes last.
pub(crate) fn index_of(enemies: &[Enemy], id: u32) -> Option<usize> {
    enemies.binary_search_by_key(&id, |enemy| enemy.id).ok()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{Herd, index_of};
    use crate::math::Rng;
    use crate::tests::{add_kind, quiet};
    use crate::{Vec2, World};

    #[test]
    fn the_herd_never_forgets_anyone_close() -> Result<(), Box<dyn Error>> {
        let mut world: World = quiet(1)?;
        let mut rng = Rng::new(5);
        for _ in 0..400 {
            let place = Vec2::new(rng.range(-150.0, 150.0), rng.range(-150.0, 150.0));
            add_kind(&mut world, "scooter", place);
        }
        let enemies = &world.enemies;
        let herd = Herd::new(enemies, &world.balance.enemies);
        for _ in 0..300 {
            let from = Vec2::new(rng.range(-160.0, 160.0), rng.range(-160.0, 160.0));
            let to = from + Vec2::new(rng.range(-9.0, 9.0), rng.range(-9.0, 9.0));
            let reach = rng.range(0.0, 20.0);
            let mut found: Vec<usize> = herd.around(from, to, reach).collect();
            found.sort_unstable();
            let count = found.len();
            found.dedup();
            assert_eq!(found.len(), count, "nobody is found twice");
            for (index, enemy) in enemies.iter().enumerate() {
                let close = enemy
                    .position
                    .distance(from)
                    .min(enemy.position.distance(to))
                    < reach;
                assert!(!close || found.contains(&index));
            }
        }
        for (index, enemy) in enemies.iter().enumerate() {
            assert_eq!(index_of(enemies, enemy.id), Some(index));
        }
        assert_eq!(index_of(enemies, u32::MAX), None);
        Ok(())
    }
}
