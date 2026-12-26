//! What happens after the last breath. The state calls it a success, so it may look like one.
//!
//! The body topples over backwards, everything that is not sewn on flies off, and the soul leaves
//! for a place without paperwork.

use godot::classes::MeshInstance3D;
use godot::prelude::*;

use super::motion::{fade, leaning, pitched, rolled, smooth, yawed};
use super::pose::{Hand, Pose, SIDES, Sole};
use super::rig::{Rig, SIZE};
use crate::batch::model;
use crate::space::random;

/// The moments of the performance.
const SHOCK: f32 = 0.16;
const IMPACT: f32 = 0.52;
const LEGS_DROP: f32 = 0.95;
const LEGS_DOWN: f32 = 1.2;
const LAST_TWITCH: f32 = 2.3;
const SOUL_LEAVES: f32 = 1.0;
const SOUL_GONE: f32 = 5.0;
const BURIED: f32 = 6.5;
const END: f32 = 7.0;
const GRAVITY: f32 = 13.0;

/// Something that flies off and stays where it lands.
struct Loose {
    place: Transform3D,
    velocity: Vector3,
    /// Axis times radians per second.
    spin: Vector3,
    /// How high it lies in the end.
    rest: f32,
}

pub(super) struct Remains {
    rig: Rig,
    start: Pose,
    aim: Basis,
    age: f32,
    /// Hat, teeth, shoes, and the weapon.
    loose: Vec<Loose>,
    /// The cart rolls on without its owner.
    cart_velocity: Vector3,
    cart: Vector3,
    soul: Option<(Gd<Node3D>, Option<Gd<MeshInstance3D>>)>,
}

impl Loose {
    fn new(place: Transform3D, velocity: Vector3, rest: f32) -> Self {
        let any = || random(-1.0, 1.0);
        Self {
            place,
            velocity: velocity + Vector3::new(any(), any() * 0.4, any()),
            spin: Vector3::new(any(), any(), any()) * 11.0,
            rest,
        }
    }

    fn update(&mut self, seconds: f32) {
        self.velocity.y = GRAVITY.mul_add(-seconds, self.velocity.y);
        self.place.origin += self.velocity * seconds;
        if self.place.origin.y < self.rest && self.velocity.y < 0.0 {
            self.place.origin.y = self.rest;
            self.velocity *= Vector3::new(0.45, -0.38, 0.45);
            self.spin *= 0.35;
            if self.velocity.y < 0.5 {
                self.velocity = Vector3::ZERO;
                self.spin = Vector3::ZERO;
            }
        }
        let speed = self.spin.length();
        if speed > 0.01 {
            let turn = Basis::from_axis_angle(self.spin / speed, speed * seconds);
            self.place.basis = turn * self.place.basis;
        }
    }
}

/// Lies on the back. `legs` is 1 when the legs point to the sky and 0 when they lie flat.
fn lying(aim: Basis, start: &Pose, legs: f32) -> Pose {
    let place = |x: f32, y: f32, z: f32| aim * Vector3::new(x, y, z);
    let flat = aim * pitched(-std::f32::consts::FRAC_PI_2);
    let hand = |side: f32| Hand {
        place: place(side * 0.72, 0.08, -1.0),
        front: place(0.0, 0.0, -1.0),
        elbow: place(side * 0.3, 0.3, 1.0),
    };
    let foot = |side: f32| {
        let down = Sole {
            place: place(side * 0.2, 0.12, 0.2),
            turn: aim * yawed(side * 0.5) * pitched(-1.35),
        };
        let up = Sole {
            place: place(side * 0.24, 0.66, -0.28),
            turn: aim * pitched(-2.6) * rolled(side * 0.3),
        };
        down.towards(up, legs)
    };
    Pose {
        hips: Transform3D::new(flat, place(0.0, 0.2, -0.4)),
        torso: flat,
        head: aim * pitched(-1.2) * rolled(0.45),
        hat: Basis::IDENTITY,
        hands: [hand(1.0), hand(-1.0)],
        feet: [foot(1.0), foot(-1.0)],
        knees: place(0.0, 1.0, 0.3),
        bag: flat,
        ..*start
    }
}

/// Jumps up with the arms in the air: so this is it.
fn shocked(aim: Basis, start: &Pose) -> Pose {
    let up = |point: Vector3| point + Vector3::UP * 0.22;
    let hand = |side: f32| Hand {
        place: start.hips.origin + aim * Vector3::new(side * 0.6, 0.95, 0.1),
        front: Vector3::UP,
        elbow: aim * Vector3::new(side, -0.4, 0.0),
    };
    let [left, right] = start.feet;
    let foot = |sole: Sole| Sole {
        place: up(sole.place),
        turn: sole.turn * pitched(0.5),
    };
    Pose {
        hips: Transform3D::new(start.hips.basis, up(start.hips.origin)),
        torso: aim * pitched(-0.35),
        head: aim * pitched(-0.7),
        hands: [hand(1.0), hand(-1.0)],
        feet: [foot(left), foot(right)],
        ..*start
    }
}

