//! The pensioners.

use game_sim::{Player, Vec2};
use godot::classes::Node3D;
use godot::prelude::*;

use crate::batch::model;
use crate::held::Held;
use crate::space::{ease, ground, mix, turn, yaw};

pub(crate) const BARREL_HEIGHT: f32 = 0.95;
const TURN_SPEED: f32 = 22.0;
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
    held: Held,
    pub(crate) track: Track,
    walked: f32,
}

impl Figure {
    pub(crate) fn new(parent: &mut Gd<Node3D>, index: usize, position: Vec2) -> Option<Self> {
        let name = MODELS.iter().cycle().nth(index)?;
        let node = model(name)?;
        parent.add_child(&node);
        Some(Self {
            held: Held::new(&node)?,
            node,
            track: Track {
                before: position,
                now: position,
                yaw: yaw(Vec2::AHEAD),
            },
            walked: 0.0,
        })
    }

    pub(crate) fn advance(&mut self, player: &Player) {
        self.held.advance(player);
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
        let sway = Basis::from_euler(
            EulerOrder::YXZ,
            Vector3::new(lean + self.held.lean(), 0.0, step.sin() * 0.09 * hurry),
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
        self.held.update(seconds);
    }

    pub(crate) fn fire(&mut self) {
        self.held.fire();
    }
}
