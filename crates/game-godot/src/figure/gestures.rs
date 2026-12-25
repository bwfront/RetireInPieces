//! What pensioners do when nobody shoots at them. The left hand is free, the right one is armed.

use godot::prelude::*;

use super::motion::{blend, fade, smooth};

/// How long it takes to begin and to end a gesture.
const RAMP: f32 = 0.35;

#[derive(Debug, Clone, Copy)]
struct Key {
    at: f32,
    /// Relative to the neck and turned with the chest: left, up, forward.
    hand: Vector3,
    /// Nods forward, turns to the left, tilts to the right.
    head: Vector3,
    /// Bends forward.
    chest: f32,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Gesture {
    pub(super) seconds: f32,
    keys: &'static [Key],
    /// How far the hand goes back and forth, and how often per second.
    shake: Vector3,
    beats: f32,
    /// The chest jerks with every beat.
    jerk: f32,
}

/// A gesture at one moment.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Doing {
    /// From 0 (does nothing) to 1.
    pub(super) weight: f32,
    pub(super) hand: Vector3,
    pub(super) head: Vector3,
    pub(super) chest: f32,
}

const fn key(at: f32, hand: Vector3, head: Vector3, chest: f32) -> Key {
    Key {
        at,
        hand,
        head,
        chest,
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

pub(super) const SCRATCH: Gesture = Gesture {
    seconds: 1.9,
    keys: &[key(0.0, v(0.25, 0.32, -0.08), v(0.18, -0.1, 0.22), 0.05)],
    shake: v(0.03, 0.05, 0.0),
    beats: 5.0,
    jerk: 0.0,
};
pub(super) const WATCH: Gesture = Gesture {
    seconds: 2.2,
    keys: &[
        key(0.0, v(0.08, -0.08, 0.3), v(0.5, 0.15, 0.0), 0.1),
        key(1.2, v(0.05, 0.0, 0.26), v(0.6, 0.15, -0.12), 0.18),
        key(1.7, v(0.12, -0.12, 0.32), v(-0.1, -0.3, 0.1), 0.0),
    ],
    shake: Vector3::ZERO,
    beats: 0.0,
    jerk: 0.0,
};
pub(super) const COUGH: Gesture = Gesture {
    seconds: 1.8,
    keys: &[key(0.0, v(0.03, 0.09, 0.33), v(0.25, 0.0, 0.0), 0.3)],
    shake: v(0.0, 0.02, 0.02),
    beats: 3.2,
    jerk: 0.22,
};
pub(super) const BACKACHE: Gesture = Gesture {
    seconds: 2.4,
    keys: &[
        key(0.0, v(0.16, -0.42, -0.24), v(0.1, 0.0, 0.0), 0.15),
        key(0.8, v(0.12, -0.45, -0.28), v(-0.45, 0.0, 0.1), -0.42),
        key(1.7, v(0.14, -0.44, -0.27), v(-0.3, 0.2, -0.1), -0.32),
    ],
    shake: Vector3::ZERO,
    beats: 0.0,
    jerk: 0.0,
};
pub(super) const WIPE_BROW: Gesture = Gesture {
    seconds: 1.7,
    keys: &[
        key(0.0, v(-0.1, 0.3, 0.27), v(-0.15, 0.1, 0.0), -0.05),
        key(0.7, v(0.22, 0.3, 0.2), v(-0.2, -0.15, 0.1), -0.08),
        key(1.2, v(0.5, 0.0, 0.2), v(0.0, 0.2, 0.0), 0.0),
    ],
    shake: Vector3::ZERO,
    beats: 0.0,
    jerk: 0.0,
};
pub(super) const SALUTE: Gesture = Gesture {
    seconds: 1.8,
    keys: &[
        key(0.0, v(0.24, 0.28, 0.14), v(-0.12, 0.0, 0.0), -0.12),
        key(1.3, v(0.24, 0.29, 0.14), v(-0.15, 0.0, 0.0), -0.14),
        key(1.45, v(0.4, 0.05, 0.4), v(0.0, 0.0, 0.0), 0.0),
    ],
    shake: Vector3::ZERO,
    beats: 0.0,
    jerk: 0.0,
};
pub(super) const TWIRL: Gesture = Gesture {
    seconds: 1.8,
    keys: &[key(0.0, v(0.19, 0.14, 0.27), v(-0.1, -0.35, 0.12), -0.05)],
    shake: v(0.035, 0.035, 0.0),
    beats: 2.5,
    jerk: 0.0,
};
pub(super) const SHAKE_FIST: Gesture = Gesture {
    seconds: 1.6,
    keys: &[key(0.0, v(0.32, 0.34, 0.24), v(-0.2, 0.15, 0.0), 0.05)],
    shake: v(0.05, 0.07, 0.07),
    beats: 4.0,
    jerk: 0.05,
};
pub(super) const FIX_HAIR: Gesture = Gesture {
    seconds: 1.8,
    keys: &[
        key(0.0, v(0.27, 0.3, 0.02), v(0.05, 0.2, 0.2), 0.0),
        key(1.0, v(0.18, 0.48, -0.02), v(0.1, 0.3, 0.12), 0.0),
    ],
    shake: v(0.0, 0.03, 0.03),
    beats: 3.0,
    jerk: 0.0,
};
pub(super) const TAKE_PULSE: Gesture = Gesture {
    seconds: 2.6,
    keys: &[
        key(0.0, v(-0.12, -0.26, 0.26), v(0.45, -0.3, 0.0), 0.1),
        key(1.8, v(-0.12, -0.26, 0.26), v(0.1, 0.35, 0.15), 0.0),
    ],
    shake: v(0.0, 0.012, 0.0),
    beats: 1.6,
    jerk: 0.0,
};
pub(super) const BOWL: Gesture = Gesture {
    seconds: 2.0,
    keys: &[
        key(0.0, v(0.2, -0.05, 0.35), v(0.1, 0.0, 0.0), 0.05),
        key(0.6, v(0.34, -0.42, -0.42), v(-0.1, 0.0, 0.0), 0.45),
        key(0.95, v(0.28, -0.5, 0.2), v(-0.2, 0.0, 0.0), 0.5),
        key(1.2, v(0.2, 0.3, 0.5), v(-0.1, 0.0, 0.1), 0.2),
    ],
    shake: Vector3::ZERO,
    beats: 0.0,
    jerk: 0.0,
};
pub(super) const PAT_BELLY: Gesture = Gesture {
    seconds: 1.6,
    keys: &[key(0.0, v(0.08, -0.34, 0.42), v(0.4, 0.0, 0.05), -0.12)],
    shake: v(0.0, 0.0, 0.06),
    beats: 3.5,
    jerk: 0.02,
};

impl Gesture {
    pub(super) fn at(&self, age: f32) -> Doing {
        if age >= self.seconds {
            return Doing::default();
        }
        let next = self.keys.iter().find(|key| key.at > age);
        let last = self.keys.iter().rev().find(|key| key.at <= age);
        let (Some(from), to) = (last, next.or(last)) else {
            return Doing::default();
        };
        let to = to.unwrap_or(from);
        let span = (to.at - from.at).max(0.01);
        let share = smooth((age - from.at) / span);
        let beat = age * self.beats * std::f32::consts::TAU;
        Doing {
            weight: fade(age, self.seconds, RAMP),
            hand: from.hand.lerp(to.hand, share) + self.shake * beat.sin(),
            head: from.head.lerp(to.head, share),
            chest: self
                .jerk
                .mul_add(beat.sin().max(0.0), blend(from.chest, to.chest, share)),
        }
    }
}
