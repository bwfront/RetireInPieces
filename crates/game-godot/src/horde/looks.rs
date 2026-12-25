//! How the kinds of enemies move, die, and shine. Their models have the names of their IDs.

use godot::builtin::Color;

/// How the body moves. The numbers are the same as in the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Gait {
    Rolls,
    Walks,
    Flies,
}

/// How it leaves this world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Death {
    /// Flies through the air and breaks.
    Tumble,
    /// Falls over like a tree.
    Topple,
    /// Nothing left but feathers.
    Burst,
    /// Runs away howling. Nobody shoots the dog in this game.
    Flee,
    /// Spins down from the sky.
    Fall,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    pub(super) size: f32,
    pub(super) gait: Gait,
    pub(super) death: Death,
    /// Meters for two steps, or for two turns of the wheels.
    pub(super) step: f32,
    /// How high it flies.
    pub(super) height: f32,
    /// How far limbs swing, and how far the weapon is raised, in radians.
    pub(super) stride: f32,
    pub(super) raise: f32,
    /// Small ones only get a dark spot: a real shadow for everybody would cost too much.
    pub(super) shadow: bool,
}

const PERSON: Look = Look {
    size: 1.2,
    gait: Gait::Walks,
    death: Death::Topple,
    step: 2.1,
    height: 0.0,
    stride: 0.75,
    raise: 1.3,
    shadow: true,
};
const MACHINE: Look = Look {
    size: 1.2,
    gait: Gait::Rolls,
    death: Death::Tumble,
    step: 2.4,
    ..PERSON
};

pub(super) fn look(id: &str) -> Look {
    match id {
        // Scooters look tiny next to people.
        "scooter" => Look {
            shadow: false,
            size: 1.4,
            step: 2.3,
            ..MACHINE
        },
        "leaf_blower" => Look {
            death: Death::Tumble,
            step: 1.7,
            raise: 0.3,
            ..PERSON
        },
        "scammer_boss" => Look {
            step: 2.8,
            stride: 0.5,
            ..PERSON
        },
        "city_pigeon" => Look {
            shadow: false,
            size: 1.35,
            gait: Gait::Flies,
            death: Death::Burst,
            height: 1.35,
            ..PERSON
        },
        "mower" => Look {
            shadow: false,
            ..MACHINE
        },
        "dog" => Look {
            shadow: false,
            size: 1.35,
            death: Death::Flee,
            step: 2.3,
            stride: 0.95,
            ..PERSON
        },
        "skater" => Look {
            shadow: false,
            gait: Gait::Rolls,
            step: 3.6,
            stride: 0.35,
            ..PERSON
        },
        "drone" => Look {
            shadow: false,
            size: 1.3,
            gait: Gait::Flies,
            death: Death::Fall,
            height: 2.9,
            raise: 0.5,
            ..PERSON
        },
        "suv" => Look {
            size: 1.12,
            step: 5.6,
            ..MACHINE
        },
        _ => PERSON,
    }
}

/// The color of an elite. Everything else has none.
pub(crate) fn shine(elite: &str) -> Color {
    match elite {
        "private_patient" => Color::from_rgb(1.0, 0.72, 0.08),
        "espresso" => Color::from_rgb(1.0, 0.22, 0.08),
        "swollen_battery" => Color::from_rgb(0.45, 1.0, 0.1),
        _ => Color::from_rgb(0.62, 0.28, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use game_data::Balance;

    use super::look;

    #[test]
    fn every_enemy_can_be_shown() -> Result<(), Box<dyn std::error::Error>> {
        let models = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/models");
        for enemy in Balance::builtin()?.enemies {
            let model = format!("{models}/{}.glb", enemy.id);
            assert!(std::fs::exists(&model)?, "{model}");
            assert!(look(&enemy.id).step > 0.0 && look(&enemy.id).size > 0.0);
            // What flies is drawn in the air, so it does not walk through walls for the eye.
            assert_eq!(enemy.flies, look(&enemy.id).height > 0.0, "{}", enemy.id);
        }
        Ok(())
    }
}
