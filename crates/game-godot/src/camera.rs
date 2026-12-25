//! Follows the player from above, after a short look at the pigeon.

use game_sim::Vec2;
use godot::classes::Camera3D;
use godot::prelude::*;

use crate::space::{ease, ground, random};

const INTRO_SECONDS: f32 = 3.2;
const FOLLOW_SPEED: f32 = 6.0;
/// How far the view moves ahead of the player in the direction they aim.
const LOOK_AHEAD: f32 = 3.6;
const SHAKE_FADE: f32 = 6.0;

pub(crate) struct Follow {
    camera: Gd<Camera3D>,
    intro: Transform3D,
    play: Transform3D,
    age: f32,
    focus: Vec2,
    shake: f32,
    /// How much the player wants the camera to shake, from 0 to 1.
    strength: f32,
}

impl Follow {
    /// Both views are relative to the player, who starts at `start`.
    pub(crate) fn new(
        camera: Gd<Camera3D>,
        intro: Transform3D,
        play: Transform3D,
        start: Vec2,
    ) -> Self {
        Self {
            camera,
            intro: intro.translated(ground(start, 0.0)),
            play,
            age: 0.0,
            focus: start,
            shake: 0.0,
            strength: 1.0,
        }
    }

    pub(crate) const fn camera(&self) -> &Gd<Camera3D> {
        &self.camera
    }

    pub(crate) const fn set_strength(&mut self, strength: f32) {
        self.strength = strength;
    }

    pub(crate) const fn shake(&mut self, strength: f32) {
        self.shake = self.shake.max(strength);
    }

    pub(crate) fn update(&mut self, player: Vec2, aim: Vec2, seconds: f32) {
        self.age += seconds;
        let target = player + aim * LOOK_AHEAD;
        self.focus = self.focus + (target - self.focus) * ease(FOLLOW_SPEED, seconds);
        self.shake *= 1.0 - ease(SHAKE_FADE, seconds);
        let mut view = self.play.translated(ground(self.focus, 0.0));
        let share = (self.age / INTRO_SECONDS).clamp(0.0, 1.0);
        if share < 1.0 {
            // Hold the look at the pigeon first, then swing up.
            let late = ((share - 0.45) / 0.55).max(0.0);
            let smooth = late * late * 2.0f32.mul_add(-late, 3.0);
            view = self.intro.interpolate_with(&view, smooth);
        }
        let jolt = Vector3::new(random(-1.0, 1.0), random(-1.0, 1.0), random(-1.0, 1.0));
        view.origin += jolt * self.shake * self.strength;
        self.camera.set_transform(view);
    }
}
