//! What the kinds of enemies sound like.

use game_data::Attack;
use game_sim::{Vec2, World};

use crate::sound::Sound;

fn id(world: &World, kind: usize) -> &str {
    let stats = world.balance().enemies.get(kind);
    stats.map_or("", |stats| stats.id.as_str())
}

/// The last thing it says.
pub(crate) fn farewell(world: &World, kind: usize) -> Sound {
    match id(world, kind) {
        "scooter" | "leaf_blower" | "mower" | "drone" | "suv" => Sound::Wreck,
        "city_pigeon" => Sound::Feathers,
        "dog" => Sound::DogWhimper,
        _ => Sound::Topple,
    }
}

/// The warning before an attack. What gets thrown makes its own noise.
pub(crate) fn threat(world: &World, kind: usize) -> Option<Sound> {
    let stats = world.balance().enemies.get(kind)?;
    match stats.attack {
        Attack::Charge { .. } if stats.id == "dog" => Some(Sound::DogBark),
        Attack::Charge { .. } => Some(Sound::TireSqueal),
        _ => None,
    }
}

/// How far away the closest one of a kind is.
pub(crate) fn closest(world: &World, wanted: &str, here: Vec2) -> Option<f32> {
    let enemies = world.enemies().iter();
    enemies
        .filter(|enemy| enemy.awake && id(world, enemy.kind) == wanted)
        .map(|enemy| enemy.position.distance(here))
        .min_by(f32::total_cmp)
}
