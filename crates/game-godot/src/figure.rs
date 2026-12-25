//! The pensioners: who they are, how they move, and how they go.
//!
//! [`Figure`] shows one player of the simulation. [`preview::Preview`] shows a character without one.
//! `actor` turns what happens into a [`pose::Pose`], `rig` applies it to the parts of the model.

mod actor;
mod gait;
mod gestures;
mod grips;
mod marker;
mod motion;
mod people;
mod pose;
#[expect(
    dead_code,
    reason = "the character selection of the next change uses it"
)]
pub(crate) mod preview;
mod remains;
mod rig;
#[cfg(test)]
mod tests;

use game_sim::{Event, Life, Player, Vec2};
use godot::classes::light_3d::Param;
use godot::classes::{Node3D, OmniLight3D};
use godot::prelude::*;

use crate::batch::model;
use crate::space::{ease, ground, mix, random, turn, yaw};
use actor::{Actor, Cues};
use grips::{Grip, HEIGHT};
use marker::Marker;
use motion::{smooth, yawed};
use pose::Pose;
use remains::Remains;
use rig::{Rig, SIZE};

/// The height of the bullets.
pub(crate) const BARREL_HEIGHT: f32 = HEIGHT * SIZE;
const TURN_SPEED: f32 = 22.0;
const FLASH_SECONDS: f32 = 0.05;
const SORE_SECONDS: f32 = 0.16;
/// The parachute opens this many seconds before the landing.
const DESCENT_SECONDS: f32 = 1.5;
/// Meters per second below a bed sheet.
const DESCENT_SPEED: f32 = 6.0;
/// The first landing of a trip happens while the camera still looks at the pigeon.
const FIRST_DESCENT_SECONDS: f32 = 1.0;
const CHUTE_FLIES_SECONDS: f32 = 0.9;
const CHEER_SECONDS: f32 = 3.4;
/// The jump onto the roof of the bus.
const LEAP_SECONDS: f32 = 0.7;
const MOST_REMAINS: usize = 3;
/// A weapon with this many shots per second kicks with full strength.
const HEAVY_SHOTS: f32 = 1.6;

/// Where something was before the last step, to move smoothly between steps.
#[derive(Clone, Copy)]
pub(crate) struct Track {
    pub(crate) before: Vec2,
    pub(crate) now: Vec2,
    pub(crate) yaw: f32,
}

/// Dust to stir up: place, number of clouds, and size.
pub(crate) type Dust = (Vector3, u8, f32);

/// A body with a weapon, for the game and for the preview.
struct Body {
    character: &'static str,
    rig: Rig,
    actor: Actor,
    pose: Pose,
    grip: Grip,
    barrels: f32,
}

impl Body {
    /// `place` is on the ground, in meters.
    fn new(
        parent: &mut Gd<Node3D>,
        character: &'static str,
        (place, aim): (Vector3, f32),
    ) -> Option<Self> {
        let mut rig = Rig::new(parent, character)?;
        let style = people::style_of(character);
        let mut actor = Actor::new(style, rig.build, (place / SIZE, aim), random(0.0, 1.0));
        let cues = Cues {
            place: place / SIZE,
            aim,
            health: 1.0,
            ..Cues::default()
        };
        let pose = actor.update(&cues, 0.0);
        rig.node.set_position(place);
        rig.show(&pose);
        Some(Self {
            character,
            rig,
            actor,
            pose,
            grip: grips::grip(""),
            barrels: 0.0,
        })
    }

    fn arm(&mut self, weapon: &str) {
        if let Some(grip) = self.rig.arm(weapon) {
            self.grip = grip;
            self.actor.hold(grip);
        }
    }

    /// `place` is where the feet are, and the ground is below it.
    fn update(&mut self, place: Vector3, cues: &Cues, seconds: f32) {
        self.pose = self.actor.update(cues, seconds);
        self.rig.node.set_position(place);
        self.rig.show(&self.pose);
        self.barrels = (cues.spin * 30.0)
            .mul_add(seconds, self.barrels)
            .rem_euclid(std::f32::consts::TAU);
        self.rig.turn_barrels(self.barrels);
        let shown = self.actor.shows_weapon();
        if let Some(weapon) = self.rig.weapon() {
            weapon.set_visible(shown);
        }
    }

    /// The end of the barrel, relative to the feet.
    fn muzzle(&self) -> Transform3D {
        let tip = Vector3::new(0.0, 0.0, self.grip.muzzle);
        self.pose.weapon.translated_local(tip)
    }
}

pub(crate) struct Figure {
    parent: Gd<Node3D>,
    body: Body,
    /// Those who had this job before.
    remains: Vec<Remains>,
    marker: Marker,
    flash: Gd<Node3D>,
    light: Gd<OmniLight3D>,
    chute: Gd<Node3D>,
    pub(crate) track: Track,
    flash_left: f32,
    sore_left: f32,
    /// Seconds until the first landing of the trip.
    first_descent: f32,
    was_aloft: bool,
    /// Where the chute was left, and for how long it has been flying since.
    chute_gone: (Vector3, f32),
    landing: Option<Vec2>,
    /// A place on the roof of the bus and its direction, and how long ago the jump began.
    perch: Option<(Vector3, f32)>,
    leapt: f32,
    dust: Vec<Dust>,
}

