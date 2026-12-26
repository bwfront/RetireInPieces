//! Draws up a new town: streets, places worth visiting, and what stands in between.

use game_data::{District, Ground, SpotKind, TownPlan};

use crate::grid::Grid;
use crate::math::Rng;

/// Steps to the north, east, south, and west.
pub(crate) const SIDES: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)]; // not-balance: four sides
/// Lots compared for each place, so that places keep away from each other.
const TRIES: u8 = 7; // not-balance: search effort

/// What stands on a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Lot {
    pub(crate) ground: Ground,
    /// Index into the structures of the balance data.
    pub(crate) structure: Option<usize>,
}

/// A town on paper.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    pub(crate) grid: Grid,
    pub(crate) lots: Vec<Lot>,
    pub(crate) start: usize,
    pub(crate) bus_stop: usize,
}

/// Where the streets run along one side, starting next to the edge.
fn streets(rng: &mut Rng, count: usize, block: [u16; 2]) -> Vec<usize> {
    let [fewest, most] = block;
    let sizes: Vec<usize> = (fewest..=most).map(usize::from).collect();
    let mut lines = vec![1];
    let mut at = 1;
    while let Some(size) = rng.pick(&sizes) {
        at += size + 1;
        if at + 1 >= count {
            break;
        }
        lines.push(at);
    }
    lines
}

struct Draft {
    grid: Grid,
    lots: Vec<Lot>,
}

impl Draft {
    fn is_road(&self, cell: usize) -> bool {
        self.lots
            .get(cell)
            .is_some_and(|lot| lot.ground == Ground::Road)
    }

    fn set(&mut self, cell: usize, ground: Ground, structure: Option<usize>) {
        if let Some(lot) = self.lots.get_mut(cell) {
            *lot = Lot { ground, structure };
        }
    }

    /// Whether the street goes on to the north, east, south, and west.
    fn links(&self, cell: usize) -> [bool; SIDES.len()] {
        SIDES.map(|(east, south)| {
            let next = self.grid.step(cell, east, south);
            next.is_some_and(|next| self.is_road(next))
        })
    }

    fn degree(&self, cell: usize) -> usize {
        self.links(cell).iter().filter(|link| **link).count()
    }

    fn roads(&self) -> Vec<usize> {
        (0..self.lots.len())
            .filter(|cell| self.is_road(*cell))
            .collect()
    }

    fn is_connected(&self) -> bool {
        let roads = self.roads();
        let mut seen = vec![false; self.lots.len()];
        let mut open: Vec<usize> = roads.first().copied().into_iter().collect();
        let mut count = 0;
        while let Some(cell) = open.pop() {
            let Some(mark) = seen.get_mut(cell).filter(|mark| !**mark) else {
                continue;
            };
            *mark = true;
            count += 1;
            for (east, south) in SIDES {
                open.extend(
                    self.grid
                        .step(cell, east, south)
                        .filter(|next| self.is_road(*next)),
                );
            }
        }
        count == roads.len()
    }

    /// Takes a piece of street away, unless that would cut something off or leave a dead end.
    fn close(&mut self, piece: &[usize], ends: [usize; 2]) {
        for cell in piece {
            self.set(*cell, Ground::Grass, None);
        }
        if ends.iter().any(|end| self.degree(*end) < 2) || !self.is_connected() {
            for cell in piece {
                self.set(*cell, Ground::Road, None);
            }
        }
    }

    fn distance(&self, a: usize, b: usize) -> f32 {
        self.grid.center(a).distance(self.grid.center(b))
    }

    /// Free lots next to a street.
    fn free_lots(&self) -> Vec<usize> {
        (0..self.lots.len())
            .filter(|cell| self.lots.get(*cell) == Some(&Lot::default()) && self.degree(*cell) > 0)
            .collect()
    }

    /// Some free lot that is far away from everything in `taken`.
    /// Whether the only street is behind the building, seen from the camera in the south.
    fn hides_its_door(&self, cell: usize) -> bool {
        let [_, others @ ..] = self.links(cell);
        !others.contains(&true)
    }

    fn find_lot(&self, rng: &mut Rng, taken: &[usize], far_from: Option<usize>) -> Option<usize> {
        let mut free = self.free_lots();
        if free.iter().any(|cell| !self.hides_its_door(*cell)) {
            free.retain(|cell| !self.hides_its_door(*cell));
        }
        if let Some(start) = far_from {
            let distance = |cell: &usize| self.distance(*cell, start);
            let farthest = free.iter().map(distance).fold(0.0, f32::max);
            free.retain(|cell| distance(cell) >= farthest * 0.5);
        }
        let gap = |cell: usize| {
            taken
                .iter()
                .map(|other| self.distance(cell, *other))
                .fold(f32::MAX, f32::min)
        };
        (0..TRIES)
            .filter_map(|_| rng.pick(&free))
            .max_by(|a, b| gap(*a).total_cmp(&gap(*b)))
    }
}

