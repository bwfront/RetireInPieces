//! Thin Godot layer: presentation, sound, menus, and controller input.
#![expect(
    unsafe_code,
    reason = "Godot requires an unsafe entry point; the only one allowed"
)]

use godot::prelude::{ExtensionLibrary, gdextension};

/// Entry point that Godot loads.
#[derive(Debug)]
struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}
