//! How the player is doing: health, the gadget, and whether the walker is ready for a dash.

use game_sim::{Event, World};
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{ColorRect, Control, Shader, ShaderMaterial, StyleBoxFlat, TextureRect};
use godot::prelude::*;

use super::gadget_slot::GadgetSlot;
use super::{Scene, anchor, name};
use crate::device::Device;
use crate::space::{ease, ground};
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font, rect};
use crate::ui::words::Words;

const BAR: Rect2 = rect(28.0, -82.0, 380.0, 44.0);
/// The small bar below the feet.
const SMALL: Vector2 = Vector2::new(96.0, 13.0);
const BELOW: f32 = 26.0;
const DASH: f32 = 76.0;
/// From here on, the edges of the screen turn red.
const LOW: f32 = 0.38;
/// The bright part shows for a moment what has just been lost.
const LOSS_SPEED: f32 = 3.0;
const RED: Color = Color::from_rgb(0.9, 0.18, 0.27);
const GREEN: Color = Color::from_rgb(0.5, 0.92, 0.55);
const LOST: Color = Color::from_rgb(1.0, 0.92, 0.75);

const EDGES: &str = "
shader_type canvas_item;
uniform float power = 0.0;
void fragment() {
    vec2 at = abs(UV - 0.5) * 2.0;
    float edge = smoothstep(0.55, 1.3, length(at * vec2(1.0, 0.95)));
    COLOR = vec4(0.78, 0.02, 0.06, edge * power);
}
";

/// A bar without a number.
struct Gauge {
    view: Gd<Control>,
    lost: Gd<ColorRect>,
    fill: Gd<ColorRect>,
    width: f32,
    height: f32,
}

impl Gauge {
    fn new(parent: &mut Gd<Control>, area: Rect2, edge: f32) -> Self {
        let mut frame = ColorRect::new_alloc();
        frame.set_color(theme::INK);
        theme::place(parent, &frame, area);
        let mut view = frame.upcast::<Control>();
        let inner = Rect2::new(Vector2::ZERO, area.size).grow(-edge);
        let mut part = |color: Color| {
            let mut part = ColorRect::new_alloc();
            part.set_color(color);
            theme::place(&mut view, &part, inner);
            part
        };
        let (lost, fill) = (part(LOST), part(RED));
        Self {
            view,
            lost,
            fill,
            width: inner.size.x,
            height: inner.size.y,
        }
    }

    fn show(&mut self, share: f32, recent: f32) {
        let size = |share: f32| Vector2::new(self.width * share.clamp(0.0, 1.0), self.height);
        self.fill.set_size(size(share));
        self.lost.set_size(size(recent.max(share)));
    }
}

/// Whether the player can dash.
struct Dash {
    view: Gd<Control>,
    frame: Gd<StyleBoxFlat>,
    picture: Gd<TextureRect>,
    shade: Gd<ColorRect>,
    button: IconText,
}

impl Dash {
    fn new(corner: &mut Gd<Control>) -> Self {
        let mut frame = theme::surface(Color::from_rgba(0.12, 0.07, 0.08, 0.8), 14);
        frame.set_border_width_all(4);
        let panel = theme::panel(&frame);
        theme::place(corner, &panel, rect(560.0, -114.0, DASH, DASH));
        let mut view = panel.upcast::<Control>();
        let picture = theme::image(&mut view, "perk_tailwind", rect(12.0, 12.0, 52.0, 52.0));
        let mut shade = ColorRect::new_alloc();
        shade.set_color(Color::from_rgba(0.12, 0.07, 0.08, 0.75));
        theme::place(&mut view, &shade, rect(4.0, 4.0, DASH - 8.0, DASH - 8.0));
        let area = rect(-24.0, -26.0, 64.0, 56.0);
        let button = IconText::new(&mut view, 32, Color::WHITE, area);
        Self {
            view,
            frame,
            picture,
            shade,
            button,
        }
    }

    /// `left` is the share of the break that is still to come.
    fn draw(&mut self, left: f32, device: Device) {
        self.shade.set_size(Vector2::new(
            DASH - 8.0,
            (DASH - 8.0) * left.clamp(0.0, 1.0),
        ));
        let is_ready = left <= 0.0;
        self.frame
            .set_border_color(if is_ready { GREEN } else { theme::FADED_INK });
        self.picture.set_modulate(if is_ready {
            Color::WHITE
        } else {
            Color::from_rgb(0.6, 0.6, 0.6)
        });
        self.button.set(&GString::from("{dash}"), device);
    }
}

