//! The light around the cards.

use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{ColorRect, Control, Shader, ShaderMaterial};
use godot::prelude::*;

use crate::ui::theme;

/// How far the light around a card reaches.
const REACH: f32 = 110.0;

/// Light around a box with round corners.
const GLOW: &str = "
shader_type canvas_item;
render_mode blend_add;
uniform vec2 size = vec2(600.0, 800.0);
uniform vec3 tint : source_color = vec3(1.0);
uniform float power = 0.5;
void fragment() {
    vec2 at = abs((UV - 0.5) * size) - (size * 0.5 - vec2(110.0 + 26.0));
    float far = length(max(at, 0.0)) - 26.0;
    float angle = atan(UV.y - 0.5, UV.x - 0.5);
    float flicker = 0.85 + 0.15 * sin(angle * 7.0 + TIME * 3.0) * sin(angle * 3.0 - TIME * 2.0);
    float light = exp(-max(far, 0.0) / 34.0) * smoothstep(110.0, 60.0, far);
    COLOR = vec4(tint, light * power * flicker);
}
";

/// A streak that runs over good cards.
const SHEEN: &str = "
shader_type canvas_item;
render_mode blend_add;
uniform float power = 0.3;
void fragment() {
    float line = UV.x + UV.y * 0.45 - mod(TIME * 1.1, 3.2) + 0.4;
    float streak = smoothstep(0.16, 0.0, abs(line)) + smoothstep(0.05, 0.0, abs(line - 0.26)) * 0.6;
    COLOR = vec4(1.0, 0.97, 0.86, streak * power);
}
";

/// Rays behind everything, which burst out and then keep turning.
const RAYS: &str = "
shader_type canvas_item;
render_mode blend_add;
uniform vec2 size = vec2(1920.0, 1080.0);
uniform vec3 tint : source_color = vec3(1.0, 0.7, 0.2);
uniform float power = 0.5;
uniform float burst = 1.0;
void fragment() {
    vec2 at = (UV - 0.5) * size;
    float far = length(at), angle = atan(at.y, at.x) / 6.28318;
    float ray = smoothstep(0.25, 0.75, abs(fract(angle * 14.0 + TIME * 0.05) - 0.5) * 2.0);
    ray += 0.5 * smoothstep(0.4, 0.9, abs(fract(angle * 9.0 - TIME * 0.08) - 0.5) * 2.0);
    float fade = exp(-far / (430.0 + 300.0 * burst));
    float ring = exp(-abs(far - (1.0 - burst) * 1500.0) / 60.0) * burst * 1.6;
    COLOR = vec4(tint, clamp((ray * 0.75 + 0.25) * fade * power + ring, 0.0, 0.8));
}
";

/// The shaders are made once: making one takes longer than showing a card.
pub(super) struct Looks {
    glow: Gd<Shader>,
    sheen: Gd<Shader>,
    rays: Gd<Shader>,
}

/// Light on a rectangle.
pub(super) struct Light {
    material: Gd<ShaderMaterial>,
}

impl Light {
    fn new(shader: &Gd<Shader>, rect: &mut Gd<ColorRect>) -> Self {
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(shader);
        rect.set_material(&material);
        rect.set_mouse_filter(MouseFilter::IGNORE);
        Self { material }
    }

    pub(super) fn set(&mut self, name: &str, value: f32) {
        self.material
            .set_shader_parameter(name, &value.to_variant());
    }

    pub(super) fn tint(&mut self, color: Color) {
        self.material
            .set_shader_parameter("tint", &color.to_variant());
    }

    fn size(&mut self, size: Vector2) {
        self.material
            .set_shader_parameter("size", &size.to_variant());
    }
}

impl Looks {
    pub(super) fn new() -> Self {
        let shader = |code: &str| {
            let mut shader = Shader::new_gd();
            shader.set_code(code);
            shader
        };
        Self {
            glow: shader(GLOW),
            sheen: shader(SHEEN),
            rays: shader(RAYS),
        }
    }

    /// Light around an area.
    pub(super) fn glow(&self, parent: &mut Gd<Control>, area: Rect2, tint: Color) -> Light {
        let mut rect = ColorRect::new_alloc();
        let mut light = Light::new(&self.glow, &mut rect);
        let area = area.grow(REACH);
        light.size(area.size);
        light.tint(tint);
        theme::place(parent, &rect, area);
        light
    }

    pub(super) fn sheen(&self, parent: &mut Gd<Control>, area: Rect2, power: f32) {
        let mut rect = ColorRect::new_alloc();
        Light::new(&self.sheen, &mut rect).set("power", power);
        theme::place(parent, &rect, area);
    }

    /// Rays over the whole window, below everything that is on the page already.
    pub(super) fn rays(&self, page: &mut Gd<Control>, tint: Color) -> (Gd<ColorRect>, Light) {
        let mut rect = ColorRect::new_alloc();
        let mut light = Light::new(&self.rays, &mut rect);
        let area = Rect2::new(Vector2::ZERO, page.get_size()).grow(700.0);
        light.size(area.size);
        light.tint(tint);
        theme::place(page, &rect, area);
        rect.set_anchors_preset(LayoutPreset::TOP_LEFT);
        page.move_child(&rect, 0);
        (rect, light)
    }
}
