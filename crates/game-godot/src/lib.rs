//! Thin Godot layer: presentation, sound, menus, and controller input.
#![expect(
    unsafe_code,
    reason = "Godot requires an unsafe entry point; the only one allowed"
)]

mod arsenal;
mod backdrop;
mod batch;
mod bits;
mod camera;
mod controls;
mod device;
mod draft;
mod effects;
mod figure;
mod foe_signs;
mod foe_sounds;
mod gadget_slot;
mod game;
mod hearing;
mod held;
mod horde;
mod hud;
mod looks;
mod map;
mod markers;
mod menus;
mod names;
mod offers;
mod options;
mod pace;
mod pockets;
mod points;
mod progress;
mod reports;
mod sound;
mod space;
mod stage;
mod stats;
mod texts;
mod things;
mod threats;
mod tidings;
mod ui;
mod wares;

use godot::prelude::{ExtensionLibrary, gdextension};

/// Entry point that Godot loads.
#[derive(Debug)]
struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}
