//! An empty screen that slides in and out.

use godot::classes::control::LayoutPreset;
use godot::classes::tween::{EaseType, TransitionType};
use godot::classes::{CanvasLayer, ColorRect, Control};
use godot::prelude::*;

use super::theme::DUSK;

/// The size of the page, whatever the window looks like.
pub(crate) const PAGE: Vector2 = Vector2::new(1920.0, 1080.0);
const IN_SECONDS: f64 = 0.28;
const OUT_SECONDS: f64 = 0.14;
/// Menus are above the HUD.
const LAYER: i32 = 10;

/// Removes itself with everything on it when dropped.
pub(crate) struct Sheet {
    canvas: Gd<CanvasLayer>,
    cover: Gd<Control>,
    /// Put everything here.
    pub(crate) page: Gd<Control>,
}

impl Sheet {
    /// `shade` is how much of the town disappears, from 0 to 1. The page slides in from `from`.
    pub(crate) fn new(parent: &Gd<Node3D>, shade: f32, from: Vector2) -> Self {
        let mut canvas = CanvasLayer::new_alloc();
        canvas.set_layer(LAYER);
        let mut cover = Control::new_alloc();
        canvas.add_child(&cover);
        parent.clone().add_child(&canvas);
        cover.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut dark = ColorRect::new_alloc();
        dark.set_color(Color { a: shade, ..DUSK });
        cover.add_child(&dark);
        dark.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut page = Control::new_alloc();
        cover.add_child(&page);
        page.set_size(PAGE);
        let place = (cover.get_size() - PAGE) * 0.5;
        cover.set_modulate(Color::TRANSPARENT_WHITE);
        page.set_position(place + from);
        let mut tween = cover.create_tween();
        tween.set_parallel();
        tween.set_trans(TransitionType::CUBIC);
        tween.set_ease(EaseType::OUT);
        tween.tween_property(&cover, "modulate", &Color::WHITE.to_variant(), IN_SECONDS);
        tween.tween_property(&page, "position", &place.to_variant(), IN_SECONDS);
        // The page stays in the middle when the window changes.
        tween.chain().tween_callback(
            &page
                .callable("set_anchors_preset")
                .bind(&[LayoutPreset::CENTER.to_variant(), false.to_variant()]),
        );
        Self {
            canvas,
            cover,
            page,
        }
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        // When the game quits, the nodes may be gone already.
        if !self.canvas.is_instance_valid() {
            return;
        }
        if !self.cover.is_inside_tree() {
            self.canvas.queue_free();
            return;
        }
        let mut tween = self.cover.create_tween();
        let gone = Color::TRANSPARENT_WHITE.to_variant();
        tween.tween_property(&self.cover, "modulate", &gone, OUT_SECONDS);
        tween.tween_callback(&self.canvas.callable("queue_free"));
    }
}