impl Remains {
    pub(super) fn new(mut rig: Rig, start: &Pose, aim: f32, velocity: Vector3) -> Self {
        rig.tint(None);
        rig.blend_in();
        rig.undress(true);
        let aim = yawed(aim);
        let parts = start.solve(&rig.build);
        let [[_, _, left], [_, _, right]] = parts.legs;
        let push = velocity.limit_length(Some(3.0));
        let throw = |x: f32, y: f32, z: f32| push * 0.5 + aim * Vector3::new(x, y, z);
        let weapon = start.weapon;
        let loose = vec![
            Loose::new(parts.hat, throw(0.4, 6.2, -1.4), 0.1),
            Loose::new(parts.teeth, throw(0.3, 4.6, 2.6), 0.05),
            Loose::new(left, throw(1.9, 5.2, 1.5), 0.08),
            Loose::new(right, throw(-1.6, 6.4, 0.9), 0.08),
            Loose::new(weapon, throw(-1.1, 2.6, 1.3), 0.17),
        ];
        let soul = model("soul").map(|soul| {
            rig.node.add_child(&soul);
            let mesh = soul.get_child(0);
            let mesh = mesh.and_then(|child| child.try_cast::<MeshInstance3D>().ok());
            (soul, mesh)
        });
        Self {
            cart: start.cart.origin,
            cart_velocity: push + aim * Vector3::new(0.0, 0.0, 1.3),
            rig,
            start: *start,
            aim,
            age: 0.0,
            loose,
            soul,
        }
    }

    /// Where dust rises in this frame, relative to the body.
    pub(super) fn update(&mut self, seconds: f32) -> Option<Vector3> {
        let before = self.age;
        self.age += seconds;
        let passed = |moment: f32| before < moment && self.age >= moment;
        let back = self.aim * Vector3::new(0.0, 0.1, -0.7);
        let dust = (passed(IMPACT) || passed(BURIED)).then_some(back);
        let pose = self.pose();
        self.rig.show_body(&pose);
        for item in &mut self.loose {
            item.update(seconds.min(0.05));
        }
        let mut places = self.loose.iter().map(|item| item.place);
        let [left, right] = &mut self.rig.shoes;
        for node in [&mut self.rig.hat, &mut self.rig.teeth, left, right] {
            if let Some(place) = places.next() {
                node.set_transform(place);
            }
        }
        if let Some(place) = places.next() {
            self.rig.place_weapon(&place);
        }
        self.roll(seconds);
        self.ascend();
        let left = 1.0 - smooth((self.age - BURIED) / (END - BURIED));
        self.rig
            .node
            .set_scale(Vector3::new(SIZE, SIZE * left.max(0.01), SIZE));
        dust
    }

    fn pose(&self) -> Pose {
        let age = self.age;
        let fall = ((age - SHOCK) / (IMPACT - SHOCK)).clamp(0.0, 1.0);
        let drop = ((age - LEGS_DROP) / (LEGS_DOWN - LEGS_DROP)).clamp(0.0, 1.0);
        let twitch = fade(age - LAST_TWITCH, 0.35, 0.12) * 0.35;
        let legs = drop.mul_add(-drop, 1.0).max(twitch);
        let mut pose = self
            .start
            .mix(&shocked(self.aim, &self.start), smooth(age / SHOCK))
            .mix(&lying(self.aim, &self.start, legs), fall * fall);
        // The ground is hard.
        let since = (age - IMPACT).max(0.0);
        let bounce = (since * 9.0).sin().abs() * (-since * 5.0).exp() * 0.2;
        pose.hips.origin.y += bounce;
        // Arms look for something to hold on to.
        let panic = fade(age, IMPACT, 0.12);
        for (hand, side) in pose.hands.iter_mut().zip(SIDES) {
            let (up, ahead) = side.mul_add(1.2, age * 26.0).sin_cos();
            hand.place += self.aim * Vector3::new(0.0, up, ahead) * (0.24 * panic);
        }
        pose
    }

    /// Rollators know no grief. Drip stands do and fall over.
    fn roll(&mut self, seconds: f32) {
        self.cart_velocity *= (-0.9 * seconds).exp();
        self.cart += self.cart_velocity * seconds;
        let (way, turns) = self.start.wheels;
        let rolled = self.cart.distance_to(self.start.cart.origin) / 0.13;
        let topples = if self.rig.has_wheels() {
            0.0
        } else {
            let fall = ((self.age - 0.3) / 0.7).clamp(0.0, 1.0);
            fall * fall * 1.5
        };
        let tilt = leaning(self.aim * Vector3::new(topples, 0.0, 0.0));
        let place = Transform3D::new(tilt * self.start.cart.basis, self.cart);
        self.rig.show_cart(&place, (way, turns + rolled));
    }

    fn ascend(&mut self) {
        let Some((soul, mesh)) = &mut self.soul else {
            return;
        };
        let age = self.age - SOUL_LEAVES;
        let span = SOUL_GONE - SOUL_LEAVES;
        soul.set_visible(age > 0.0 && age < span);
        if age <= 0.0 {
            return;
        }
        let sway = (age * 2.6).sin();
        let start = self.aim * Vector3::new(0.0, 0.3, -0.6);
        let height = age.mul_add(0.75, age * age * 0.1);
        let place = start + Vector3::new(sway * 0.22, height, 0.0);
        // It looks up to the camera, which must be heaven.
        let turn = yawed(sway * 0.3) * pitched(-0.75) * rolled(sway * 0.14);
        let size = smooth(age / 0.6).mul_add(0.95, 0.15);
        let basis = turn.scaled(Vector3::splat(size));
        soul.set_transform(Transform3D::new(basis, place));
        if let Some(mesh) = mesh {
            mesh.set_transparency(
                smooth(span.mul_add(-0.55, age) / (span * 0.45)).mul_add(0.55, 0.45),
            );
        }
    }

    pub(super) const fn is_over(&self) -> bool {
        self.age >= END
    }

    pub(super) fn remove(mut self) {
        self.rig.node.queue_free();
    }

    /// Where it lies, in the world.
    pub(super) fn place(&self) -> Vector3 {
        self.rig.node.get_position()
    }
}