pub(super) struct Vitals {
    edges: Gd<ShaderMaterial>,
    corner: Gd<Control>,
    name: Words,
    health: Gauge,
    number: Words,
    small: Gauge,
    gadget: GadgetSlot,
    dash: Dash,
    /// The share of health that the bright part shows.
    recent: f32,
    /// How much the last hit still hurts, from 1 to 0.
    pain: f32,
    age: f32,
}

/// How red the edges of the screen are.
fn alarm(share: f32, pain: f32, age: f32) -> f32 {
    let low = ((LOW - share) / LOW).clamp(0.0, 1.0);
    // Two beats, as a heart does it.
    let beat = age.mul_add(6.5, 1.1).sin() * 0.7;
    let beat = (age * 6.5).sin().max(beat).max(0.0);
    let low = if low > 0.0 {
        low.mul_add(0.55, 0.25) * beat.mul_add(0.45, 0.55)
    } else {
        0.0
    };
    low.max(pain * 0.5)
}

fn edges(page: &mut Gd<Control>) -> Gd<ShaderMaterial> {
    let mut shader = Shader::new_gd();
    shader.set_code(EDGES);
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(&shader);
    let mut rect = ColorRect::new_alloc();
    rect.set_material(&material);
    rect.set_mouse_filter(MouseFilter::IGNORE);
    page.add_child(&rect);
    rect.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    material
}

impl Vitals {
    pub(super) fn new(page: &mut Gd<Control>) -> Self {
        let edges = edges(page);
        let small = Rect2::new(Vector2::ZERO, SMALL);
        let small = Gauge::new(page, small, 2.0);
        let mut corner = anchor(page, 0.0, 1.0);
        let look = (Font::Text, 27, theme::PAPER);
        let name = Words::line(&mut corner, look, rect(28.0, -122.0, 380.0, 38.0)).outlined(8);
        let mut health = Gauge::new(&mut corner, BAR, 5.0);
        let look = (Font::Slab, 24, theme::PAPER);
        let area = Rect2::new(Vector2::ZERO, BAR.size);
        let number = Words::line(&mut health.view, look, area);
        Self {
            edges,
            name,
            health,
            number: number.centered().outlined(8),
            small,
            gadget: GadgetSlot::new(&mut corner),
            dash: Dash::new(&mut corner),
            corner,
            recent: 1.0,
            pain: 0.0,
            age: 0.0,
        }
    }

    pub(super) fn react(&mut self, world: &World, local: usize) {
        for event in world.events() {
            if matches!(event, Event::PlayerHurt { player } if *player == local) {
                self.pain = 1.0;
            }
        }
    }

    pub(super) fn draw(&mut self, scene: &Scene<'_>, device: Device) {
        let Some(player) = scene.player() else {
            return;
        };
        self.age += scene.seconds;
        self.pain = scene.seconds.mul_add(-3.5, self.pain).max(0.0);
        let is_running = scene.is_running();
        self.corner.set_visible(is_running);
        let name = name(scene.world, scene.local);
        self.name.set(&GString::from(name.as_str()));
        let most = player.loadout.health.max(1.0);
        let share = (player.health / most).clamp(0.0, 1.0);
        self.recent = if share > self.recent {
            share
        } else {
            (share - self.recent).mul_add(ease(LOSS_SPEED, scene.seconds), self.recent)
        };
        self.health.show(share, self.recent);
        let number = format!("{:.0}", player.health.max(0.0).ceil());
        self.number.set(&GString::from(number.as_str()));
        let is_alive = player.is_alive();
        self.small
            .view
            .set_visible(is_alive && is_running && share < 0.999);
        let feet = scene.camera.unproject_position(ground(scene.feet, 0.0));
        let place = feet + Vector2::new(SMALL.x * -0.5, BELOW);
        self.small.view.set_position(place);
        self.small.show(share, self.recent);
        let color = if share > LOW { GREEN } else { RED };
        self.small.fill.set_color(color);
        let alarm = if is_alive && is_running {
            alarm(share, self.pain, self.age)
        } else {
            0.0
        };
        self.edges
            .set_shader_parameter("power", &alarm.to_variant());
        self.gadget.draw(scene, device);
        let wait = player.loadout.dash_cooldown.max(0.01);
        self.dash.draw(player.dash_cooldown / wait, device);
        self.dash.view.set_visible(is_alive);
    }
}

#[cfg(test)]
mod tests {
    use super::alarm;

    #[test]
    fn the_edges_only_glow_when_it_hurts_or_gets_dangerous() {
        assert!(alarm(1.0, 0.0, 3.0) <= 0.0);
        assert!(alarm(1.0, 1.0, 3.0) > 0.3);
        for step in 0..40_u8 {
            let age = f32::from(step) * 0.1;
            assert!(alarm(0.1, 0.0, age) > 0.2, "always visible");
            assert!(alarm(0.0, 1.0, age) <= 1.0);
        }
    }
}
