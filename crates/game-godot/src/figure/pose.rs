//! What a body does at one moment, and where that puts every part of it.
//!
//! Everything is relative to the spot on the ground where the figure stands, but not turned with it.
//! Sides come in pairs: first the figure's left (+X when it looks along +Z), then its right.

use godot::prelude::*;

use super::motion::{bend, blend, hanging, moved, turned};

pub(super) const SIDES: [f32; 2] = [1.0, -1.0];
/// From the wrist to the middle of the fist.
const FIST: f32 = 0.045;

/// Where the joints of a model are while it stands straight. The model decides, not the code.
#[derive(Debug, Clone, Copy)]
pub(super) struct Build {
    /// The height of the hips above the ground.
    pub(super) hips: f32,
    /// From the hips to the waist.
    pub(super) waist: Vector3,
    /// From the waist to the neck, and from there to the middle of the hat.
    pub(super) neck: Vector3,
    pub(super) hat: Vector3,
    pub(super) teeth: Vector3,
    /// From the hips to where the bag dangles.
    pub(super) bag: Vector3,
    /// From the waist to the left shoulder, and from the hips to the left leg.
    pub(super) shoulder: Vector3,
    pub(super) leg: Vector3,
    /// Lengths of the upper and the lower part.
    pub(super) arms: (f32, f32),
    pub(super) legs: (f32, f32),
    pub(super) ankle: f32,
}

/// What a hand holds on to, or where it is when it holds nothing.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hand {
    pub(super) place: Vector3,
    /// Where the thumb points: along a barrel or a handle.
    pub(super) front: Vector3,
    /// Where the elbow points.
    pub(super) elbow: Vector3,
}

/// The ankle.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sole {
    pub(super) place: Vector3,
    pub(super) turn: Basis,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Pose {
    pub(super) hips: Transform3D,
    pub(super) torso: Basis,
    pub(super) head: Basis,
    /// On top of the turn of the head.
    pub(super) hat: Basis,
    pub(super) hands: [Hand; 2],
    pub(super) feet: [Sole; 2],
    /// Where the knees point.
    pub(super) knees: Vector3,
    pub(super) weapon: Transform3D,
    pub(super) bag: Basis,
    pub(super) cart: Transform3D,
    /// Direction and turns of the wheels, in radians.
    pub(super) wheels: (f32, f32),
}

/// The upper part, the lower part, and the hand or foot.
pub(super) type Limb = [Transform3D; 3];

/// Where every part goes.
#[derive(Debug, Clone, Copy)]
pub(super) struct Parts {
    pub(super) hips: Transform3D,
    pub(super) torso: Transform3D,
    pub(super) head: Transform3D,
    pub(super) hat: Transform3D,
    pub(super) teeth: Transform3D,
    pub(super) bag: Transform3D,
    pub(super) arms: [Limb; 2],
    pub(super) legs: [Limb; 2],
}

fn mirrored(point: Vector3, side: f32) -> Vector3 {
    Vector3::new(point.x * side, point.y, point.z)
}

fn mix_hands(from: Hand, to: Hand, share: f32) -> Hand {
    Hand {
        place: from.place.lerp(to.place, share),
        front: from.front.lerp(to.front, share),
        elbow: from.elbow.lerp(to.elbow, share),
    }
}

fn mix_soles(from: Sole, to: Sole, share: f32) -> Sole {
    Sole {
        place: from.place.lerp(to.place, share),
        turn: turned(&from.turn, &to.turn, share),
    }
}

impl Sole {
    pub(super) fn towards(self, other: Self, share: f32) -> Self {
        mix_soles(self, other, share)
    }
}

impl Hand {
    pub(super) fn towards(self, other: Self, share: f32) -> Self {
        mix_hands(self, other, share)
    }
}

impl Pose {
    pub(super) fn mix(&self, other: &Self, share: f32) -> Self {
        let ([left, right], [others_left, others_right]) = (self.hands, other.hands);
        let ([left_foot, right_foot], [others_left_foot, others_right_foot]) =
            (self.feet, other.feet);
        Self {
            hips: moved(&self.hips, &other.hips, share),
            torso: turned(&self.torso, &other.torso, share),
            head: turned(&self.head, &other.head, share),
            hat: turned(&self.hat, &other.hat, share),
            hands: [
                mix_hands(left, others_left, share),
                mix_hands(right, others_right, share),
            ],
            feet: [
                mix_soles(left_foot, others_left_foot, share),
                mix_soles(right_foot, others_right_foot, share),
            ],
            knees: self.knees.lerp(other.knees, share),
            weapon: moved(&self.weapon, &other.weapon, share),
            bag: turned(&self.bag, &other.bag, share),
            cart: moved(&self.cart, &other.cart, share),
            wheels: (
                blend(self.wheels.0, other.wheels.0, share),
                blend(self.wheels.1, other.wheels.1, share),
            ),
        }
    }

    pub(super) fn solve(&self, build: &Build) -> Parts {
        let at = |parent: &Transform3D, offset: Vector3| parent.origin + parent.basis * offset;
        let torso = Transform3D::new(self.torso, at(&self.hips, build.waist));
        let head = Transform3D::new(self.head, at(&torso, build.neck));
        let limb = |start: Vector3, end: Vector3, lengths, pole, front| {
            let (middle, end) = bend(start, end, lengths, pole);
            (
                Transform3D::new(hanging(start, middle, front), start),
                Transform3D::new(hanging(middle, end, front), middle),
                end,
            )
        };
        let arm = |side: f32, hand: Hand| {
            let shoulder = at(&torso, mirrored(build.shoulder, side));
            // The fist closes around the target, so the wrist stops a little before it.
            let way = (hand.place - shoulder).try_normalized();
            let wrist = hand.place - way.unwrap_or(Vector3::DOWN) * FIST;
            let (upper, lower, end) = limb(shoulder, wrist, build.arms, hand.elbow, hand.front);
            let grasp = hanging(lower.origin, end, hand.front);
            [upper, lower, Transform3D::new(grasp, end)]
        };
        let leg = |side: f32, sole: Sole| {
            let start = at(&self.hips, mirrored(build.leg, side));
            let (upper, lower, end) = limb(start, sole.place, build.legs, self.knees, self.knees);
            [upper, lower, Transform3D::new(sole.turn, end)]
        };
        let ([left, right], [left_foot, right_foot]) = (self.hands, self.feet);
        let [one, other] = SIDES;
        Parts {
            hips: self.hips,
            torso,
            head,
            hat: Transform3D::new(head.basis * self.hat, at(&head, build.hat)),
            teeth: Transform3D::new(head.basis, at(&head, build.teeth)),
            bag: Transform3D::new(self.bag, at(&self.hips, build.bag)),
            arms: [arm(one, left), arm(other, right)],
            legs: [leg(one, left_foot), leg(other, right_foot)],
        }
    }
}
