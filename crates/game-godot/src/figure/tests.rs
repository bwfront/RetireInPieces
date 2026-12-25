//! Moves the pensioners without Godot and looks at their hands and feet.

use godot::prelude::Vector3;

use super::actor::{Actor, Cues};
use super::grips::{self, Hold};
use super::people::{Cart, PEOPLE, Style};
use super::pose::{Build, Parts, Pose, SIDES};

const TICK: f32 = 1.0 / 60.0;

/// The grandma is the shortest of the models, the officer the tallest.
const SIZES: [f32; 2] = [0.62, 0.74];

const fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

const fn build(hips: f32) -> Build {
    let limb = (hips - 0.14) / 2.0;
    Build {
        hips,
        waist: v(0.0, 0.07, 0.0),
        neck: v(0.0, 0.52, 0.02),
        hat: v(0.0, 0.22, 0.0),
        teeth: v(0.0, 0.1, 0.12),
        bag: v(0.3, 0.1, 0.0),
        shoulder: v(0.26, 0.44, 0.0),
        leg: v(0.11, -0.05, 0.0),
        arms: (0.285, 0.285),
        legs: (limb, limb),
        ankle: 0.09,
    }
}

fn actor(style: &'static Style, hips: f32) -> Actor {
    Actor::new(style, build(hips), (Vector3::ZERO, 0.0), 0.3)
}

fn healthy() -> Cues {
    Cues {
        health: 1.0,
        ..Cues::default()
    }
}

/// Moves on for some seconds, with `rate` pictures per second, and returns the last pose.
fn play(actor: &mut Actor, cues: &mut Cues, seconds: f32, rate: f32) -> Pose {
    let step = 1.0 / rate;
    let mut left = seconds;
    loop {
        cues.place += cues.velocity * step;
        let pose = actor.update(cues, step);
        left -= step;
        if left <= step * 0.5 {
            return pose;
        }
    }
}

/// Where the fists are, left and right.
fn fists(parts: &Parts) -> [Vector3; 2] {
    parts.arms.map(|[.., hand]| hand.origin)
}

#[test]
fn hands_reach_every_weapon() {
    for style in &PEOPLE {
        for hips in SIZES {
            for weapon in grips::known().chain(["something_new"]) {
                let grip = grips::grip(weapon);
                let mut actor = actor(style, hips);
                actor.hold(grip);
                let mut cues = Cues {
                    firing: true,
                    spin: 1.0,
                    ..healthy()
                };
                let pose = play(&mut actor, &mut cues, 1.5, 60.0);
                let [left, right] = fists(&pose.solve(&build(hips)));
                if style.cart == Cart::Pushed {
                    // One hand may stay on the frame.
                    for (fist, hand) in [left, right].into_iter().zip(pose.hands) {
                        let gap = fist.distance_to(hand.place);
                        assert!(gap < 0.12, "{} {weapon}: {gap}", style.id);
                    }
                    continue;
                }
                let gap = right.distance_to(pose.weapon * grip.right);
                assert!(gap < 0.12, "{} {weapon} right: {gap}", style.id);
                if matches!(grip.hold, Hold::TwoHanded | Hold::Heavy) {
                    let gap = left.distance_to(pose.weapon * grip.left);
                    assert!(gap < 0.12, "{} {weapon} left: {gap}", style.id);
                }
            }
        }
    }
}

#[test]
fn feet_stand_on_the_ground_and_never_below_it() {
    for style in &PEOPLE {
        for speed in [0.0, 2.0, 5.0] {
            let mut actor = actor(style, 0.68);
            let mut cues = Cues {
                velocity: v(speed, 0.0, 0.0),
                ..healthy()
            };
            for _ in 0..180 {
                let pose = play(&mut actor, &mut cues, TICK, 60.0);
                let parts = pose.solve(&build(0.68));
                let heights = parts.legs.map(|[.., foot]| foot.origin.y);
                let [left, right] = heights;
                assert!(left.min(right) > 0.05, "{} {heights:?}", style.id);
                // Only those in a hurry leave the ground.
                assert!(
                    speed > 2.0 || left.min(right) < 0.2,
                    "{} {heights:?}",
                    style.id
                );
            }
        }
    }
}

