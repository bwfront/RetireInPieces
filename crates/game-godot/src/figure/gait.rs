//! Walking: feet that stand still on the ground while the body moves over them.
//!
//! Positions are places in the world. Each foot stays where it was put down until it is its turn to
//! take the next step, which ends where the body will be by then. So the feet always match the
//! speed, whatever direction the pensioner walks in.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use godot::prelude::*;

use super::motion::{blend, gap, smooth, yawed};
use super::people::Style;
use super::pose::SIDES;
use crate::space::{ease, turn};

/// Slower than this counts as standing.
const STILL: f32 = 0.35;
/// The speed of a healthy pensioner in a hurry.
pub(super) const HURRY: f32 = 5.0;
/// How far the hips may turn away from the aim, standing and walking.
const TWIST: f32 = 1.15;
/// Standing, a pensioner turns the feet when the upper body has turned this far.
const UNCOMFORTABLE: f32 = 0.75;
/// A single step while standing.
const SHUFFLE_SECONDS: f32 = 0.2;
const SLOPPY: f32 = 0.09;

#[derive(Debug, Clone, Copy)]
pub(super) struct Foot {
    /// On the ground, below the ankle.
    pub(super) place: Vector3,
    pub(super) yaw: f32,
    /// How far the step is, while there is one.
    pub(super) swing: Option<f32>,
    /// From 0 (just put down) to 1 (about to leave the ground).
    pub(super) stood: f32,
    from: (Vector3, f32),
}

/// What the body wants the feet to do.
#[derive(Debug, Clone, Copy)]
pub(super) struct Journey {
    /// On the ground below the hips.
    pub(super) center: Vector3,
    pub(super) velocity: Vector3,
    pub(super) aim: f32,
    /// From 0 to 1.
    pub(super) limp: f32,
    /// Half the distance between the feet.
    pub(super) stance: f32,
}

#[derive(Debug, Clone)]
pub(super) struct Gait {
    pub(super) feet: [Foot; 2],
    /// Where the hips look.
    pub(super) yaw: f32,
    /// From 0 to 1, one step with each foot.
    phase: f32,
    walks: bool,
    backwards: bool,
    turns: bool,
}

/// How the hips move with the feet.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Swagger {
    pub(super) height: f32,
    /// To the left, in the direction of the leg that carries.
    pub(super) shift: f32,
}

fn hurry(speed: f32) -> f32 {
    (speed / HURRY).min(1.0)
}

/// The share of time a foot is on the ground. Running pensioners fly a little.
fn duty(speed: f32) -> f32 {
    blend(0.62, 0.36, hurry(speed))
}

impl Foot {
    const fn lift_off(&mut self) {
        self.from = (self.place, self.yaw);
        self.swing = Some(0.0);
    }

    fn fly(&mut self, share: f32, target: Vector3, yaw: f32) {
        let eased = smooth(share);
        let (place, old) = self.from;
        self.place = place.lerp(target, eased);
        self.yaw = turn(old, yaw, eased);
        self.swing = Some(share);
        self.stood = 0.0;
    }
}

impl Gait {
    pub(super) fn new(center: Vector3, yaw: f32, stance: f32) -> Self {
        let foot = |side: f32| {
            let place = center + yawed(yaw) * (Vector3::RIGHT * (side * stance));
            Foot {
                place,
                yaw,
                swing: None,
                stood: 0.0,
                from: (place, yaw),
            }
        };
        let [left, right] = SIDES;
        Self {
            feet: [foot(left), foot(right)],
            yaw,
            phase: 0.0,
            walks: false,
            backwards: false,
            turns: false,
        }
    }

    pub(super) fn update(&mut self, journey: &Journey, style: &Style, seconds: f32) {
        self.face(journey, seconds);
        let speed = journey.velocity.length();
        if speed > STILL {
            if !self.walks {
                self.set_off(journey, speed);
            }
            self.walk(journey, style, seconds);
        } else {
            self.walks = false;
            self.settle(journey, seconds);
        }
        // Whoever is pushed around drags the feet along.
        let most = style.stride.mul_add(1.5, 0.12);
        for foot in &mut self.feet {
            let offset = foot.place - journey.center;
            if offset.length() > most {
                foot.place = journey.center + offset.normalized() * most;
            }
        }
    }

