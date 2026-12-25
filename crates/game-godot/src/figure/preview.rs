//! A character without a game, for menus.

use godot::classes::Node3D;
use godot::prelude::*;

use super::Body;
use super::actor::Cues;
use super::people;

/// Seconds between two gestures.
const PAUSE: f32 = 1.1;
/// Half to the side: from the front, the bigger weapons hide everything else.
const TURNED: f32 = 0.7;
/// Every so many gestures, the weapon is shown off instead.
const ROUND: usize = 5;

/// Shows one character with one weapon, standing at the origin of a node. It looks along
/// +Z and a little to the left until somebody turns it.
///
/// ```ignore
/// let mut preview = Preview::new(&mut stand, "nurse", "shotgun")?;
/// preview.update(seconds); // in every frame
/// preview.show("officer", "minigun"); // when the selection moves
/// preview.celebrate(); // when the player confirms
/// ```
pub(crate) struct Preview {
    parent: Gd<Node3D>,
    body: Body,
    weapon: String,
    yaw: f32,
    pause: f32,
    number: usize,
}

impl Preview {
    /// `None` when there is no model of the character.
    pub(crate) fn new(parent: &mut Gd<Node3D>, character: &str, weapon: &str) -> Option<Self> {
        let mut body = Body::new(
            parent,
            people::style_of(character).id,
            (Vector3::ZERO, TURNED),
        )?;
        body.arm(weapon);
        Some(Self {
            parent: parent.clone(),
            body,
            weapon: weapon.to_owned(),
            yaw: TURNED,
            pause: PAUSE,
            number: 0,
        })
    }

    /// Shows somebody else or another weapon. Does nothing when both are the same as before.
    pub(crate) fn show(&mut self, character: &str, weapon: &str) {
        let id = people::style_of(character).id;
        if id != self.body.character {
            let place = (Vector3::ZERO, self.yaw);
            let Some(fresh) = Body::new(&mut self.parent, id, place) else {
                return;
            };
            let mut old = std::mem::replace(&mut self.body, fresh);
            old.rig.node.queue_free();
            self.body.actor.land(0.8);
            self.pause = PAUSE;
            self.number = 0;
        }
        self.body.arm(weapon);
        weapon.clone_into(&mut self.weapon);
    }

    /// Turns the character, for example with the right stick. In radians.
    pub(crate) const fn face(&mut self, yaw: f32) {
        self.yaw = yaw;
    }

    pub(crate) const fn celebrate(&mut self) {
        self.body.actor.cheer(1.6);
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        self.pause -= seconds;
        if self.pause <= 0.0 {
            self.number += 1;
            if self.number.is_multiple_of(ROUND) {
                self.body.actor.shoot(0.6);
                self.pause = PAUSE * 2.0;
            } else {
                self.pause = PAUSE + self.body.actor.gesticulate(self.number - 1);
            }
        }
        let cues = Cues {
            aim: self.yaw,
            health: 1.0,
            ..Cues::default()
        };
        self.body.update(Vector3::ZERO, &cues, seconds);
    }
}