/// All the streets of a district, with some pieces missing.
fn draw_streets(district: &District, tile: f32, rng: &mut Rng) -> (Draft, usize) {
    let (columns, rows) = (usize::from(district.columns), usize::from(district.rows));
    let mut draft = Draft {
        grid: Grid::new(district.columns, district.rows, tile),
        lots: vec![Lot::default(); columns * rows],
    };
    let across = streets(rng, columns, district.block);
    let down = streets(rng, rows, district.block);
    let cell = |column: usize, row: usize| row * columns + column;
    let last = |lines: &[usize]| lines.last().copied().unwrap_or(1);
    let mut pieces = Vec::new();
    for column in &across {
        for pair in down.windows(2) {
            if let [from, to] = pair {
                let piece: Vec<usize> = (from + 1..*to).map(|row| cell(*column, row)).collect();
                pieces.push((piece, [cell(*column, *from), cell(*column, *to)]));
            }
        }
    }
    for row in &down {
        for pair in across.windows(2) {
            if let [from, to] = pair {
                let piece: Vec<usize> = (from + 1..*to).map(|column| cell(column, *row)).collect();
                pieces.push((piece, [cell(*from, *row), cell(*to, *row)]));
            }
        }
    }
    for column in &across {
        for row in 1..=last(&down) {
            draft.set(cell(*column, row), Ground::Road, None);
        }
    }
    for row in &down {
        for column in 1..=last(&across) {
            draft.set(cell(column, *row), Ground::Road, None);
        }
    }
    for (piece, ends) in pieces {
        if rng.percent(district.closed_percent) {
            draft.close(&piece, ends);
        }
    }
    // The way into town comes from the south.
    let entrance = rng.pick(&across).unwrap_or(1);
    for row in last(&down) + 1..rows {
        draft.set(cell(entrance, row), Ground::Road, None);
    }
    (draft, cell(entrance, rows - 1))
}

/// A straight piece of street in the far half of the town.
fn find_bus_stop(draft: &Draft, start: usize, rng: &mut Rng) -> usize {
    let straight: Vec<usize> = draft
        .roads()
        .into_iter()
        .filter(|cell| {
            let [north, east, south, west] = draft.links(*cell);
            (north && south && !east && !west) || (east && west && !north && !south)
        })
        .collect();
    let distance = |cell: &usize| draft.distance(*cell, start);
    let farthest = straight.iter().map(distance).fold(0.0, f32::max);
    let far: Vec<usize> = straight
        .into_iter()
        .filter(|cell| distance(cell) >= farthest * 0.5)
        .collect();
    rng.pick(&far).unwrap_or(start)
}

impl Layout {
    /// Plans a town with this many targets of one structure.
    pub(crate) fn new(
        plan: &TownPlan,
        district: &District,
        (target, targets): (usize, u8),
        rng: &mut Rng,
    ) -> Self {
        let (mut draft, start) = draw_streets(district, plan.tile, rng);
        let bus_stop = find_bus_stop(&draft, start, rng);
        let with_spot = |spot: SpotKind| -> Vec<usize> {
            let list = plan
                .structures
                .iter()
                .enumerate()
                .filter(|(_, item)| item.spot == Some(spot));
            list.map(|(index, _)| index).collect()
        };
        let mut taken = vec![start, bus_stop];
        let wishes = [
            (vec![target], targets, true),
            (with_spot(SpotKind::Gear), district.gear, false),
            (with_spot(SpotKind::Medicine), district.medicine, false),
            (with_spot(SpotKind::Recruit), district.recruits, false),
        ];
        for (structures, count, far) in wishes {
            for _ in 0..count {
                let Some(structure) = rng.pick(&structures) else {
                    continue;
                };
                let from = far.then_some(start);
                if let Some(cell) = draft.find_lot(rng, &taken, from) {
                    let ground = plan.structures.get(structure).map(|item| item.ground);
                    draft.set(cell, ground.unwrap_or_default(), Some(structure));
                    taken.push(cell);
                }
            }
        }
        fill(&mut draft, plan, district, rng);
        let car = plan.plain("car");
        for cell in draft.roads() {
            let near = [start, bus_stop]
                .iter()
                .any(|other| draft.distance(cell, *other) < plan.tile + 1.0);
            if !near && rng.percent(district.cars_percent) {
                draft.set(cell, Ground::Road, car);
            }
        }
        Self {
            grid: draft.grid,
            lots: draft.lots,
            start,
            bus_stop,
        }
    }
}

fn fill(draft: &mut Draft, plan: &TownPlan, district: &District, rng: &mut Rng) {
    let lots: Vec<Option<usize>> = district
        .fill
        .iter()
        .flat_map(|fill| {
            let structure = fill.structure.as_ref().and_then(|id| plan.plain(id));
            (0..fill.weight).map(move |_| structure)
        })
        .collect();
    for cell in draft.free_lots() {
        if let Some(structure) = rng.pick(&lots).flatten() {
            let ground = plan.structures.get(structure).map(|item| item.ground);
            draft.set(cell, ground.unwrap_or_default(), Some(structure));
        }
    }
}

#[cfg(test)]
mod tests;
