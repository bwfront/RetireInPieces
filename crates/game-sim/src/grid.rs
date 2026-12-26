use crate::Vec2;

/// Square cells around the middle of the map. Cells count from the north-west corner.
#[derive(Debug, Clone)]
pub(crate) struct Grid {
    /// Centers of the columns from west to east, and of the rows from north to south.
    xs: Vec<f32>,
    ys: Vec<f32>,
    half: f32,
}

impl Grid {
    pub(crate) fn new(columns: u16, rows: u16, cell: f32) -> Self {
        let centers = |count: u16| {
            let middle = f32::from(count) * 0.5;
            (0..count).map(move |index| (f32::from(index) + 0.5 - middle) * cell)
        };
        Self {
            xs: centers(columns).collect(),
            ys: centers(rows).map(|y| -y).collect(),
            half: cell * 0.5,
        }
    }

    pub(crate) const fn len(&self) -> usize {
        self.xs.len() * self.ys.len()
    }

    /// From the middle of the map to its edges.
    pub(crate) fn reach(&self) -> Vec2 {
        let last = |centers: &[f32]| {
            centers
                .last()
                .map_or(0.0, |center| center.abs() + self.half)
        };
        Vec2::new(last(&self.xs), last(&self.ys))
    }

    /// The cell at this point. Points outside belong to the closest cell at the edge.
    pub(crate) fn cell(&self, point: Vec2) -> usize {
        let column = self.xs.partition_point(|x| x + self.half <= point.x);
        let row = self.ys.partition_point(|y| y - self.half >= point.y);
        let within = |index: usize, count: usize| index.min(count.saturating_sub(1));
        within(row, self.ys.len()) * self.xs.len() + within(column, self.xs.len())
    }

    pub(crate) fn center(&self, cell: usize) -> Vec2 {
        let at = |centers: &[f32], index: usize| centers.get(index).copied().unwrap_or_default();
        let columns = self.xs.len().max(1);
        Vec2::new(at(&self.xs, cell % columns), at(&self.ys, cell / columns))
    }

    /// The cell some steps to the east and south, or `None` outside the map.
    pub(crate) fn step(&self, cell: usize, east: isize, south: isize) -> Option<usize> {
        let columns = self.xs.len().max(1);
        let column = (cell % columns).checked_add_signed(east)?;
        let row = (cell / columns).checked_add_signed(south)?;
        (column < columns && row < self.ys.len()).then_some(row * columns + column)
    }
}