impl Figure {
    pub(crate) fn new(
        parent: &mut Gd<Node3D>,
        (index, character): (usize, &str),
        position: Vec2,
    ) -> Option<Self> {
        let aim = yaw(Vec2::AHEAD);
        let character = people::style_of(character).id;
        let body = Body::new(parent, character, (ground(position, 0.0), aim))?;
        let mut flash = model("flash")?;
        flash.set_visible(false);
        parent.add_child(&flash);
        let mut light = OmniLight3D::new_alloc();
        light.set_color(Color::from_rgb(1.0, 0.7, 0.3));
        light.set_param(Param::RANGE, 8.0);
        light.set_param(Param::ENERGY, 0.0);
        parent.add_child(&light);
        let mut chute = model("parachute")?;
        chute.set_visible(false);
        parent.add_child(&chute);
        Some(Self {
            marker: Marker::new(parent, index),
            parent: parent.clone(),
            body,
            remains: Vec::new(),
            flash,
            light,
            chute,
            track: Track {
                before: position,
                now: position,
                yaw: aim,
            },
            flash_left: 0.0,
            sore_left: 0.0,
            first_descent: FIRST_DESCENT_SECONDS,
            was_aloft: false,
            chute_gone: (Vector3::ZERO, CHUTE_FLIES_SECONDS),
            landing: None,
            perch: None,
            leapt: 0.0,
            dust: Vec::new(),
        })
    }

    /// Takes over the state after a simulation step.
    pub(crate) fn advance(&mut self, player: &Player) {
        self.body.arm(&player.loadout.weapon.id);
        let jumped = player.position.distance(self.track.now) > 2.0;
        self.track.before = if jumped {
            player.position
        } else {
            self.track.now
        };
        self.track.now = player.position;
    }

    /// Reacts to what happened in the last step to the player with this index.
    pub(crate) fn notice(&mut self, index: usize, event: &Event) {
        match event {
            Event::PlayerHurt { player } if *player == index => {
                self.sore_left = SORE_SECONDS;
                self.body.actor.suffer();
            }
            Event::PlayerDied { player, .. } if *player == index => self.die(),
            Event::ItemTaken { player, .. } if *player == index => self.body.actor.cheer(0.9),
            Event::JobDone => self.body.actor.cheer(CHEER_SECONDS),
            _ => {}
        }
    }

    pub(crate) fn fire(&mut self, player: &Player) {
        let shots = player.loadout.weapon.shots_per_second;
        let strength = (HEAVY_SHOTS / shots).sqrt().clamp(0.2, 1.0);
        self.body.actor.shoot(strength);
        if self.body.grip.flash {
            self.flash_left = FLASH_SECONDS;
            self.flash.set_scale(Vector3::splat(random(0.8, 1.5)));
        }
    }

    /// The body stays behind, and the next one gets ready.
    fn die(&mut self) {
        let place = ground(self.track.now, 0.0);
        let fresh = Body::new(
            &mut self.parent,
            self.body.character,
            (place, self.track.yaw),
        );
        let Some(fresh) = fresh else {
            return;
        };
        let old = std::mem::replace(&mut self.body, fresh);
        let speed = ground(self.track.now - self.track.before, 0.0) * 20.0;
        let remains = Remains::new(old.rig, &old.pose, self.track.yaw, speed);
        self.remains.push(remains);
        if self.remains.len() > MOST_REMAINS {
            self.remains.remove(0).remove();
        }
    }

    /// Where the next pensioner of this player comes down.
    pub(crate) const fn expect(&mut self, landing: Option<Vec2>) {
        self.landing = landing;
    }

    /// Celebrates on the roof of the bus.
    pub(crate) const fn climb(&mut self, perch: Option<(Vector3, f32)>) {
        self.perch = perch;
    }

    pub(crate) fn take_dust(&mut self) -> Vec<Dust> {
        std::mem::take(&mut self.dust)
    }

