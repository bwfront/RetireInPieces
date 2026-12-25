//! Pension points on the ground, on their way to a pensioner, and the magnets that call them all.

use game_sim::{Point, World};
use godot::builtin::Transform3D;
use godot::classes::Node3D;
use godot::obj::Gd;

use crate::batch::{Batch, mesh};
use crate::space::{ground, upright};

/// From how many points on something else lies there, and how big the models are.
const SIZES: [(&str, u32, f32); 3] = [
    ("point_small", 0, 1.35),
    ("point_big", 5, 1.5),
    ("point_huge", 30, 1.5),
];

pub(crate) struct Savings {
    /// In the same order as `SIZES`.
    points: Vec<Batch>,
    magnets: Batch,
    age: f32,
}

fn is_size(worth: u32, size: usize) -> bool {
    let fitting = SIZES.iter().rposition(|(_, least, _)| worth >= *least);
    fitting == Some(size)
}

impl Savings {
    pub(crate) fn new(root: &mut Gd<Node3D>, world: &World) -> Option<Self> {
        let most = i32::try_from(world.balance().growth.points.most).ok()?;
        let points = SIZES
            .iter()
            .map(|(id, ..)| Some(Batch::new(root, &mesh(id)?, most, false)))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            points,
            magnets: Batch::new(root, &mesh("magnet")?, 12, true),
            age: 0.0,
        })
    }

    fn place(&self, point: &Point, size: f32) -> Transform3D {
        // Neighbors do not turn in step.
        let phase = point.position.x.mul_add(1.7, point.position.y * 2.3);
        let (height, haste) = if point.to.is_some() {
            (0.5, 12.0)
        } else {
            (self.age.mul_add(4.0, phase).sin().mul_add(0.08, 0.1), 2.5)
        };
        let turn = self.age.mul_add(haste, phase);
        upright(ground(point.position, height), turn, size)
    }

    pub(crate) fn draw(&mut self, world: &World, seconds: f32) {
        self.age += seconds;
        let mut batches = std::mem::take(&mut self.points);
        for (index, (batch, (_, _, size))) in batches.iter_mut().zip(SIZES).enumerate() {
            let points = world.points().iter();
            let points = points.filter(|point| is_size(point.worth, index));
            batch.show(points.map(|point| self.place(point, size)));
        }
        self.points = batches;
        let bounce = (self.age * 3.0).sin().abs() * 0.3;
        let turn = (self.age * 2.0).sin() * 0.5;
        let magnets = world.magnets().iter();
        self.magnets
            .show(magnets.map(|place| upright(ground(*place, bounce), turn, 2.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::{SIZES, is_size};

    #[test]
    fn every_amount_has_one_size() {
        for (worth, wanted) in [(1, 0), (4, 0), (5, 1), (29, 1), (30, 2), (90_000, 2)] {
            let sizes = (0..SIZES.len()).filter(|size| is_size(worth, *size));
            assert_eq!(sizes.collect::<Vec<_>>(), [wanted]);
        }
    }
}