    /// The hips follow the feet, the feet follow the walk, but nobody can twist without limits.
    fn face(&mut self, journey: &Journey, seconds: f32) {
        let velocity = journey.velocity;
        let target = if velocity.length() > STILL {
            let off = gap(journey.aim, velocity.x.atan2(velocity.z));
            // Sideways could be both. Stick to what the legs already do.
            let limit = if self.backwards { 1.3 } else { 1.85 };
            self.backwards = off.abs() > limit;
            let off = if self.backwards { gap(PI, off) } else { off };
            self.turns = false;
            off.clamp(-TWIST, TWIST)
        } else {
            let off = gap(journey.aim, self.yaw);
            self.turns = off.abs() > if self.turns { 0.1 } else { UNCOMFORTABLE };
            if self.turns { 0.0 } else { off }
        };
        let off = gap(journey.aim, self.yaw).clamp(-FRAC_PI_2, FRAC_PI_2);
        let speed = if self.walks { 11.0 } else { 8.0 };
        self.yaw = journey.aim + (target - off).mul_add(ease(speed, seconds), off);
    }

    fn home(&self, journey: &Journey, side: f32) -> Vector3 {
        journey.center + yawed(self.yaw) * (Vector3::RIGHT * (side * journey.stance))
    }

    /// The first step belongs to the foot that is behind, or already in the air.
    fn set_off(&mut self, journey: &Journey, speed: f32) {
        self.walks = true;
        let duty = duty(speed);
        let behind = |foot: &Foot| match foot.swing {
            Some(_) => f32::NEG_INFINITY,
            None => (foot.place - journey.center).dot(journey.velocity),
        };
        let [left, right] = &self.feet;
        let (first, shift) = if behind(left) <= behind(right) {
            (left, 0.0)
        } else {
            (right, 0.5)
        };
        let share = first.swing.unwrap_or(0.0);
        self.phase = ((1.0 - duty).mul_add(share, duty) - shift).rem_euclid(1.0);
    }

    fn walk(&mut self, journey: &Journey, style: &Style, seconds: f32) {
        let speed = journey.velocity.length();
        let ahead = journey.velocity / speed;
        let duty = duty(speed);
        // A step reaches this far to the front and to the back.
        let reach = speed.mul_add(0.045, 0.11).min(style.stride);
        // Limping, one leg hurries to get off the ground.
        let hobble = journey.limp * 0.35 * (self.phase * TAU).sin();
        let rate = duty * speed / (2.0 * reach);
        self.phase = (rate * (1.0 + hobble)).mul_add(seconds, self.phase).fract();
        let homes = SIDES.map(|side| self.home(journey, side));
        for ((foot, home), shift) in self.feet.iter_mut().zip(homes).zip([0.0, 0.5]) {
            let local = (self.phase + shift).fract();
            if local < duty {
                let share = local / duty;
                if foot.swing.take().is_some() {
                    foot.place = home + ahead * (reach * 2.0f32.mul_add(-share, 1.0));
                    foot.yaw = self.yaw;
                }
                foot.stood = share;
            } else {
                if foot.swing.is_none() {
                    foot.lift_off();
                }
                let left = (1.0 - local) / rate;
                let target = home + journey.velocity * left + ahead * reach;
                foot.fly((local - duty) / (1.0 - duty), target, self.yaw);
            }
        }
    }

    /// Finishes the last step and then shuffles around until the stance is comfortable.
    fn settle(&mut self, journey: &Journey, seconds: f32) {
        let homes = SIDES.map(|side| self.home(journey, side));
        let mut busy = false;
        for (foot, home) in self.feet.iter_mut().zip(homes) {
            foot.stood = 0.0;
            if let Some(share) = foot.swing {
                let share = share + seconds / SHUFFLE_SECONDS;
                foot.fly(share.min(1.0), home, self.yaw);
                if share >= 1.0 {
                    foot.swing = None;
                } else {
                    busy = true;
                }
            }
        }
        if busy {
            return;
        }
        let yaw = self.yaw;
        let discomfort = |foot: &Foot, home: Vector3| {
            gap(foot.yaw, yaw)
                .abs()
                .mul_add(0.2, foot.place.distance_to(home))
        };
        let worst = self
            .feet
            .iter_mut()
            .zip(homes)
            .map(|(foot, home)| (discomfort(foot, home), foot))
            .max_by(|(a, _), (b, _)| a.total_cmp(b));
        if let Some((off, foot)) = worst
            && off > SLOPPY
        {
            foot.lift_off();
        }
    }

