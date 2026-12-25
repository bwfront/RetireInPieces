//! How every weapon looks and feels: muzzle, shells, trail, impact, recoil, and rumble.

use godot::prelude::*;

/// Small pieces that fly around. Each one is a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Bit {
    Flash,
    Spark,
    Zap,
    Drop,
    Splash,
    Bubbles,
    Plume,
    Ember,
    Tooth,
    Splinter,
    Brass,
    Shell,
    Wave,
    Swoosh,
    Note,
    Smoke,
    Tablet,
}

impl Bit {
    pub(crate) const ALL: [Self; 17] = [
        Self::Flash,
        Self::Spark,
        Self::Zap,
        Self::Drop,
        Self::Splash,
        Self::Bubbles,
        Self::Plume,
        Self::Ember,
        Self::Tooth,
        Self::Splinter,
        Self::Brass,
        Self::Shell,
        Self::Wave,
        Self::Swoosh,
        Self::Note,
        Self::Smoke,
        Self::Tablet,
    ];

    pub(crate) const fn model(self) -> &'static str {
        match self {
            Self::Flash => "flash",
            Self::Spark => "spark",
            Self::Zap => "zap",
            Self::Drop => "drop",
            Self::Splash => "splash",
            Self::Bubbles => "bubbles",
            Self::Plume => "plume",
            Self::Ember => "ember",
            Self::Tooth => "tooth",
            Self::Splinter => "splinter",
            Self::Brass => "shell_brass",
            Self::Shell => "shell_red",
            Self::Wave => "wave",
            Self::Swoosh => "swoosh",
            Self::Note => "note",
            Self::Smoke => "puff_light",
            Self::Tablet => "tablet",
        }
    }

    /// The models have different sizes. This evens them out.
    pub(crate) const fn unit(self) -> f32 {
        match self {
            Self::Smoke => 0.42,
            Self::Plume | Self::Brass => 1.4,
            _ => 1.0,
        }
    }

    /// Seconds until it is gone, and the pull towards the ground.
    pub(crate) const fn life(self) -> (f32, bool) {
        match self {
            Self::Flash => (0.09, false),
            Self::Zap => (0.14, false),
            Self::Spark => (0.16, false),
            Self::Swoosh => (0.17, false),
            Self::Wave => (0.3, false),
            Self::Ember | Self::Splash => (0.35, false),
            Self::Bubbles | Self::Smoke => (0.55, false),
            Self::Note => (0.6, false),
            Self::Drop => (0.6, true),
            Self::Plume => (1.3, false),
            Self::Splinter | Self::Tooth | Self::Tablet => (1.1, true),
            Self::Brass | Self::Shell => (2.2, true),
        }
    }
}

/// How a projectile moves apart from flying ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Motion {
    Straight,
    /// Around the vertical axis, like a frisbee.
    Spin,
    /// Over the ground, like a ball.
    Roll,
    /// Head over heels.
    Tumble,
    /// Up and down with the wings.
    Flap,
    /// Opens and closes.
    Bite,
    /// Grows on its way and flickers.
    Spread,
}

pub(crate) struct Look {
    /// What appears at the end of the barrel for a moment, and its size.
    pub(crate) muzzle: Bit,
    pub(crate) muzzle_size: f32,
    /// Color and strength of its light.
    pub(crate) light: Color,
    pub(crate) glare: f32,
    /// What flies out of the barrel besides the projectile.
    pub(crate) spray: Option<(Bit, u8)>,
    /// What falls out at the side.
    pub(crate) shell: Option<Bit>,
    /// What stays behind a projectile, and how many per second.
    pub(crate) trail: Option<(Bit, f32)>,
    /// What flies around when somebody is hit.
    pub(crate) impact: (Bit, u8),
    /// Meters the weapon jumps back in the hands.
    pub(crate) recoil: f32,
    /// Meters the camera is pushed back, and how much it trembles.
    pub(crate) kick: f32,
    pub(crate) shake: f32,
    /// The weak motor, the strong motor, and the seconds.
    pub(crate) rumble: (f32, f32, f32),
    pub(crate) motion: Motion,
    pub(crate) size: f32,
}

