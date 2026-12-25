//! Thin Godot layer: presentation, sound, menus, and controller input.
#![expect(
    unsafe_code,
    reason = "Godot requires an unsafe entry point; the only one allowed"
)]

mod batch;
mod camera;
mod cards;
mod controls;
mod device;
mod effects;
mod figure;
mod foe_signs;
mod foe_sounds;
mod game;
mod hearing;
mod horde;
mod hud;
mod map;
mod markers;
mod menus;
mod offers;
mod settings;
mod sound;
mod space;
mod stage;
mod texts;
mod things;
mod threats;

use godot::prelude::{ExtensionLibrary, gdextension};

/// Entry point that Godot loads.
#[derive(Debug)]
struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}
