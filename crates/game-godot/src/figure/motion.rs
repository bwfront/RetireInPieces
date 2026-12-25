//! Small tools for smooth motion: rotations, springs, and limbs with one joint.

use godot::prelude::*;

/// Turns the front (+Z) around the vertical axis. A quarter turn points it to the left (+X).
pub(super) fn yawed(angle: f32) -> Basis {
    Basis::from_axis_angle(Vector3::UP, angle)
}

/// Bends forward.
pub(super) fn pitched(angle: f32) -> Basis {
    Basis::from_axis_angle(Vector3::RIGHT, angle)
}

/// Tilts to the right, seen from the figure.
pub(super) fn rolled(angle: f32) -> Basis {
    Basis::from_axis_angle(Vector3::BACK, angle)
}

/// Tilts towards a horizontal direction. Its length is the angle.
pub(super) fn leaning(towards: Vector3) -> Basis {
    let angle = towards.length();
    if angle < 1.0e-4 {
        return Basis::IDENTITY;
    }
    Basis::from_axis_angle(Vector3::UP.cross(towards / angle), angle)
}

pub(super) fn blend(from: f32, to: f32, share: f32) -> f32 {
    (to - from).mul_add(share, from)
}

/// Turns one rotation into another one, the short way around. Unlike Godot's own function it also
/// works without the engine.
pub(super) fn turned(from: &Basis, to: &Basis, share: f32) -> Basis {
    let way = *to * from.transposed();
    let (right, up, back) = (way.col_a(), way.col_b(), way.col_c());
    // Twice the axis, as long as the sine of the angle.
    let axis = Vector3::new(up.z - back.y, back.x - right.z, right.y - up.x);
    let cosine = right.x + up.y + back.z - 1.0;
    let angle = axis.length().atan2(cosine);
    let axis = if axis.length() > 1.0e-3 {
        axis.normalized()
    } else if cosine > 0.0 {
        return *to;
    } else {
        // Half a turn: the axis is what stays where it is.
        let columns = [
            right + Vector3::RIGHT,
            up + Vector3::UP,
            back + Vector3::BACK,
        ];
        let longest = |a: Vector3, b: Vector3| if a.length() > b.length() { a } else { b };
        columns
            .into_iter()
            .fold(Vector3::ZERO, longest)
            .try_normalized()
            .unwrap_or(Vector3::UP)
    };
    Basis::from_axis_angle(axis, angle * share) * *from
}

pub(super) fn moved(from: &Transform3D, to: &Transform3D, share: f32) -> Transform3D {
    let place = from.origin.lerp(to.origin, share);
    Transform3D::new(turned(&from.basis, &to.basis, share), place)
}

/// Starts and ends gently.
pub(super) fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * 2.0f32.mul_add(-share, 3.0)
}

/// Rises from 0 to 1 at the start of a span and falls back at its end.
pub(super) fn fade(age: f32, span: f32, ramp: f32) -> f32 {
    smooth(age / ramp) * smooth((span - age) / ramp)
}

/// The angle from one direction to another one, the short way around.
pub(super) fn gap(from: f32, to: f32) -> f32 {
    let half = std::f32::consts::PI;
    (to - from + half).rem_euclid(half * 2.0) - half
}

/// Something that swings back to where it belongs. Exact for every frame time.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Spring {
    pub(super) value: Vector3,
    pub(super) speed: Vector3,
}

impl Spring {
    pub(super) fn push(&mut self, speed: Vector3) {
        self.speed += speed;
    }

    /// `swings` per second; a `damping` of 1 would not swing at all and is not supported.
    pub(super) fn update(&mut self, target: Vector3, swings: f32, damping: f32, seconds: f32) {
        let damping = damping.clamp(0.0, 0.98);
        let natural = swings * std::f32::consts::TAU;
        let decay = damping * natural;
        let actual = natural * damping.mul_add(-damping, 1.0).sqrt();
        let offset = self.value - target;
        let other = (self.speed + offset * decay) / actual;
        let (sine, cosine) = (actual * seconds).sin_cos();
        let left = (-decay * seconds).exp();
        let moved = (offset * cosine + other * sine) * left;
        self.speed = (other * cosine - offset * sine) * (actual * left) - moved * decay;
        self.value = target + moved;
    }
}

/// Where the middle joint of a limb goes, and how far the limb really reaches.
pub(super) fn bend(
    from: Vector3,
    to: Vector3,
    (upper, lower): (f32, f32),
    pole: Vector3,
) -> (Vector3, Vector3) {
    let way = to - from;
    let direction = way.try_normalized().unwrap_or(Vector3::DOWN);
    let shortest = (upper - lower).abs() + 0.02;
    let distance = way.length().clamp(shortest, (upper + lower) * 0.999);
    let along = lower.mul_add(-lower, distance.mul_add(distance, upper * upper)) / (2.0 * distance);
    let aside = along.mul_add(-along, upper * upper).max(0.0).sqrt();
    let pole = pole - direction * pole.dot(direction);
    let pole = pole.try_normalized().unwrap_or(Vector3::BACK);
    let middle = from + direction * along + pole * aside;
    (middle, from + direction * distance)
}

