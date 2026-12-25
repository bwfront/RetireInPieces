//! Thin Godot layer: presentation, sound, menus, and controller input.
#![expect(
    unsafe_code,
    reason = "Godot requires an unsafe entry point; the only one allowed"
)]

mod arsenal;
mod batch;
mod bits;
mod camera;
mod cards;
mod controls;
mod device;
mod effects;
mod figure;
mod gadget_slot;
mod game;
mod hearing;
mod held;
mod hud;
mod looks;
mod map;
mod markers;
mod menus;
mod offers;
mod pockets;
mod reports;
mod settings;
mod sound;
mod space;
mod stage;
mod texts;
mod things;
mod threats;
mod wares;

use godot::prelude::{ExtensionLibrary, gdextension};

/// Entry point that Godot loads.
#[derive(Debug)]
struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}
