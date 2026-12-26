//! The gadget next to the health bar: what it is, which button uses it, and when it is ready.

use game_sim::{World, gadget_progress};
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::{
    Camera3D, Control, DirectionalLight3D, Label, Panel, ProgressBar, StyleBoxFlat, SubViewport,
    TextureRect,
};
use godot::global::HorizontalAlignment;
use godot::prelude::*;

use super::Scene;
use crate::batch::model;
use crate::device::Device;
use crate::texts::fill;
use crate::ui::text::IconText;
use crate::ui::theme;

const SIZE: f32 = 104.0;
/// From the left and from the bottom of the screen.
const LEFT: f32 = 424.0;
const BOTTOM: f32 = 38.0;
const PIXELS: i32 = 208;
const READY: Color = Color::from_rgb(0.5, 0.92, 0.55);
const WAITING: Color = Color::from_rgb(0.42, 0.36, 0.34);

pub(super) struct GadgetSlot {
    frame: Gd<StyleBoxFlat>,
    picture: Gd<TextureRect>,
    studio: Gd<SubViewport>,
    shown: Option<(usize, Gd<Node3D>)>,
    progress: Gd<ProgressBar>,
    button: IconText,
    stock: Gd<Label>,
    /// Kills until the weapon goes wild.
    bingo: Gd<Label>,
    /// Seconds since the gadget became ready, for a little jump.
    ready: f32,
}

fn label(parent: &mut Gd<Panel>, size: i32, place: Rect2) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_position(place.position);
    label.set_size(place.size);
    label.add_theme_font_size_override("font_size", size);
    label.add_theme_constant_override("outline_size", 8);
    label.add_theme_color_override("font_outline_color", Color::from_rgba(0.1, 0.05, 0.06, 0.9));
    parent.add_child(&label);
    label
}

/// A tiny world of its own in which the gadget has its picture taken.
fn studio(parent: &mut Gd<Panel>) -> Gd<SubViewport> {
    let mut studio = SubViewport::new_alloc();
    studio.set_size(Vector2i::new(PIXELS, PIXELS));
    studio.set_use_own_world_3d(true);
    studio.set_transparent_background(true);
    studio.set_update_mode(UpdateMode::DISABLED);
    let mut camera = Camera3D::new_alloc();
    camera.set_transform(Transform3D::new(
        Basis::from_axis_angle(Vector3::RIGHT, -0.5),
        Vector3::new(0.0, 1.45, 2.0),
    ));
    camera.set_fov(32.0);
    studio.add_child(&camera);
    for (turn, energy) in [(0.5, 2.6), (-1.6, 1.6)] {
        let mut light = DirectionalLight3D::new_alloc();
        light.set_rotation(Vector3::new(-0.9, turn, 0.0));
        light.set_param(godot::classes::light_3d::Param::ENERGY, energy);
        studio.add_child(&light);
    }
    parent.add_child(&studio);
    studio
}

