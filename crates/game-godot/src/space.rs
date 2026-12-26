//! Conversions between the flat simulation and the 3D scene.

use game_sim::Vec2;
use godot::builtin::{Basis, Transform3D, Vector3};
use godot::global::randf_range;

/// The simulation is flat, and its y axis points north, which is -Z in Godot.
pub(crate) const fn ground(point: Vec2, height: f32) -> Vector3 {
    Vector3::new(point.x, height, -point.y)
}

/// The rotation around the vertical axis that turns a model's front (+Z) into this direction.
pub(crate) fn yaw(direction: Vec2) -> f32 {
    direction.x.atan2(-direction.y)
}

pub(crate) fn mix(from: Vec2, to: Vec2, share: f32) -> Vec2 {
    from + (to - from) * share
}

/// Turns an angle towards another one, always the short way around.
pub(crate) fn turn(from: f32, to: f32, share: f32) -> f32 {
    let half = std::f32::consts::PI;
    let gap = (to - from + half).rem_euclid(half * 2.0) - half;
    gap.mul_add(share, from)
}

/// How much of the way to go in this frame, independent of the frame rate.
pub(crate) fn ease(speed: f32, seconds: f32) -> f32 {
    1.0 - (-speed * seconds).exp()
}

pub(crate) fn upright(position: Vector3, yaw: f32, scale: f32) -> Transform3D {
    let basis = Basis::from_axis_angle(Vector3::UP, yaw);
    Transform3D::new(basis.scaled(Vector3::splat(scale)), position)
}

/// Random numbers for looks only. They never reach the simulation.
pub(crate) fn random(low: f32, high: f32) -> f32 {
    let value = randf_range(f64::from(low), f64::from(high));
    seconds(value - f64::from(low)) + low
}

/// Narrows a small, non-negative number, such as a frame time.
pub(crate) fn seconds(value: f64) -> f32 {
    std::time::Duration::try_from_secs_f64(value).map_or(0.0, |time| time.as_secs_f32())
}

#[cfg(test)]
mod tests {
    use super::{Vec2, ground, mix, turn, yaw};
    use std::f32::consts::PI;

    #[test]
    fn models_face_their_direction() {
        assert!((yaw(Vec2::AHEAD).abs() - PI).abs() < 1.0e-5);
        assert!((yaw(Vec2::new(1.0, 0.0)) - PI / 2.0).abs() < 1.0e-5);
        assert!(yaw(Vec2::new(0.0, -1.0)).abs() < 1.0e-5);
    }

    #[test]
    fn north_is_away_from_the_camera() {
        assert!(ground(Vec2::AHEAD, 1.0).z < 0.0);
        assert!((ground(Vec2::AHEAD, 1.0).y - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn turning_takes_the_short_way() {
        assert!((turn(3.0, -3.0, 0.5).abs() - PI).abs() < 1.0e-4);
        assert!((turn(0.2, 0.4, 0.5) - 0.3).abs() < 1.0e-5);
    }

    #[test]
    fn mixing_ends_at_the_target() {
        let (a, b) = (Vec2::new(1.0, 2.0), Vec2::new(3.0, -2.0));
        assert!(mix(a, b, 1.0).distance(b) < 1.0e-5);
        assert!(mix(a, b, 0.0).distance(a) < 1.0e-5);
    }
}
