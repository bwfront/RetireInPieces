use crate::grid::Grid;
use crate::{Town, Vec2};

/// Routes use cells of this size and keep this much distance to walls.
const CELL: f32 = 2.0;
const CLEARANCE: f32 = 1.0;
/// Relative cost of a step along the grid and of a diagonal one.
const STRAIGHT: u32 = 5; // not-balance: 5 and 7 are close to 1 and the square root of 2
const DIAGONAL: u32 = 7; // not-balance: see above
const FAR: u32 = u32::MAX;
const QUEUES: usize = 8; // not-balance: one more than the most expensive step

/// The way around buildings to the closest of several targets, from everywhere at once.
#[derive(Debug, Clone)]
pub struct Routes {
    grid: Grid,
    /// Neighbors of each cell that can be reached, and what the step costs.
    neighbors: Vec<Vec<(usize, u32)>>,
    costs: Vec<u32>,
}

/// Neighbors that can be reached without cutting a corner.
fn neighbors(grid: &Grid, open: &[bool], cell: usize) -> Vec<(usize, u32)> {
    let is_open = |cell: usize| open.get(cell) == Some(&true);
    let around = [-1, 0, 1]
        .into_iter()
        .flat_map(|east| [-1, 0, 1].map(|south| (east, south)))
        .filter(|step| *step != (0, 0));
    around
        .filter_map(|(east, south)| {
            let next = grid.step(cell, east, south)?;
            let straight = east == 0 || south == 0;
            let free = is_open(next)
                && (straight
                    || (is_open(grid.step(cell, east, 0)?) && is_open(grid.step(cell, 0, south)?)));
            free.then_some((next, if straight { STRAIGHT } else { DIAGONAL }))
        })
        .collect()
}

impl Routes {
    pub fn new(town: &Town) -> Self {
        let width = town.reach().x.max(town.reach().y) * 2.0;
        let cells = (0..u16::MAX)
            .find(|cells| f32::from(*cells) * CELL >= width)
            .unwrap_or_default();
        let grid = Grid::new(cells, cells, CELL);
        let open: Vec<bool> = (0..grid.len())
            .map(|cell| !town.is_blocked(grid.center(cell), CLEARANCE))
            .collect();
        Self {
            costs: vec![FAR; grid.len()],
            neighbors: (0..grid.len())
                .map(|cell| neighbors(&grid, &open, cell))
                .collect(),
            grid,
        }
    }

    /// Finds all routes again, now to these targets.
    pub fn update(&mut self, targets: impl IntoIterator<Item = Vec2>) {
        let mut costs = vec![FAR; self.grid.len()];
        // Steps cost less than there are queues, so cells of the same cost always wait together.
        let mut queues: [Vec<usize>; QUEUES] = std::array::from_fn(|_| Vec::new());
        let queue = |cost: u32| usize::try_from(cost).unwrap_or(0) % QUEUES;
        for target in targets {
            let cell = self.grid.cell(target);
            if let (Some(cost), Some(first)) = (costs.get_mut(cell), queues.first_mut()) {
                *cost = 0;
                first.push(cell);
            }
        }
        let mut cost = 0;
        while queues.iter().any(|queue| !queue.is_empty()) {
            let cells = queues.get_mut(queue(cost)).map(std::mem::take);
            for cell in cells.into_iter().flatten() {
                if costs.get(cell) != Some(&cost) {
                    continue;
                }
                for (next, step) in self.neighbors.get(cell).into_iter().flatten().copied() {
                    if let Some(best) = costs.get_mut(next).filter(|best| cost + step < **best) {
                        *best = cost + step;
                        if let Some(later) = queues.get_mut(queue(cost + step)) {
                            later.push(next);
                        }
                    }
                }
            }
            cost += 1;
        }
        self.costs = costs;
    }

    /// Where to go from here. `None` at the target and where no route exists.
    pub fn direction(&self, from: Vec2) -> Option<Vec2> {
        let cell = self.grid.cell(from);
        let cost = |cell: usize| self.costs.get(cell).copied().unwrap_or(FAR);
        let best = self
            .neighbors
            .get(cell)?
            .iter()
            .map(|(next, step)| (cost(*next).saturating_add(*step), *next))
            .min()
            .filter(|(total, next)| *total != FAR && cost(*next) < cost(cell))?;
        (self.grid.center(best.1) - from).direction()
    }
}