impl GadgetSlot {
    /// Next to the health bar, in the lower left corner.
    pub(super) fn new(corner: &mut Gd<Control>) -> Self {
        let mut frame = StyleBoxFlat::new_gd();
        frame.set_bg_color(Color::from_rgba(0.12, 0.07, 0.08, 0.8));
        frame.set_corner_radius_all(14);
        let mut panel = theme::panel(&frame);
        theme::place(
            corner,
            &panel,
            theme::rect(LEFT, -BOTTOM - SIZE, SIZE, SIZE),
        );
        let studio = studio(&mut panel);
        let mut picture = TextureRect::new_alloc();
        picture.set_expand_mode(godot::classes::texture_rect::ExpandMode::IGNORE_SIZE);
        picture.set_position(Vector2::new(4.0, 0.0));
        picture.set_size(Vector2::new(SIZE - 8.0, SIZE - 8.0));
        if let Some(texture) = studio.get_texture() {
            picture.set_texture(&texture);
        }
        panel.add_child(&picture);
        let mut progress = ProgressBar::new_alloc();
        progress.set_show_percentage(false);
        progress.set_position(Vector2::new(10.0, SIZE - 18.0));
        progress.set_size(Vector2::new(SIZE - 20.0, 8.0));
        let mut fill = StyleBoxFlat::new_gd();
        fill.set_bg_color(READY);
        fill.set_corner_radius_all(4);
        progress.add_theme_stylebox_override("fill", &fill);
        panel.add_child(&progress);
        // The button sits on the corner like a sticker.
        let mut front = panel.clone().upcast::<Control>();
        let area = Rect2::new(Vector2::new(-24.0, -26.0), Vector2::new(64.0, 56.0));
        let button = IconText::new(&mut front, 32, Color::WHITE, area);
        let mut stock = label(
            &mut panel,
            26,
            Rect2::new(Vector2::new(SIZE - 52.0, 0.0), Vector2::new(44.0, 34.0)),
        );
        stock.set_horizontal_alignment(HorizontalAlignment::RIGHT);
        let mut bingo = label(
            &mut panel,
            24,
            Rect2::new(Vector2::new(0.0, -62.0), Vector2::new(360.0, 32.0)),
        );
        bingo.set_modulate(Color::from_rgb(1.0, 0.66, 0.08));
        Self {
            frame,
            picture,
            studio,
            shown: None,
            progress,
            button,
            stock,
            bingo,
            ready: 1.0,
        }
    }

    /// Takes a new picture.
    fn portray(&mut self, world: &World, gadget: usize) {
        if self
            .shown
            .as_ref()
            .is_some_and(|(shown, _)| *shown == gadget)
        {
            return;
        }
        if let Some((_, mut old)) = self.shown.take() {
            old.queue_free();
        }
        let Some(stats) = world.balance().gadgets.get(gadget) else {
            return;
        };
        if let Some(mut node) = model(&format!("gadget_{}", stats.id)) {
            let size = if stats.wall_length > 0.0 { 0.3 } else { 1.0 };
            node.set_scale(Vector3::splat(size));
            node.set_rotation(Vector3::new(0.0, 0.45, 0.0));
            self.studio.add_child(&node);
            self.shown = Some((gadget, node));
            self.studio.set_update_mode(UpdateMode::ONCE);
        }
    }

    pub(super) fn draw(&mut self, scene: &Scene<'_>, device: Device) {
        let (world, seconds) = (scene.world, scene.seconds);
        let Some(player) = scene.player() else {
            return;
        };
        self.portray(world, player.arms.gadget);
        let ready = player.arms.stock > 0;
        if ready {
            self.ready += seconds;
        } else {
            self.ready = 0.0;
        }
        let jump = self.ready.mul_add(-4.0, 1.0).max(0.0).mul_add(0.25, 1.0);
        self.picture.set_pivot_offset(Vector2::splat(SIZE * 0.5));
        self.picture.set_scale(Vector2::splat(jump));
        self.picture.set_modulate(if ready {
            Color::WHITE
        } else {
            Color::from_rgba(0.45, 0.42, 0.45, 0.75)
        });
        let color = if ready { READY } else { WAITING };
        self.frame.set_border_color(color);
        self.frame.set_border_width_all(4);
        let full = player.arms.stock >= player.pockets();
        let share = if full {
            1.0
        } else {
            gadget_progress(world, player)
        };
        self.progress.set_value(f64::from(share * 100.0));
        self.button.set(&GString::from("{gadget}"), device);
        let stock = if player.pockets() > 1 {
            format!("×{}", player.arms.stock)
        } else {
            String::new()
        };
        self.stock.set_text(&stock);
        let goal = player.frenzy_goal();
        let bingo = if goal == 0 {
            GString::new()
        } else if player.arms.frenzy > 0.0 {
            self.bingo.tr("hud.bingo_now")
        } else {
            let text = self.bingo.tr("hud.bingo");
            let text = fill(&text, "n", &player.arms.kills.to_string());
            fill(&text, "all", &goal.to_string())
        };
        self.bingo.set_text(&bingo);
    }
}