const WARM: Color = Color::from_rgb(1.0, 0.7, 0.3);
const COLD: Color = Color::from_rgb(0.4, 0.75, 1.0);
const PINK: Color = Color::from_rgb(1.0, 0.45, 0.75);
const PALE: Color = Color::from_rgb(1.0, 0.95, 0.85);

const PLAIN: Look = Look {
    muzzle: Bit::Flash,
    muzzle_size: 1.1,
    light: WARM,
    glare: 4.0,
    spray: None,
    shell: None,
    trail: None,
    impact: (Bit::Spark, 1),
    recoil: 0.1,
    kick: 0.05,
    shake: 0.02,
    rumble: (0.25, 0.0, 0.06),
    motion: Motion::Straight,
    size: 1.15,
};

/// By the ID of the weapon.
const LOOKS: [(&str, Look); 16] = [
    (
        "minigun",
        Look {
            shell: Some(Bit::Brass),
            ..PLAIN
        },
    ),
    (
        "shotgun",
        Look {
            muzzle_size: 2.4,
            glare: 9.0,
            spray: Some((Bit::Smoke, 5)),
            shell: Some(Bit::Shell),
            recoil: 0.42,
            kick: 0.42,
            shake: 0.07,
            rumble: (0.5, 0.8, 0.14),
            ..PLAIN
        },
    ),
    (
        "fireworks",
        Look {
            muzzle_size: 1.5,
            spray: Some((Bit::Ember, 5)),
            trail: Some((Bit::Ember, 45.0)),
            impact: (Bit::Ember, 6),
            recoil: 0.25,
            kick: 0.2,
            rumble: (0.4, 0.35, 0.1),
            ..PLAIN
        },
    ),
    (
        "bowling",
        Look {
            muzzle: Bit::Smoke,
            muzzle_size: 0.6,
            glare: 0.0,
            spray: Some((Bit::Smoke, 4)),
            impact: (Bit::Spark, 3),
            recoil: 0.4,
            kick: 0.32,
            shake: 0.04,
            rumble: (0.2, 0.8, 0.14),
            motion: Motion::Roll,
            ..PLAIN
        },
    ),
    (
        "washer",
        Look {
            muzzle: Bit::Splash,
            muzzle_size: 0.5,
            light: COLD,
            glare: 0.0,
            impact: (Bit::Splash, 1),
            recoil: 0.06,
            kick: 0.03,
            shake: 0.012,
            rumble: (0.18, 0.08, 0.06),
            ..PLAIN
        },
    ),
    (
        "walking_stick",
        Look {
            muzzle: Bit::Swoosh,
            muzzle_size: 0.0,
            glare: 0.0,
            impact: (Bit::Splinter, 2),
            recoil: 0.0,
            kick: -0.16,
            rumble: (0.3, 0.2, 0.08),
            motion: Motion::Tumble,
            ..PLAIN
        },
    ),
    (
        "teeth",
        Look {
            muzzle: Bit::Smoke,
            muzzle_size: 0.35,
            light: PINK,
            glare: 2.0,
            impact: (Bit::Tooth, 2),
            recoil: 0.18,
            kick: 0.1,
            rumble: (0.35, 0.1, 0.07),
            motion: Motion::Bite,
            size: 1.6,
            ..PLAIN
        },
    ),
    (
        "soup",
        Look {
            muzzle: Bit::Splash,
            muzzle_size: 0.9,
            light: PALE,
            glare: 0.0,
            spray: Some((Bit::Smoke, 3)),
            trail: Some((Bit::Drop, 24.0)),
            impact: (Bit::Drop, 4),
            recoil: 0.3,
            kick: 0.18,
            rumble: (0.2, 0.5, 0.12),
            motion: Motion::Tumble,
            size: 1.4,
            ..PLAIN
        },
    ),
    (
        "slipper",
        Look {
            muzzle: Bit::Smoke,
            muzzle_size: 0.25,
            glare: 0.0,
            impact: (Bit::Flash, 1),
            recoil: 0.0,
            kick: -0.1,
            rumble: (0.3, 0.15, 0.08),
            motion: Motion::Spin,
            size: 1.35,
            ..PLAIN
        },
    ),
    (
        "mines",
        Look {
            muzzle: Bit::Bubbles,
            muzzle_size: 0.5,
            light: COLD,
            glare: 0.0,
            impact: (Bit::Bubbles, 2),
            recoil: 0.12,
            kick: 0.05,
            rumble: (0.25, 0.1, 0.05),
            motion: Motion::Spin,
            ..PLAIN
        },
    ),
    (
        "needles",
        Look {
            muzzle: Bit::Spark,
            muzzle_size: 0.7,
            light: PALE,
            glare: 1.5,
            impact: (Bit::Spark, 2),
            recoil: 0.28,
            kick: 0.16,
            rumble: (0.45, 0.2, 0.08),
            size: 1.3,
            ..PLAIN
        },
    ),
    (
        "budgies",
        Look {
            muzzle: Bit::Smoke,
            muzzle_size: 0.3,
            glare: 0.0,
            spray: Some((Bit::Plume, 3)),
            trail: Some((Bit::Plume, 0.8)),
            impact: (Bit::Plume, 3),
            recoil: 0.16,
            kick: 0.06,
            rumble: (0.3, 0.1, 0.08),
            motion: Motion::Flap,
            ..PLAIN
        },
    ),
    (
        "remote",
        Look {
            muzzle: Bit::Spark,
            muzzle_size: 0.9,
            light: COLD,
            glare: 6.0,
            impact: (Bit::Spark, 2),
            recoil: 0.07,
            kick: 0.04,
            rumble: (0.45, 0.0, 0.05),
            ..PLAIN
        },
    ),
    (
        "flame",
        Look {
            muzzle_size: 0.7,
            glare: 5.0,
            trail: Some((Bit::Ember, 1.5)),
            impact: (Bit::Ember, 1),
            recoil: 0.04,
            kick: 0.015,
            shake: 0.01,
            rumble: (0.15, 0.12, 0.06),
            motion: Motion::Spread,
            ..PLAIN
        },
    ),
    (
        "feedback",
        Look {
            muzzle: Bit::Flash,
            muzzle_size: 1.2,
            light: PINK,
            glare: 7.0,
            spray: Some((Bit::Note, 4)),
            impact: (Bit::Note, 1),
            recoil: 0.4,
            kick: 0.4,
            shake: 0.12,
            rumble: (0.9, 0.7, 0.22),
            motion: Motion::Spin,
            ..PLAIN
        },
    ),
    (
        "stairlift",
        Look {
            muzzle_size: 2.6,
            light: COLD,
            glare: 14.0,
            spray: Some((Bit::Ember, 8)),
            trail: Some((Bit::Ember, 90.0)),
            impact: (Bit::Spark, 5),
            recoil: 0.7,
            kick: 0.85,
            shake: 0.2,
            rumble: (1.0, 1.0, 0.3),
            size: 1.4,
            ..PLAIN
        },
    ),
];

/// An unknown weapon looks like a gun.
pub(crate) fn look(weapon: &str) -> &'static Look {
    let found = LOOKS.iter().find(|(id, _)| *id == weapon);
    found.map_or(&PLAIN, |(_, look)| look)
}

#[cfg(test)]
mod tests {
    use super::{Bit, LOOKS};

    #[test]
    fn every_weapon_has_its_own_look() -> Result<(), game_data::DataError> {
        for weapon in &game_data::Balance::builtin()?.weapons {
            assert!(
                LOOKS.iter().any(|(id, _)| *id == weapon.id),
                "{}",
                weapon.id
            );
        }
        Ok(())
    }

    #[test]
    fn every_piece_is_listed_once() {
        for (index, bit) in Bit::ALL.into_iter().enumerate() {
            assert_eq!(bit as usize, index);
        }
    }
}
