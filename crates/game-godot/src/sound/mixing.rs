//! How loud things are: distance, motors, and the way from calm to fight music.

use crate::space::ease;

/// Up to this distance from the camera, sounds have their full volume, in meters. The camera is
/// about 17 m away from the player.
pub(super) const FULL_VOLUME_DISTANCE: f32 = 24.0;
/// How fast the music follows the tension. A fight begins at once and fades away slowly.
const RISE: f32 = 2.5;
const SINK: f32 = 0.5;
const SILENCE: f32 = 0.0001;

pub(super) fn decibels(linear: f32) -> f32 {
    20.0 * linear.max(SILENCE).log10()
}

pub(super) fn linear(decibels: f32) -> f32 {
    10.0_f32.powf(decibels / 20.0)
}

/// How much of a sound arrives at the camera, from 0 to 1. Follows what `AudioStreamPlayer3D` does.
pub(super) fn nearness(distance: f32, reach: f32) -> f32 {
    let share = FULL_VOLUME_DISTANCE / distance.max(0.1) * (1.0 - distance / reach);
    share.clamp(0.0, 1.0)
}

/// Volume (0 to 1) and pitch of the minigun motor.
pub(super) fn motor(spin: f32) -> (f32, f32) {
    let spin = spin.clamp(0.0, 1.0);
    (spin.powf(1.5), spin.mul_add(0.6, 0.4))
}

/// Volumes of the calm and the fight music. Together they always have the same power.
pub(super) fn crossfade(mood: f32) -> (f32, f32) {
    let (fight, calm) = (mood.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin_cos();
    (calm, fight)
}

/// The next mood on the way to the tension.
pub(super) fn follow(mood: f32, tension: f32, seconds: f32) -> f32 {
    let gap = tension.clamp(0.0, 1.0) - mood;
    let speed = if gap > 0.0 { RISE } else { SINK };
    gap.mul_add(ease(speed, seconds), mood)
}
