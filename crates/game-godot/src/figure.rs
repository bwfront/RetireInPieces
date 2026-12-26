//! The pensioners.

use game_sim::{Player, Vec2};
use godot::classes::light_3d::Param;
use godot::classes::{Node3D, OmniLight3D};
use godot::prelude::*;

use crate::batch::model;
use crate::space::{ease, ground, mix, random, turn, yaw};

pub(crate) const BARREL_HEIGHT: f32 = 0.95;
const TURN_SPEED: f32 = 22.0;
const FLASH_SECONDS: f32 = 0.04;
const MODELS: [&str; 2] = ["opa_bare", "oma_bare"];

/// Where something was before the last step, to move smoothly between steps.
#[derive(Clone, Copy)]
pub(crate) struct Track {
    pub(crate) before: Vec2,
    pub(crate) now: Vec2,
    pub(crate) yaw: f32,
}

pub(crate) struct Figure {
    node: Gd<Node3D>,
    /// The ID of the weapon and its model.
    weapon: Option<(String, Gd<Node3D>)>,
    flash: Gd<Node3D>,
    light: Gd<OmniLight3D>,
    pub(crate) track: Track,
    flash_left: f32,
    walked: f32,
}

impl Figure {
    pub(crate) fn new(parent: &mut Gd<Node3D>, index: usize, position: Vec2) -> Option<Self> {
        let name = MODELS.iter().cycle().nth(index)?;
        let mut node = model(name)?;
        let mut flash = model("flash")?;
        flash.set_position(Vector3::new(0.0, BARREL_HEIGHT, 1.38));
        flash.set_visible(false);
        node.add_child(&flash);
        let mut light = OmniLight3D::new_alloc();
        light.set_position(Vector3::new(0.0, 1.5, 2.2));
        light.set_color(Color::from_rgb(1.0, 0.7, 0.3));
        light.set_param(Param::RANGE, 8.0);
        light.set_param(Param::ENERGY, 0.0);
        node.add_child(&light);
        parent.add_child(&node);
        Some(Self {
            node,
            weapon: None,
            flash,
            light,
            track: Track {
                before: position,
                now: position,
                yaw: yaw(Vec2::AHEAD),
            },
            flash_left: 0.0,
            walked: 0.0,
        })
    }

    /// Puts another weapon into the hands.
    fn hold(&mut self, id: &str) {
        if self.weapon.as_ref().is_some_and(|(held, _)| held == id) {
            return;
        }
        if let Some((_, mut old)) = self.weapon.take() {
            old.queue_free();
        }
        if let Some(weapon) = model(&format!("weapon_{id}")) {
            self.node.add_child(&weapon);
            self.weapon = Some((id.to_owned(), weapon));
        }
    }

    pub(crate) fn advance(&mut self, player: &Player) {
        self.hold(&player.loadout.weapon.id);
        let jumped = player.position.distance(self.track.now) > 2.0;
        self.track.before = if jumped {
            player.position
        } else {
            self.track.now
        };
        self.track.now = player.position;
    }

    pub(crate) fn update(&mut self, player: &Player, share: f32, seconds: f32) {
        self.node.set_visible(player.is_alive());
        self.track.yaw = turn(self.track.yaw, yaw(player.aim), ease(TURN_SPEED, seconds));
        let speed = player.velocity.length();
        self.walked = speed.mul_add(seconds, self.walked);
        // Pensioners waddle. Dashing, they lean back and hold on for dear life.
        let hurry = (speed / 6.0).min(1.0);
        let step = self.walked * 3.2;
        let lean = if player.dash_left > 0.0 { -0.35 } else { 0.0 };
        let recoil = if self.flash_left > 0.0 { -0.05 } else { 0.0 };
        let sway = Basis::from_euler(
            EulerOrder::YXZ,
            Vector3::new(lean + recoil, 0.0, step.sin() * 0.09 * hurry),
        );
        let place = mix(self.track.before, self.track.now, share);
        let height = step.sin().abs() * 0.07 * hurry;
        let facing = Basis::from_axis_angle(Vector3::UP, self.track.yaw);
        self.node
            .set_transform(Transform3D::new(facing * sway, ground(place, height)));
        // Blink while protected.
        if player.protection > 0.0 && player.is_alive() {
            self.node
                .set_visible((player.protection * 12.0).sin() > -0.4);
        }
        self.flash_left -= seconds;
        let lit = self.flash_left > 0.0;
        self.flash.set_visible(lit);
        self.light
            .set_param(Param::ENERGY, if lit { 4.0 } else { 0.0 });
    }

    pub(crate) fn fire(&mut self) {
        self.flash_left = FLASH_SECONDS;
        self.flash
            .set_rotation(Vector3::new(0.0, 0.0, random(0.0, 6.0)));
        self.flash.set_scale(Vector3::splat(random(0.8, 1.5)));
    }
}
