//! How weapons are held. New weapons work without an entry, the default fits most guns.
//!
//! Weapon models have the origin of the pensioner who carries them: the barrel is `HEIGHT` above
//! it and `REACH` in front of it. Places in this table are relative to that point, in the direction
//! of the barrel: left, up, forward.

use godot::prelude::Vector3;

pub(super) const HEIGHT: f32 = 0.95;
pub(super) const REACH: f32 = 0.38;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    /// Both hands, at the hip.
    TwoHanded,
    /// Both hands, lower and with bent knees.
    Heavy,
    /// The right hand only, with a stretched arm.
    OneHanded,
    /// The right hand swings it from the right to the left.
    Swing,
    /// The right hand throws it overhead. It is gone for a moment.
    Throw,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Grip {
    pub(super) hold: Hold,
    pub(super) right: Vector3,
    pub(super) left: Vector3,
    /// How far to the left of the middle of the body.
    pub(super) aside: f32,
    /// How far away from the body, for things with a belly of their own.
    pub(super) ahead: f32,
    /// How far in front of `REACH` the shots come out.
    pub(super) muzzle: f32,
    /// Whether a shot makes a flash.
    pub(super) flash: bool,
}

const fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Fits a gun with its trigger behind the middle and something to hold on to below the barrel.
const GUN: Grip = Grip {
    hold: Hold::TwoHanded,
    right: v(0.0, -0.08, -0.12),
    left: v(0.0, -0.09, 0.3),
    aside: -0.1,
    ahead: 0.0,
    muzzle: 1.0,
    flash: true,
};

/// The same without a flash.
const QUIET: Grip = Grip {
    flash: false,
    ..GUN
};

const GRIPS: &[(&str, Grip)] = &[
    // The spade grip at the back and the carrying handle on top.
    (
        "minigun",
        Grip {
            hold: Hold::Heavy,
            right: v(0.0, 0.0, -0.27),
            left: v(0.0, 0.21, -0.02),
            aside: -0.05,
            ..GUN
        },
    ),
    (
        "shotgun",
        Grip {
            right: v(0.0, -0.06, -0.16),
            left: v(0.0, -0.1, 0.3),
            ..GUN
        },
    ),
    (
        "fireworks",
        Grip {
            right: v(-0.08, -0.15, -0.1),
            left: v(0.06, -0.16, 0.3),
            ..GUN
        },
    ),
    // The handles of the walking frame.
    (
        "bowling",
        Grip {
            hold: Hold::Heavy,
            right: v(-0.2, 0.25, -0.12),
            left: v(0.2, 0.25, -0.08),
            aside: 0.0,
            flash: false,
            ..GUN
        },
    ),
    (
        "washer",
        Grip {
            right: v(-0.15, 0.0, -0.14),
            left: v(0.0, -0.09, 0.4),
            flash: false,
            ..GUN
        },
    ),
    // The left hand turns the crank.
    (
        "teeth",
        Grip {
            hold: Hold::Heavy,
            right: v(-0.12, -0.13, -0.1),
            left: v(0.31, 0.2, -0.02),
            aside: -0.02,
            ..QUIET
        },
    ),
    (
        "mines",
        Grip {
            hold: Hold::Heavy,
            right: v(-0.26, -0.07, -0.12),
            left: v(0.24, 0.42, 0.0),
            aside: 0.0,
            ahead: 0.1,
            ..QUIET
        },
    ),
    // By the handles of the pot.
    (
        "soup",
        Grip {
            hold: Hold::Heavy,
            right: v(-0.43, 0.15, 0.0),
            left: v(0.43, 0.15, 0.0),
            aside: 0.0,
            ahead: 0.12,
            ..QUIET
        },
    ),
    (
        "budgies",
        Grip {
            hold: Hold::Heavy,
            right: v(-0.31, -0.08, 0.0),
            left: v(0.31, -0.08, 0.06),
            aside: 0.0,
            ahead: 0.1,
            ..QUIET
        },
    ),
    (
        "stairlift",
        Grip {
            hold: Hold::Heavy,
            right: v(-0.25, -0.02, -0.2),
            left: v(0.24, -0.02, 0.05),
            aside: 0.0,
            ahead: 0.2,
            ..QUIET
        },
    ),
    (
        "needles",
        Grip {
            right: v(0.0, -0.14, -0.06),
            left: v(0.0, -0.07, 0.28),
            ..QUIET
        },
    ),
    // Pointed with a stretched arm, or it does not work.
    (
        "remote",
        Grip {
            hold: Hold::OneHanded,
            right: v(-0.15, 0.0, -0.06),
            ..QUIET
        },
    ),
    (
        "flame",
        Grip {
            right: v(0.0, -0.13, 0.14),
            left: v(0.0, -0.05, 0.44),
            aside: -0.08,
            ahead: 0.08,
            ..QUIET
        },
    ),
    (
        "feedback",
        Grip {
            right: v(0.0, -0.13, -0.1),
            left: v(0.0, 0.4, -0.08),
            ..QUIET
        },
    ),
    (
        "walking_stick",
        Grip {
            hold: Hold::Swing,
            right: v(0.18, 0.05, -0.12),
            ..QUIET
        },
    ),
    (
        "slipper",
        Grip {
            hold: Hold::Throw,
            right: v(0.05, 0.02, 0.1),
            ..QUIET
        },
    ),
];

/// All weapons with an entry of their own.
#[cfg(test)]
pub(super) fn known() -> impl Iterator<Item = &'static str> {
    GRIPS.iter().map(|(id, _)| *id)
}

pub(super) fn grip(weapon: &str) -> Grip {
    GRIPS
        .iter()
        .find(|(id, _)| *id == weapon)
        .map_or(GUN, |(_, grip)| *grip)
}