    pub(crate) fn update(&mut self, player: &Player, share: f32, seconds: f32) {
        self.mourn(seconds);
        self.track.yaw = turn(self.track.yaw, yaw(player.aim), ease(TURN_SPEED, seconds));
        self.first_descent -= seconds;
        let place = mix(self.track.before, self.track.now, share);
        let descent = match player.life {
            Life::Alive => Some((place, self.first_descent)),
            Life::Waiting(left) => {
                let left = share.mul_add(-0.03, left);
                self.landing.map(|landing| (landing, left.max(0.01)))
            }
            Life::Out => None,
        };
        let arriving = descent.filter(|(_, left)| *left < DESCENT_SECONDS);
        self.body.rig.node.set_visible(arriving.is_some());
        let Some((place, left)) = arriving else {
            self.marker.show(None);
            self.show_flash(seconds);
            self.fly_chute(None, seconds);
            return;
        };
        let altitude = left.max(0.0) * DESCENT_SPEED;
        let mut feet = ground(place, altitude);
        let mut aim = self.track.yaw;
        if let Some((roof, direction)) = self.perch {
            self.leapt += seconds;
            let share = (self.leapt / LEAP_SECONDS).min(1.0);
            let arc = (share * std::f32::consts::PI).sin() * 2.6;
            feet = feet.lerp(roof, smooth(share)) + Vector3::UP * arc;
            aim = turn(aim, direction, share);
            self.body.actor.cheer(1.0);
        }
        self.settle(altitude, feet);
        let cues = Cues {
            place: Vector3::new(feet.x, 0.0, feet.z) / SIZE,
            velocity: if self.perch.is_some() {
                Vector3::ZERO
            } else {
                ground(player.velocity, 0.0) / SIZE
            },
            aim,
            health: player.health / player.loadout.health,
            spin: player.spin,
            firing: player.firing,
            rushing: player.dash_left > 0.0,
            interacting: player.interacting,
            altitude,
        };
        self.body.update(feet, &cues, seconds);
        let ring = self.perch.is_none().then(|| {
            let size = (altitude / DESCENT_SPEED).mul_add(1.0, 1.0);
            (ground(place, 0.0), self.track.yaw, size)
        });
        self.marker.show(ring);
        self.tint(player, seconds);
        self.show_flash(seconds);
        let neck = self.body.pose.hips.origin.y + 0.5;
        let above = feet + Vector3::UP * (neck * SIZE);
        self.fly_chute((altitude > 0.0).then_some(above), seconds);
    }

    /// Notices the moment of the landing.
    fn settle(&mut self, altitude: f32, feet: Vector3) {
        let aloft = altitude > 0.0;
        if self.was_aloft && !aloft {
            self.body.actor.land(1.0);
            self.dust.push((feet + Vector3::UP * 0.2, 7, 0.4));
        }
        self.was_aloft = aloft;
    }

    fn mourn(&mut self, seconds: f32) {
        for remains in &mut self.remains {
            if let Some(place) = remains.update(seconds) {
                self.dust.push((remains.place() + place * SIZE, 8, 0.4));
            }
        }
        for over in self.remains.extract_if(.., |remains| remains.is_over()) {
            over.remove();
        }
    }

    /// Red after a hit, shimmering while nothing can hurt.
    fn tint(&mut self, player: &Player, seconds: f32) {
        self.sore_left -= seconds;
        let color = if self.sore_left > 0.0 {
            Some(Color::from_rgba(1.0, 0.12, 0.08, 0.62))
        } else if player.protection > 0.0 {
            let pulse = (player.protection * 9.0).sin().mul_add(0.5, 0.5);
            let end = (player.protection * 2.0).min(1.0);
            Some(Color::from_rgba(1.0, 0.97, 0.8, 0.3 * pulse * end))
        } else {
            None
        };
        self.body.rig.tint(color);
    }

    fn show_flash(&mut self, seconds: f32) {
        self.flash_left -= seconds;
        let lit = self.flash_left > 0.0 && self.body.rig.node.is_visible();
        self.flash.set_visible(lit);
        self.light
            .set_param(Param::ENERGY, if lit { 4.0 } else { 0.0 });
        if lit {
            let muzzle = self.body.muzzle();
            let feet = self.body.rig.node.get_position();
            let size = self.flash.get_scale();
            let place = Transform3D::new(muzzle.basis.scaled(size), feet + muzzle.origin * SIZE);
            self.flash.set_transform(place);
            let ahead = muzzle.basis * Vector3::BACK;
            self.light
                .set_position(place.origin + ahead * 0.8 + Vector3::UP * 0.5);
        }
    }

    /// Holds the bed sheet above somebody, or lets the wind take it.
    fn fly_chute(&mut self, holder: Option<Vector3>, seconds: f32) {
        let (left, age) = &mut self.chute_gone;
        if let Some(above) = holder {
            *left = above;
            *age = 0.0;
            self.chute.set_visible(true);
            let sway = Basis::from_axis_angle(Vector3::BACK, (above.y * 1.1).sin() * 0.12);
            let sway = sway * yawed(above.y * 0.15);
            self.chute.set_transform(Transform3D::new(sway, above));
            return;
        }
        *age += seconds;
        let share = *age / CHUTE_FLIES_SECONDS;
        self.chute.set_visible(share < 1.0);
        if share < 1.0 {
            let size = Vector3::new(
                share.mul_add(-0.5, 1.0),
                share.mul_add(-0.85, 1.0),
                share.mul_add(-0.3, 1.0),
            );
            let drift = Vector3::new(share * 1.6, share * 0.7, share * -0.8);
            let basis = Basis::from_axis_angle(Vector3::BACK, share * -0.9).scaled(size);
            self.chute
                .set_transform(Transform3D::new(basis, *left + drift));
        }
    }
}
