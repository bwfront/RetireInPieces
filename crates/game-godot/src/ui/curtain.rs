//! The sun of the ministry sets over the screen, and the next town appears behind it.

use godot::classes::control::LayoutPreset;
use godot::classes::{CanvasLayer, ColorRect, Shader, ShaderMaterial};
use godot::prelude::*;

const CLOSE_SECONDS: f32 = 0.45;
const OPEN_SECONDS: f32 = 0.6;
/// The curtain is above everything else.
const LAYER: i32 = 50;

const SUNSET: &str = "
shader_type canvas_item;
uniform float shut = 0.0;
uniform vec2 size = vec2(1920.0, 1080.0);
void fragment() {
    vec2 at = (UV - vec2(0.5, 0.62)) * size;
    float reach = length(size) * 0.72;
    float edge = 1.0 - shut;
    float angle = atan(at.y, at.x);
    float ray = step(0.5, fract(angle / 6.28318 * 24.0 + edge * 0.6));
    float hole = edge * reach * mix(1.0, 1.16, ray);
    float far = length(at);
    if (shut <= 0.0 || far < hole) { discard; }
    vec3 dark = vec3(0.13, 0.066, 0.115), glow = vec3(0.95, 0.44, 0.165);
    vec3 sky = mix(glow, dark, smoothstep(0.0, reach * 0.75, far));
    COLOR = vec4(mix(sky, sky * 0.8, ray), 1.0);
    if (far < hole + 12.0) { COLOR.rgb = vec3(1.0, 0.776, 0.102); }
}
";

pub(crate) struct Curtain {
    cloth: Gd<ColorRect>,
    material: Gd<ShaderMaterial>,
    /// 0 is open, 1 is shut.
    shut: f32,
    closing: bool,
}

impl Curtain {
    /// Starts shut, so the game opens with a sunrise.
    pub(crate) fn new(parent: &Gd<Node3D>) -> Self {
        let mut shader = Shader::new_gd();
        shader.set_code(SUNSET);
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&shader);
        let mut cloth = ColorRect::new_alloc();
        cloth.set_material(&material);
        let mut canvas = CanvasLayer::new_alloc();
        canvas.set_layer(LAYER);
        canvas.add_child(&cloth);
        parent.clone().add_child(&canvas);
        cloth.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut curtain = Self {
            cloth,
            material,
            shut: 1.0,
            closing: false,
        };
        curtain.draw();
        curtain
    }

    pub(crate) const fn close(&mut self) {
        self.closing = true;
    }

    fn draw(&mut self) {
        self.cloth.set_visible(self.shut > 0.0);
        // Slow at the start and at the end.
        let smooth = self.shut * self.shut * 2.0f32.mul_add(-self.shut, 3.0);
        let size = self.cloth.get_size();
        self.material
            .set_shader_parameter("shut", &smooth.to_variant());
        self.material
            .set_shader_parameter("size", &size.to_variant());
    }

    /// Returns true once, when nobody can see the town anymore. After that, the curtain opens.
    pub(crate) fn update(&mut self, seconds: f32) -> bool {
        // Building a town takes a moment. The curtain must not jump open after that.
        let seconds = seconds.min(0.05);
        if self.closing {
            self.shut = (self.shut + seconds / CLOSE_SECONDS).min(1.0);
            self.closing = self.shut < 1.0;
            self.draw();
            return !self.closing;
        }
        if self.shut > 0.0 {
            self.shut = (self.shut - seconds / OPEN_SECONDS).max(0.0);
            self.draw();
        }
        false
    }

    /// Whether the next town is still on its way.
    pub(crate) const fn is_closing(&self) -> bool {
        self.closing
    }
}