/// The rotation of a part that hangs from one point to another one and looks to the front.
pub(super) fn hanging(from: Vector3, to: Vector3, front: Vector3) -> Basis {
    let up = (from - to).try_normalized().unwrap_or(Vector3::UP);
    let side = up.cross(front).try_normalized();
    let side = side.unwrap_or_else(|| up.cross(Vector3::UP + Vector3::BACK * 0.5).normalized());
    Basis::from_cols(side, up, side.cross(up))
}

/// Small random numbers of its own, so that poses can be computed without the engine.
#[derive(Debug, Clone, Copy)]
pub(super) struct Dice(u32);

impl Dice {
    /// `seed` is between 0 and 1.
    pub(super) const fn new(seed: f32) -> Self {
        Self(seed.to_bits() | 1)
    }

    pub(super) fn between(&mut self, low: f32, high: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        let [byte, other, ..] = self.0.to_le_bytes();
        let share = f32::from(u16::from_le_bytes([byte, other])) / f32::from(u16::MAX);
        blend(low, high, share)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::{
        Basis, Dice, Spring, Vector3, bend, gap, hanging, leaning, pitched, turned, yawed,
    };

    #[test]
    fn limbs_keep_their_lengths_and_reach_what_they_can() {
        let shoulder = Vector3::new(0.2, 1.2, 0.0);
        for target in [
            Vector3::new(0.1, 1.0, 0.4),
            Vector3::new(0.2, 1.1, 0.0),
            Vector3::new(5.0, 1.0, 0.0),
            shoulder,
        ] {
            let (elbow, hand) = bend(shoulder, target, (0.3, 0.27), Vector3::DOWN);
            assert!((elbow.distance_to(shoulder) - 0.3).abs() < 1.0e-3);
            assert!((elbow.distance_to(hand) - 0.27).abs() < 1.0e-3);
        }
        let near = Vector3::new(0.1, 1.0, 0.4);
        let (_, hand) = bend(shoulder, near, (0.3, 0.27), Vector3::DOWN);
        assert!(hand.distance_to(near) < 1.0e-3);
    }

    #[test]
    fn hanging_parts_point_at_the_next_joint() {
        let (from, to) = (Vector3::new(0.0, 1.0, 0.0), Vector3::new(0.3, 0.5, 0.2));
        let turn = hanging(from, to, Vector3::BACK);
        let end = from + turn * (Vector3::DOWN * from.distance_to(to));
        assert!(end.distance_to(to) < 1.0e-4);
        assert!((turn * Vector3::BACK).z > 0.5);
    }

    #[test]
    fn springs_do_not_depend_on_the_frame_rate() {
        let swing = |steps: u8| {
            let mut spring = Spring::default();
            spring.push(Vector3::UP * 4.0);
            for _ in 0..steps {
                spring.update(Vector3::RIGHT, 2.0, 0.3, 0.5 / f32::from(steps));
            }
            spring.value
        };
        assert!(swing(4).distance_to(swing(200)) < 1.0e-3);
        let mut spring = Spring::default();
        spring.push(Vector3::UP * 4.0);
        spring.update(Vector3::RIGHT, 2.0, 0.3, 20.0);
        assert!(spring.value.distance_to(Vector3::RIGHT) < 1.0e-3);
    }

    #[test]
    fn rotations_blend_the_short_way() {
        let point = Vector3::new(0.3, 0.8, 0.5);
        let same = |one: Basis, other: Basis| (one * point).distance_to(other * point) < 2.0e-3;
        for angle in [0.0, 0.5, 2.0, 3.0, PI - 1.0e-6, PI] {
            for tilt in [0.0, 0.7] {
                let (from, to) = (pitched(tilt), yawed(angle) * pitched(tilt));
                assert!(same(turned(&from, &to, 0.0), from), "{angle}");
                assert!(same(turned(&from, &to, 1.0), to), "{angle}");
                let half = turned(&from, &to, 0.5);
                assert!(same(turned(&half, &to, 1.0), to));
                if angle < 3.1 {
                    assert!(same(half, yawed(angle * 0.5) * from), "{angle}");
                }
            }
        }
        assert!(same(turned(&yawed(3.0), &yawed(-3.0), 0.5), yawed(PI)));
    }

    #[test]
    fn dice_stay_in_range_and_differ() {
        let mut dice = Dice::new(0.37);
        let rolls: Vec<f32> = (0..200).map(|_| dice.between(-1.0, 3.0)).collect();
        assert!(rolls.iter().all(|roll| (-1.0..=3.0).contains(roll)));
        assert!(rolls.iter().any(|roll| *roll < 0.0) && rolls.iter().any(|roll| *roll > 2.0));
    }

    #[test]
    fn leaning_and_pitching_go_forward() {
        let up = Vector3::UP;
        assert!((pitched(0.3) * up).z > 0.2);
        assert!((leaning(Vector3::new(0.3, 0.0, 0.0)) * up).x > 0.2);
        assert!((gap(3.0, -3.0) - 0.283).abs() < 1.0e-2);
    }
}
