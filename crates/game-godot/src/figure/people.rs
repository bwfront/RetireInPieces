//! Who the pensioners are and how they differ in their movements.

use godot::prelude::Vector3;

use super::gestures::{self, Gesture};

/// How someone moves in the rush after the dash button.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rush {
    /// Left and right foot: to the outside, up, and in the direction of the rush.
    pub(super) feet: [Vector3; 2],
    /// How far the hips go up.
    pub(super) lift: f32,
    /// How far the body tilts in the direction of the rush.
    pub(super) lean: f32,
}

/// What rolls along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Cart {
    None,
    /// In front of the body, and it carries the weapon.
    Pushed,
    /// Follows behind.
    Pulled,
}

/// The little differences. Lengths in meters, angles in radians.
#[derive(Debug, Clone, Copy)]
pub(super) struct Style {
    pub(super) id: &'static str,
    /// The longest reach of a step.
    pub(super) stride: f32,
    /// How high the feet go, and how much of a goose step it is.
    pub(super) lift: f32,
    pub(super) goose: f32,
    /// Rocks from one leg to the other.
    pub(super) waddle: f32,
    /// Bends forward, all the time.
    pub(super) stoop: f32,
    /// Bends the knees.
    pub(super) crouch: f32,
    /// How far the toes point to the outside.
    pub(super) toes: f32,
    pub(super) rush: Rush,
    pub(super) cart: Cart,
    /// Preferred gestures of an idle hand.
    pub(super) gestures: &'static [Gesture],
}

const fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

pub(super) const PEOPLE: [Style; 6] = [
    Style {
        id: "caretaker",
        stride: 0.27,
        lift: 0.1,
        goose: 0.0,
        waddle: 0.07,
        stoop: 0.24,
        crouch: 0.04,
        toes: 0.2,
        // Rides on the rollator, legs up.
        rush: Rush {
            feet: [v(0.1, 0.5, 0.62), v(0.1, 0.62, 0.55)],
            lift: 0.1,
            lean: -0.45,
        },
        cart: Cart::Pushed,
        gestures: &[
            gestures::SCRATCH,
            gestures::WATCH,
            gestures::BACKACHE,
            gestures::COUGH,
        ],
    },
    Style {
        id: "grandma",
        stride: 0.21,
        lift: 0.08,
        goose: 0.0,
        waddle: 0.13,
        stoop: 0.2,
        crouch: 0.02,
        toes: 0.1,
        // Slides on the seat of her skirt.
        rush: Rush {
            feet: [v(0.06, 0.2, 0.55), v(0.06, 0.32, 0.5)],
            lift: -0.3,
            lean: -0.5,
        },
        cart: Cart::None,
        gestures: &[
            gestures::FIX_HAIR,
            gestures::SHAKE_FIST,
            gestures::COUGH,
            gestures::WATCH,
        ],
    },
    Style {
        id: "gardener",
        stride: 0.31,
        lift: 0.17,
        goose: 0.0,
        waddle: 0.05,
        stoop: 0.27,
        crouch: 0.07,
        toes: 0.35,
        // Skids through the mud.
        rush: Rush {
            feet: [v(0.05, 0.05, 0.5), v(0.12, 0.05, -0.32)],
            lift: -0.16,
            lean: -0.3,
        },
        cart: Cart::None,
        gestures: &[
            gestures::WIPE_BROW,
            gestures::BACKACHE,
            gestures::SCRATCH,
            gestures::COUGH,
        ],
    },
    Style {
        id: "nurse",
        stride: 0.25,
        lift: 0.09,
        goose: 0.0,
        waddle: 0.09,
        stoop: 0.12,
        crouch: 0.03,
        toes: 0.05,
        // Scoots on the drip stand.
        rush: Rush {
            feet: [v(-0.08, 0.16, 0.05), v(0.05, 0.5, -0.5)],
            lift: 0.12,
            lean: 0.4,
        },
        cart: Cart::Pulled,
        gestures: &[
            gestures::TAKE_PULSE,
            gestures::WATCH,
            gestures::FIX_HAIR,
            gestures::BACKACHE,
        ],
    },
    Style {
        id: "officer",
        stride: 0.32,
        lift: 0.12,
        goose: 1.0,
        waddle: 0.02,
        stoop: 0.02,
        crouch: 0.0,
        toes: 0.15,
        // Helmet first.
        rush: Rush {
            feet: [v(0.05, 0.42, -0.62), v(0.05, 0.3, -0.66)],
            lift: -0.02,
            lean: 1.05,
        },
        cart: Cart::None,
        gestures: &[
            gestures::SALUTE,
            gestures::TWIRL,
            gestures::WATCH,
            gestures::SALUTE,
        ],
    },
    Style {
        id: "bowler",
        stride: 0.26,
        lift: 0.1,
        goose: 0.0,
        waddle: 0.15,
        stoop: 0.05,
        crouch: 0.05,
        toes: 0.3,
        // A perfect delivery: one foot slides, the other one crosses behind.
        rush: Rush {
            feet: [v(0.0, 0.0, 0.42), v(-0.3, 0.12, -0.55)],
            lift: -0.2,
            lean: 0.45,
        },
        cart: Cart::None,
        gestures: &[
            gestures::BOWL,
            gestures::PAT_BELLY,
            gestures::FIX_HAIR,
            gestures::WATCH,
        ],
    },
];

/// TODO for the integrator: replace this with `balance.characters[player.character].id` as soon as
/// `Player.character` exists. Until then every player gets a different pensioner.
pub(super) fn character_of(player: usize) -> &'static str {
    PEOPLE
        .iter()
        .cycle()
        .nth(player)
        .map_or("caretaker", |style| style.id)
}

/// Unknown characters move like the first one.
pub(super) fn style_of(character: &str) -> &'static Style {
    static FIRST: Style = {
        let [first, ..] = PEOPLE;
        first
    };
    static ALL: [Style; 6] = PEOPLE;
    ALL.iter()
        .find(|style| style.id == character)
        .unwrap_or(&FIRST)
}
