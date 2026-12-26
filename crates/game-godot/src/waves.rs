//! Rings of light that run over the ground: after a card was picked, a super weapon, or a big bang.

use game_sim::{Event, Vec2, World};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{MeshInstance3D, PlaneMesh, Shader, ShaderMaterial};
use godot::prelude::*;

use crate::space::ground;

/// Later waves wait until one of these is free again.
const MOST: usize = 10;
const HEIGHT: f32 = 0.12;
const GOLD: Color = Color::from_rgb(1.0, 0.72, 0.16);
const HOT: Color = Color::from_rgb(1.0, 0.42, 0.14);

const LOOK: &str = "
shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
uniform vec3 tint : source_color = vec3(1.0, 0.7, 0.2);
uniform float share = 0.0;
void fragment() {
    float far = length(UV - 0.5) * 2.0;
    float front = 1.0 - pow(1.0 - share, 3.0);
    float ring = smoothstep(0.14, 0.0, abs(far - front * 0.86));
    float trail = smoothstep(front * 0.3, front * 0.86, far) * step(far, front * 0.86) * 0.2;
    float left = 1.0 - share;
    ALBEDO = tint * 1.8;
    ALPHA = clamp((ring * 1.3 + trail) * left * 1.5, 0.0, 1.0);
}
";

struct Wave {
    node: Gd<MeshInstance3D>,
    look: Gd<ShaderMaterial>,
    /// Negative while it still waits.
    age: f32,
    life: f32,
}

pub(crate) struct Waves {
    waves: Vec<Wave>,
}

impl Waves {
    pub(crate) fn new(parent: &mut Gd<Node3D>) -> Self {
        let mut shader = Shader::new_gd();
        shader.set_code(LOOK);
        let mut plane = PlaneMesh::new_gd();
        plane.set_size(Vector2::new(2.0, 2.0));
        let waves = (0..MOST).map(|_| {
            let mut look = ShaderMaterial::new_gd();
            look.set_shader(&shader);
            let mut node = MeshInstance3D::new_alloc();
            node.set_mesh(&plane);
            node.set_material_override(&look);
            node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            node.set_visible(false);
            parent.add_child(&node);
            Wave {
                node,
                look,
                age: 1.0,
                life: 0.0,
            }
        });
        Self {
            waves: waves.collect(),
        }
    }

    /// `reach` is in meters, `delay` in seconds.
    fn start(&mut self, place: Vec2, reach: f32, (delay, life): (f32, f32), color: Color) {
        let Some(wave) = self.waves.iter_mut().find(|wave| wave.age >= wave.life) else {
            return;
        };
        wave.age = -delay;
        wave.life = life;
        wave.look.set_shader_parameter("tint", &color.to_variant());
        let size = Basis::from_scale(Vector3::new(reach, 1.0, reach));
        let place = Transform3D::new(size, ground(place, HEIGHT));
        wave.node.set_transform(place);
    }

    pub(crate) fn react(&mut self, world: &World, event: &Event) {
        let place = |player: usize| {
            let player = world.players().get(player);
            player.map_or(Vec2::ZERO, |player| player.position)
        };
        match event {
            Event::CardsPicked => {
                for player in world.players().iter().filter(|player| player.is_alive()) {
                    self.start(player.position, 17.0, (0.0, 0.75), GOLD);
                }
            }
            Event::Evolved { player, .. } => {
                for (delay, reach) in [(0.0, 30.0), (0.14, 24.0), (0.28, 18.0)] {
                    self.start(place(*player), reach, (delay, 1.1), HOT);
                }
            }
            Event::MagnetTaken { player } => {
                self.start(
                    place(*player),
                    26.0,
                    (0.0, 0.8),
                    Color::from_rgb(1.0, 0.25, 0.3),
                );
            }
            Event::SiteExploded { position } | Event::GiantDied { position } => {
                self.start(*position, 34.0, (0.0, 0.9), HOT);
            }
            _ => {}
        }
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        for wave in &mut self.waves {
            wave.age += seconds;
            let share = wave.age / wave.life.max(0.01);
            let is_visible = (0.0..1.0).contains(&share);
            wave.node.set_visible(is_visible);
            if is_visible {
                wave.look.set_shader_parameter("share", &share.to_variant());
            }
        }
    }
}