    pub(super) fn swagger(&self, speed: f32, limp: f32) -> Swagger {
        if !self.walks {
            return Swagger::default();
        }
        let hurry = hurry(speed);
        // The left foot carries in the middle of its time on the ground.
        let carried = duty(speed).mul_add(-0.5, self.phase) * TAU;
        // Walkers are highest above the leg that carries, runners lowest.
        let height = (carried * 2.0).cos() * blend(0.02, -0.05, hurry);
        let drop = limp * 0.07 * carried.cos().max(0.0);
        Swagger {
            height: height - drop,
            shift: carried.cos(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::people::PEOPLE;
    use super::{Gait, Journey, Vector3, yawed};

    const TICK: f32 = 1.0 / 60.0;

    /// Walks for some seconds and returns how far standing feet slid, and how often feet landed.
    fn slide(velocity: Vector3, aim: f32, limp: f32) -> Option<(f32, u32)> {
        let style = PEOPLE.first()?;
        let mut journey = Journey {
            center: Vector3::ZERO,
            velocity,
            aim,
            limp,
            stance: 0.12,
        };
        let mut gait = Gait::new(journey.center, aim, journey.stance);
        let (mut slid, mut steps) = (0.0_f32, 0);
        for _ in 0..240 {
            let before = gait.feet;
            journey.center += velocity * TICK;
            gait.update(&journey, style, TICK);
            for (old, new) in before.iter().zip(&gait.feet) {
                if old.swing.is_none() && new.swing.is_none() {
                    slid = slid.max(old.place.distance_to(new.place));
                }
                steps += u32::from(old.swing.is_some() && new.swing.is_none());
                assert!(new.place.distance_to(journey.center) < 0.75);
            }
        }
        Some((slid, steps))
    }

    #[test]
    fn feet_do_not_slide_in_any_direction() {
        for speed in [1.0, 3.0, 5.0] {
            for turn in [0.0, 0.8, 1.6, 2.4, 3.1] {
                let velocity = yawed(turn) * Vector3::BACK * speed;
                let result = slide(velocity, 0.0, 0.0);
                assert!(result.is_some_and(|(slid, steps)| slid < 1.0e-3 && steps > 8));
            }
        }
        let limping = slide(Vector3::BACK * 4.0, 0.0, 1.0);
        assert!(limping.is_some_and(|(slid, steps)| slid < 1.0e-3 && steps > 8));
    }

    #[test]
    fn hips_walk_backwards_instead_of_twisting_around() {
        let mut gait = Gait::new(Vector3::ZERO, 0.0, 0.12);
        let Some(style) = PEOPLE.first() else {
            return;
        };
        let journey = Journey {
            center: Vector3::ZERO,
            velocity: Vector3::FORWARD * 3.0,
            aim: 0.0,
            limp: 0.0,
            stance: 0.12,
        };
        for _ in 0..60 {
            gait.update(&journey, style, TICK);
        }
        assert!(gait.yaw.abs() < 0.1);
    }

    #[test]
    fn standing_feet_follow_a_turn_and_then_rest() {
        let mut gait = Gait::new(Vector3::ZERO, 0.0, 0.12);
        let Some(style) = PEOPLE.first() else {
            return;
        };
        let journey = Journey {
            center: Vector3::ZERO,
            velocity: Vector3::ZERO,
            aim: 1.4,
            limp: 0.0,
            stance: 0.12,
        };
        for _ in 0..180 {
            gait.update(&journey, style, TICK);
        }
        assert!((gait.yaw - 1.4).abs() < 0.2);
        for foot in &gait.feet {
            assert!(foot.swing.is_none() && (foot.yaw - 1.4).abs() < 0.6);
        }
    }
}
