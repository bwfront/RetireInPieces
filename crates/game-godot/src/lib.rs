//! Thin Godot layer: presentation, sound, menus, and controller input.
#![expect(
    unsafe_code,
    reason = "Godot requires an unsafe entry point; the only one allowed"
)]

mod backdrop;
mod batch;
mod camera;
mod cards;
mod controls;
mod device;
mod effects;
mod figure;
mod game;
mod hearing;
mod hud;
mod map;
mod markers;
mod menus;
mod names;
mod offers;
mod options;
mod progress;
mod sound;
mod space;
mod stage;
mod stats;
mod texts;
mod things;
mod threats;
mod ui;

use godot::prelude::{ExtensionLibrary, gdextension};

/// Entry point that Godot loads.
#[derive(Debug)]
struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}