#[test]
fn motion_does_not_depend_on_the_frame_rate() {
    for style in &PEOPLE {
        let hips = [30.0, 144.0].map(|rate| {
            let mut actor = actor(style, 0.68);
            let mut cues = Cues {
                velocity: v(0.0, 0.0, 3.0),
                ..healthy()
            };
            let pose = play(&mut actor, &mut cues, 1.0, rate);
            pose.hips.origin
        });
        let [slow, fast] = hips;
        assert!(slow.distance_to(fast) < 0.05, "{} {hips:?}", style.id);
    }
}

#[test]
fn nothing_jumps_between_two_frames() {
    for style in &PEOPLE {
        let mut actor = actor(style, 0.68);
        let mut cues = healthy();
        let mut last = play(&mut actor, &mut cues, TICK, 60.0);
        for tick in 0..600 {
            cues.velocity = match tick / 60 {
                1 | 2 => v(0.0, 0.0, 4.0),
                3 => v(-4.0, 0.0, 0.0),
                4 => v(0.0, 0.0, 9.0),
                _ => Vector3::ZERO,
            };
            cues.rushing = tick / 60 == 4;
            cues.interacting = tick / 60 == 6;
            if tick == 480 {
                actor.cheer(1.0);
            }
            let pose = play(&mut actor, &mut cues, TICK, 60.0);
            let moved = pose.hips.origin.distance_to(last.hips.origin);
            assert!(moved < 0.2, "{} hips at {tick}: {moved}", style.id);
            assert!(pose.hips.is_finite() && pose.weapon.is_finite());
            for (hand, before) in pose.hands.iter().zip(last.hands) {
                let moved = hand.place.distance_to(before.place);
                assert!(moved < 0.4, "{} hand at {tick}: {moved}", style.id);
            }
            last = pose;
        }
    }
}

#[test]
fn shots_push_the_weapon_back_and_it_returns() {
    for style in PEOPLE.iter().filter(|style| style.cart != Cart::Pushed) {
        let mut actor = actor(style, 0.68);
        let mut cues = Cues {
            firing: true,
            ..healthy()
        };
        let before = play(&mut actor, &mut cues, 1.0, 60.0).weapon.origin.z;
        actor.shoot(1.0);
        let pushed = play(&mut actor, &mut cues, 0.05, 60.0).weapon.origin.z;
        let after = play(&mut actor, &mut cues, 1.0, 60.0).weapon.origin.z;
        assert!(pushed < before - 0.05, "{} {before} {pushed}", style.id);
        assert!(
            (after - before).abs() < 0.03,
            "{} {before} {after}",
            style.id
        );
    }
}

#[test]
fn thrown_things_leave_the_hand_for_a_moment() {
    let Some(style) = PEOPLE.first() else { return };
    let mut actor = actor(style, 0.68);
    actor.hold(grips::grip("slipper"));
    let mut cues = healthy();
    play(&mut actor, &mut cues, 0.5, 60.0);
    assert!(actor.shows_weapon());
    actor.shoot(1.0);
    assert!(!actor.shows_weapon());
    play(&mut actor, &mut cues, 0.5, 60.0);
    assert!(actor.shows_weapon());
}

#[test]
fn cheering_hands_go_up_and_come_down() {
    for style in &PEOPLE {
        let mut actor = actor(style, 0.68);
        let mut cues = healthy();
        actor.cheer(1.5);
        let up = play(&mut actor, &mut cues, 1.0, 60.0);
        let shoulders = up.hips.origin.y + 0.5;
        for (hand, side) in up.hands.iter().zip(SIDES) {
            assert!(hand.place.y > shoulders, "{} {side}", style.id);
        }
        actor.gesticulate(0);
        let down = play(&mut actor, &mut cues, 9.0, 60.0);
        let [_, right] = down.hands;
        assert!(right.place.y < shoulders + 0.05, "{}", style.id);
    }
}
