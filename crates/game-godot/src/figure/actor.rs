//! Turns what a pensioner does into a pose, frame by frame. Knows nothing about Godot's nodes.
//!
//! Every activity has a weight between 0 and 1 that follows the simulation smoothly, and the pose
//! is the sum of all of them. All lengths are those of the model, before it is enlarged.

use std::f32::consts::{PI, TAU};

use godot::prelude::*;

use super::gait::{Gait, HURRY, Journey};
use super::gestures::{Doing, Gesture};
use super::grips::{self, Grip, HEIGHT, Hold, REACH};
use super::motion::{Dice, Spring, blend, fade, leaning, moved, pitched, rolled, smooth, yawed};
use super::people::{Cart, Style};
use super::pose::{Build, Hand, Pose, SIDES, Sole};
use crate::space::{ease, turn};

/// Below this share of the health, every step hurts.
const LIMPS_BELOW: f32 = 1.0 / 3.0;
/// So long after the last shot, the weapon sinks.
const ALERT_SECONDS: f32 = 1.4;
const CHEER_HOPS: f32 = 2.1;
/// The height of shoulders that are just right for the weapon models.
const TALL: f32 = 1.2;
const WHEEL_RADIUS: f32 = 0.13;
/// A blow with a walking stick, and the way back.
const SWING_SECONDS: (f32, f32) = (0.14, 0.32);
/// A new thing to throw appears in the hand.
const REFILL_SECONDS: f32 = 0.28;

/// Throwing something with the other hand.
const TOSS_SECONDS: f32 = 0.42;

/// What the simulation says about a pensioner.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Cues {
    /// On the ground, in lengths of the model.
    pub(super) place: Vector3,
    pub(super) velocity: Vector3,
    pub(super) aim: f32,
    /// From 0 to 1.
    pub(super) health: f32,
    pub(super) spin: f32,
    pub(super) firing: bool,
    pub(super) rushing: bool,
    pub(super) interacting: bool,
    /// Meters above the ground, on the way down.
    pub(super) altitude: f32,
}

/// How much of each activity is visible, from 0 to 1.
#[derive(Debug, Clone, Copy, Default)]
struct Weights {
    walk: f32,
    alert: f32,
    rush: f32,
    busy: f32,
    cheer: f32,
    limp: f32,
    aloft: f32,
}

/// The frame all parts of a pose have in common.
struct Frame {
    aim: Basis,
    /// The direction and amount of all tilting.
    lean: Vector3,
    hips: Transform3D,
    torso: Basis,
    /// The middle of the neck.
    neck: Vector3,
    doing: Doing,
    /// Up and down while cheering.
    hop: f32,
}

#[derive(Debug, Clone)]
pub(super) struct Actor {
    pub(super) style: &'static Style,
    build: Build,
    grip: Grip,
    gait: Gait,
    weights: Weights,
    /// The velocity a moment ago.
    slow: Vector3,
    rush: Vector3,
    lean: Spring,
    /// How far the weapon jumps: up, and back.
    kick: Spring,
    flinch: Spring,
    squat: Spring,
    dangle: Spring,
    /// Where the cart is in the world, the direction of its wheels, and how far they have turned.
    cart: (Vector3, f32, f32),
    dice: Dice,
    /// Between -1 and 1, different in every frame.
    noise: Vector3,
    age: f32,
    since_shot: f32,
    since_toss: f32,
    idle: f32,
    gesture: Option<(Gesture, f32)>,
    pause: f32,
    cheer_left: f32,
}

fn approach(value: &mut f32, wanted: bool, (up, down): (f32, f32), seconds: f32) {
    let (target, speed) = if wanted { (1.0, up) } else { (0.0, down) };
    *value = blend(*value, target, ease(speed, seconds));
}

const fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

impl Actor {
    /// `seed` is between 0 and 1. It keeps a team from moving in step.
    pub(super) fn new(
        style: &'static Style,
        build: Build,
        (place, aim): (Vector3, f32),
        seed: f32,
    ) -> Self {
        Self {
            style,
            build,
            grip: grips::grip(""),
            gait: Gait::new(place, aim, build.leg.x),
            weights: Weights::default(),
            slow: Vector3::ZERO,
            rush: Vector3::BACK,
            lean: Spring::default(),
            kick: Spring::default(),
            flinch: Spring::default(),
            squat: Spring::default(),
            dangle: Spring::default(),
            cart: (place, aim, 0.0),
            dice: Dice::new(seed),
            noise: Vector3::ZERO,
            age: seed * 9.0,
            since_shot: 9.0,
            since_toss: 9.0,
            idle: 0.0,
            gesture: None,
            pause: seed.mul_add(2.0, 1.5),
            cheer_left: 0.0,
        }
    }

    pub(super) const fn hold(&mut self, grip: Grip) {
        self.grip = grip;
    }

    /// The hands are empty for a moment after a throw.
    pub(super) fn shows_weapon(&self) -> bool {
        self.grip.hold != Hold::Throw || self.since_shot > REFILL_SECONDS
    }

    /// `strength` is 1 for a weapon that nobody should fire at that age.
    pub(super) fn shoot(&mut self, strength: f32) {
        self.since_shot = 0.0;
        let twitch = self.dice.between(-0.5, 0.5) * strength;
        self.kick.push(v(twitch, 5.0 * strength, 6.0 * strength));
    }

    /// The left hand throws something, whatever the right one is doing.
    pub(super) const fn toss(&mut self) {
        self.since_toss = 0.0;
        self.gesture = None;
        self.idle = 0.0;
    }

    /// How far a throw with the left hand is, from 0 to 1, and how much of it is visible.
    fn tossing(&self) -> (f32, f32) {
        let share = smooth(self.since_toss / TOSS_SECONDS);
        (share, fade(self.since_toss, TOSS_SECONDS, 0.09))
    }

    pub(super) fn suffer(&mut self) {
        let way = self.dice.between(0.0, TAU);
        self.flinch
            .push(v(7.0f32.mul_add(way.sin(), 5.0), 0.0, 11.0 * way.cos()));
        self.gesture = None;
        self.idle = 0.0;
    }

    pub(super) fn land(&mut self, strength: f32) {
        self.squat.push(Vector3::DOWN * (3.2 * strength));
        let aside = self.dice.between(-3.0, 3.0);
        self.dangle.push(v(aside, 0.0, 3.0));
    }

    pub(super) const fn cheer(&mut self, seconds: f32) {
        self.cheer_left = seconds;
    }

    /// Shows one of the gestures of this character right now, whatever its number. Returns how
    /// long it takes.
    pub(super) fn gesticulate(&mut self, number: usize) -> f32 {
        let gesture = self.style.gestures.iter().cycle().nth(number);
        self.gesture = gesture.map(|gesture| (*gesture, 0.0));
        gesture.map_or(0.0, |gesture| gesture.seconds)
    }

    /// Where the hips are above the ground: behind the weapon.
    fn seat(&self, aim: f32) -> Vector3 {
        let back = if self.style.cart == Cart::Pushed {
            0.42
        } else {
            0.17
        };
        yawed(aim) * v(0.0, 0.0, -back)
    }

    pub(super) fn update(&mut self, cues: &Cues, seconds: f32) -> Pose {
        self.age += seconds;
        self.since_shot += seconds;
        self.since_toss += seconds;
        self.noise = v(
            self.dice.between(-1.0, 1.0),
            self.dice.between(-1.0, 1.0),
            0.0,
        );
        self.cheer_left -= seconds;
        self.fidget(cues, seconds);
        self.weigh(cues, seconds);
        self.swing(cues, seconds);
        let journey = Journey {
            center: cues.place + self.seat(cues.aim),
            velocity: cues.velocity,
            aim: cues.aim,
            limp: self.weights.limp,
            stance: self.build.leg.x,
        };
        self.gait.update(&journey, self.style, seconds);
        self.roll(cues, seconds);
        self.pose(cues)
    }

    /// Bored hands find something to do.
    fn fidget(&mut self, cues: &Cues, seconds: f32) {
        let moves = cues.velocity.length() > 0.5 || cues.rushing;
        let calm = !moves && !cues.firing && !cues.interacting && cues.altitude <= 0.0;
        if !calm || self.since_shot < ALERT_SECONDS || self.cheer_left > 0.0 {
            self.idle = 0.0;
            // Let the hand come back quickly instead of dropping the gesture at once.
            if let Some((gesture, age)) = &mut self.gesture {
                *age = age.max(gesture.seconds - 0.2);
            }
        }
        self.idle += seconds;
        self.gesture = self
            .gesture
            .map(|(gesture, age)| (gesture, age + seconds))
            .filter(|(gesture, age)| *age < gesture.seconds);
        if self.gesture.is_none() && self.idle > self.pause {
            self.idle = 0.0;
            self.pause = self.dice.between(1.6, 4.5);
            let roll = self.dice.between(0.0, 1.0);
            let odds = [0.4, 0.65, 0.85];
            self.gesticulate(odds.iter().filter(|odd| roll > **odd).count());
        }
    }

    fn weigh(&mut self, cues: &Cues, seconds: f32) {
        let speed = cues.velocity.length();
        let share = (speed / HURRY).min(1.0);
        let weights = &mut self.weights;
        weights.walk = blend(weights.walk, share, ease(12.0, seconds));
        let alert = cues.firing || cues.spin > 0.05 || self.since_shot < ALERT_SECONDS;
        approach(&mut weights.alert, alert, (22.0, 5.0), seconds);
        approach(&mut weights.rush, cues.rushing, (32.0, 9.0), seconds);
        let busy = cues.interacting && speed < 1.0;
        approach(&mut weights.busy, busy, (11.0, 11.0), seconds);
        approach(
            &mut weights.cheer,
            self.cheer_left > 0.0,
            (9.0, 7.0),
            seconds,
        );
        let hurts = cues.health < LIMPS_BELOW;
        approach(&mut weights.limp, hurts, (4.0, 4.0), seconds);
        approach(
            &mut weights.aloft,
            cues.altitude > 0.0,
            (40.0, 14.0),
            seconds,
        );
        if let Some(way) = cues.velocity.try_normalized()
            && cues.rushing
        {
            self.rush = way;
        }
    }

    /// Everything that keeps swinging for a while.
    fn swing(&mut self, cues: &Cues, seconds: f32) {
        // Bodies lean into a start and against a stop.
        let velocity = cues.velocity.limit_length(Some(HURRY * 1.3));
        self.slow = self.slow.lerp(velocity, ease(6.5, seconds));
        let gain = velocity - self.slow;
        self.lean.update(gain * 0.085, 2.6, 0.6, seconds);
        self.dangle.update(gain * 0.12, 1.7, 0.16, seconds);
        self.kick.update(Vector3::ZERO, 4.2, 0.62, seconds);
        self.flinch.update(Vector3::ZERO, 3.0, 0.42, seconds);
        self.squat.update(Vector3::ZERO, 2.6, 0.5, seconds);
    }

    fn roll(&mut self, cues: &Cues, seconds: f32) {
        let speed = cues.velocity.length();
        let (place, wheels, turns) = &mut self.cart;
        *turns = (speed * seconds / WHEEL_RADIUS + *turns).rem_euclid(TAU);
        if speed > 0.3 {
            let way = cues.velocity.x.atan2(cues.velocity.z);
            *wheels = turn(*wheels, way, ease(14.0, seconds));
        }
        let behind = yawed(self.gait.yaw) * v(0.2, 0.0, -0.32);
        let anchor = cues.place + yawed(cues.aim) * v(0.0, 0.0, -0.17);
        let wanted = anchor + behind * (1.0 - self.weights.rush);
        *place = place.lerp(wanted, ease(16.0, seconds));
        // Never lose the patient.
        let rope = *place - wanted;
        if rope.length() > 0.22 {
            *place = wanted + rope.normalized() * 0.22;
        }
    }

    fn frame(&self, cues: &Cues) -> Frame {
        let (style, weights) = (self.style, self.weights);
        let speed = cues.velocity.length();
        let swagger = self.gait.swagger(speed, weights.limp);
        let doing = self
            .gesture
            .map_or_else(Doing::default, |(gesture, age)| gesture.at(age));
        let aim = yawed(cues.aim);
        let breath = (self.age * 1.9).sin();
        let way = cues.velocity.try_normalized().unwrap_or(Vector3::ZERO);
        let rush = self.rush * (style.rush.lean * weights.rush);
        let lean = self.lean.value * (1.0 - weights.rush) + way * (0.17 * weights.walk) + rush;
        // A hit moves everything.
        let lean = lean + aim * v(-self.flinch.value.z, 0.0, self.flinch.value.x) * 0.5;
        let beat = (self.age * CHEER_HOPS * PI).sin();
        let hop = beat.abs() * 0.2 * weights.cheer;
        let heavy = if self.grip.hold == Hold::Heavy && style.cart != Cart::Pushed {
            0.05
        } else {
            0.0
        };
        let knees = 0.03f32.mul_add(
            weights.limp,
            0.2f32.mul_add(
                weights.busy,
                f32::mul_add(
                    heavy,
                    weights.alert,
                    0.035f32.mul_add(weights.walk, 0.03 + style.crouch),
                ),
            ),
        );
        let knees = blend(knees, -style.rush.lift, weights.rush);
        let rocking = style.waddle * swagger.shift * weights.walk;
        let hips_turn = yawed(self.gait.yaw);
        let height = self.build.hips - knees + swagger.height + self.squat.value.y + hop;
        let place = self.seat(cues.aim)
            + hips_turn * v(rocking * 0.35, 0.0, 0.0)
            + Vector3::UP * breath.mul_add(0.004, height);
        let hips = leaning(lean * blend(0.4, 0.85, weights.rush)) * hips_turn * rolled(-rocking);
        let (flinch, kick) = (self.flinch.value, self.kick.value);
        let bow = f32::mul_add(
            kick.z,
            -0.5,
            0.35f32.mul_add(
                -weights.cheer,
                0.14f32.mul_add(
                    weights.limp,
                    0.5f32.mul_add(
                        weights.busy,
                        doing
                            .chest
                            .mul_add(doing.weight, breath.mul_add(0.018, style.stoop)),
                    ),
                ) + flinch.x,
            ),
        );
        let cocked = self.cocked();
        // The left shoulder swings back and then ahead.
        let (share, throws) = self.tossing();
        let twist = blend(0.45, -0.5, share) * throws;
        let torso = leaning(lean)
            * aim
            * yawed(
                cocked.mul_add(0.35, -0.3 * weights.alert * (1.0 - weights.busy)) + kick.x + twist,
            )
            * pitched(bow)
            * rolled((beat * 0.12).mul_add(weights.cheer, rocking.mul_add(-0.6, flinch.z)));
        let hips = Transform3D::new(hips, place);
        Frame {
            aim,
            lean,
            torso,
            neck: hips * self.build.waist + torso * self.build.neck,
            hips,
            doing,
            hop,
        }
    }

    /// Where a swung weapon is: from the right (negative) to the left. Angle in radians.
    fn cocked(&self) -> f32 {
        if self.grip.hold != Hold::Swing {
            return 0.0;
        }
        let (blow, back) = SWING_SECONDS;
        let (rest, from, to) = (-0.55, -1.5, 1.35);
        if self.since_shot < blow {
            blend(from, to, smooth(self.since_shot / blow))
        } else {
            blend(to, rest, smooth((self.since_shot - blow) / back))
        }
    }

    /// How much longer an arm would have to be to get there.
    fn missing(&self, frame: &Frame, place: Vector3, side: f32) -> f32 {
        let (upper, lower) = self.build.arms;
        let down = self.build.shoulder.y - self.build.neck.y;
        let shoulder = v(side * self.build.shoulder.x, down, 0.0);
        let shoulder = frame.neck + frame.torso * shoulder;
        shoulder.distance_to(place) - (upper + lower)
    }

    /// The middle of the weapon and its rotation.
    fn weapon(&self, cues: &Cues, frame: &Frame) -> Transform3D {
        let weights = self.weights;
        let kick = self.kick.value;
        let carried = self.style.cart == Cart::Pushed;
        let calm = if carried { 0.0 } else { 1.0 - weights.alert };
        let shiver = cues.spin * if carried { 0.006 } else { 0.01 };
        let shiver = self.noise * shiver;
        // Short people carry it lower.
        let shoulders = self.build.hips + self.build.waist.y + self.build.shoulder.y;
        let sunk = (shoulders - TALL).mul_add(0.8, (frame.hips.origin.y - self.build.hips) * 0.7);
        let sunk = if carried { 0.0 } else { sunk };
        let jolt = v(0.0, kick.y * 0.12, -kick.z);
        let aside = if carried { 0.0 } else { self.grip.aside };
        let base = match self.grip.hold {
            Hold::TwoHanded | Hold::Heavy => {
                let place = v(
                    aside,
                    0.07f32.mul_add(-calm, HEIGHT + sunk),
                    0.07f32.mul_add(-calm, REACH) + self.grip.ahead,
                );
                let turn = yawed(f32::mul_add(calm, 0.22, kick.x * 0.4))
                    * pitched(f32::mul_add(calm, 0.3, -kick.y) + self.flinch.value.x);
                Transform3D::new(frame.aim * turn, frame.aim * (place + jolt + shiver))
            }
            Hold::OneHanded => {
                let place = v(
                    -0.16,
                    0.2f32.mul_add(-calm, HEIGHT + 0.16 + sunk),
                    0.1f32.mul_add(-calm, REACH),
                );
                let turn = pitched(kick.y.mul_add(-1.5, calm * 0.6));
                Transform3D::new(frame.aim * turn, frame.aim * (place + jolt))
            }
            Hold::Swing | Hold::Throw => self.arm(cues, frame),
        };
        if carried {
            return base;
        }
        // Short arms pull it closer.
        let mut base = base;
        if matches!(self.grip.hold, Hold::TwoHanded | Hold::Heavy) {
            // The arms are not parallel to the barrel, so the first guess is a little short.
            for _ in 0..2 {
                let still = |grip: Vector3| base * grip - frame.aim * jolt;
                let left = self.missing(frame, still(self.grip.left), 1.0);
                let missing = left.max(self.missing(frame, still(self.grip.right), -1.0));
                base.origin -= frame.aim * Vector3::BACK * missing.clamp(0.0, 0.25);
            }
        }
        // Held high in one hand, as proof of competence.
        let sway = (self.age * CHEER_HOPS * PI).sin() * 0.2;
        let high = frame.neck + frame.aim * v(-0.4, 0.3, 0.12);
        let raised = Transform3D::new(frame.aim * rolled(sway + 0.15) * pitched(-1.2), high);
        // On the back, so that both hands are free.
        let barrel = v(0.85, 0.6, 0.0).normalized();
        let top = Vector3::FORWARD;
        let slung = Basis::from_cols(top.cross(barrel), top, barrel);
        let back = frame.neck + frame.torso * v(-0.12, -0.3, -0.36);
        let slung = Transform3D::new(frame.torso * slung, back);
        let raised = moved(&base, &raised, weights.cheer);
        moved(&raised, &slung, weights.busy)
    }

    /// Weapons that go where the right hand goes: sticks and things to throw.
    fn arm(&self, cues: &Cues, frame: &Frame) -> Transform3D {
        let shoulder = frame.neck + frame.torso * v(-self.build.shoulder.x, -0.1, 0.0);
        let (turn, hand) = if self.grip.hold == Hold::Swing {
            let angle = self.cocked();
            // At rest it leans on the shoulder, in a blow it is level.
            let level = 1.0 - smooth((self.since_shot - SWING_SECONDS.0) / SWING_SECONDS.1);
            let turn = yawed(angle) * pitched(blend(-1.0, 0.15, level));
            let reach = yawed(angle * 0.7) * v(0.0, blend(-0.3, -0.18, level), 0.42);
            (turn, frame.aim * reach)
        } else {
            let thrown = 1.0 - smooth(self.since_shot / REFILL_SECONDS);
            let ready = v(-0.06, 0.12, -0.02).lerp(
                v(-0.05, -0.42, 0.12),
                1.0 - cues.spin.max(self.weights.alert),
            );
            let reach = ready.lerp(v(0.12, 0.05, 0.52), thrown);
            (pitched(blend(-0.6, 0.7, thrown)), frame.aim * reach)
        };
        let basis = frame.aim * turn;
        Transform3D::new(basis, shoulder + hand - basis * self.grip.right)
    }

    fn hands(&self, cues: &Cues, frame: &Frame, weapon: &Transform3D) -> [Hand; 2] {
        let weights = self.weights;
        let barrel = weapon.basis * Vector3::BACK;
        let forward = frame.aim * Vector3::BACK;
        let elbow = |side: f32| frame.aim * v(side * 0.75, -1.0, -0.45);
        let at = |place: Vector3, front: Vector3, side: f32| Hand {
            place,
            front,
            elbow: elbow(side),
        };
        let chest = |offset: Vector3| frame.neck + frame.torso * offset;
        let mut right = at(*weapon * self.grip.right, barrel, -1.0);
        let mut left = at(*weapon * self.grip.left, barrel, 1.0);
        let stride = self.gait.swagger(cues.velocity.length(), 0.0).shift * weights.walk;
        let hanging = chest(v(0.36, -0.5, stride.mul_add(0.22, 0.12)));
        if matches!(self.grip.hold, Hold::OneHanded | Hold::Swing | Hold::Throw) {
            left = at(hanging, forward, 1.0);
        }
        if self.style.cart == Cart::Pushed {
            let handle = |side: f32| at(frame.aim * v(side * 0.3, 1.03, -0.06), forward, side);
            // The weapon lies in front of the frame, and not everything on it can be reached.
            let reach = |hand: Hand, side: f32| {
                let missing = self.missing(frame, hand.place, side);
                weights.alert * (1.0 - smooth(missing / 0.08))
            };
            left = handle(1.0).towards(left, reach(left, 1.0));
            right = handle(-1.0).towards(right, reach(right, -1.0));
        }
        // Fists up, one after the other.
        let beat = (self.age * CHEER_HOPS * PI).sin() * 0.16;
        let fist = |side: f32| {
            at(
                chest(v(side * 0.33, side.mul_add(beat, 0.5), 0.06)),
                forward,
                side,
            )
        };
        left = left.towards(fist(1.0), weights.cheer);
        if self.style.cart == Cart::Pushed {
            right = right.towards(fist(-1.0), weights.cheer);
        }
        // A hand on the aching back.
        let ache = at(chest(v(0.13, -0.46, -0.25)), forward, 1.0);
        left = left.towards(
            ache,
            weights.limp * (1.0 - weights.alert) * (1.0 - weights.cheer),
        );
        if self.style.cart == Cart::Pulled {
            let (cart, ..) = self.cart;
            let pole = cart - cues.place + Vector3::UP * 1.1;
            // She lets go of it only to shoot, or to do something useful.
            let holds = (1.0 - weights.alert) * (1.0 - weights.cheer) * (1.0 - weights.limp);
            left = left.towards(at(pole, Vector3::UP, 1.0), holds.max(weights.rush));
        }
        let doing = frame.doing;
        left = left.towards(at(chest(doing.hand), Vector3::UP, 1.0), doing.weight);
        // Hammering, screwing, or whatever they call it.
        let work = |side: f32| {
            let beat = side.mul_add(0.6, self.age * 11.0).sin();
            let place = v(side * 0.12, side.mul_add(beat * 0.1, 0.5), 0.42);
            at(frame.aim * place, forward, side)
        };
        left = left.towards(work(1.0), weights.busy);
        right = right.towards(work(-1.0), weights.busy);
        let (share, throws) = self.tossing();
        let arc = (share * PI).sin() * 0.34;
        let throw = v(0.4, -0.05, -0.34).lerp(v(0.12, 0.02, 0.56), share);
        let throw = at(
            chest(throw + Vector3::UP * arc),
            forward.lerp(Vector3::UP, 0.4),
            1.0,
        );
        left = left.towards(throw, throws);
        // Hanging on to the parachute.
        let strap = at(
            frame.neck + frame.aim * v(0.13, 0.5, 0.05),
            Vector3::UP,
            1.0,
        );
        [left.towards(strap, weights.aloft), right]
    }

    fn feet(&self, cues: &Cues, frame: &Frame) -> [Sole; 2] {
        let (style, weights) = (self.style, self.weights);
        let way = cues.velocity.try_normalized().unwrap_or(Vector3::ZERO);
        let seat = self.seat(cues.aim);
        let hips = Vector3::UP * (frame.hips.origin.y - self.build.hips);
        let rush = yawed(self.rush.x.atan2(self.rush.z));
        let mut index = 0.0;
        let feet = self.gait.feet.iter().zip(SIDES).zip(style.rush.feet);
        let mut soles = feet.map(|((foot, side), rushing)| {
            index += 1.0;
            let up = foot.swing.map_or(0.0, |share| (share * PI).sin());
            let bad = if side > 0.0 { weights.limp } else { 0.0 };
            let height = style.lift * weights.walk.mul_add(0.6, 0.4) * f32::mul_add(bad, -0.7, 1.0);
            let goose = style.goose * weights.walk * up;
            // Heels leave the ground first and arrive first.
            let push = smooth((foot.stood - 0.55) / 0.45) * weights.walk;
            let tip = foot
                .swing
                .map_or(push * 0.75, |share| blend(0.75, -0.4, share) * weights.walk);
            let tip = f32::mul_add(goose, -0.5, tip);
            let lifted = frame.hop.mul_add(
                1.1,
                f32::mul_add(
                    goose,
                    0.17,
                    f32::mul_add(tip.max(0.0).sin(), 0.11, up * height),
                ),
            );
            let ground = foot.place - cues.place + way * (goose * 0.16);
            let walking = Sole {
                place: ground + Vector3::UP * (self.build.ankle + lifted),
                turn: yawed(side.mul_add(style.toes, foot.yaw)) * pitched(tip),
            };
            let out = v(
                f32::mul_add(side, self.build.leg.x, rushing.x * side),
                rushing.y + self.build.ankle,
                rushing.z,
            );
            let flying = Sole {
                place: seat + rush * out,
                turn: rush
                    * pitched(
                        if rushing.z > 0.0 { -0.6 } else { 0.9 }
                            * rushing.y.mul_add(1.5, 0.1).min(1.0),
                    ),
            };
            let kick = f32::mul_add(side, 1.5, self.age * 9.0).sin();
            let below = v(
                side * 0.13,
                kick.mul_add(0.05, -0.52),
                kick.mul_add(0.16, 0.12),
            );
            let dangling = Sole {
                place: seat + hips + Vector3::UP * self.build.hips + frame.aim * below,
                turn: frame.aim * pitched(kick.mul_add(0.3, 0.5)),
            };
            walking
                .towards(flying, weights.rush)
                .towards(dangling, weights.aloft)
        });
        let fallback = Sole {
            place: seat,
            turn: Basis::IDENTITY,
        };
        [
            soles.next().unwrap_or(fallback),
            soles.next().unwrap_or(fallback),
        ]
    }

    fn pose(&self, cues: &Cues) -> Pose {
        let weights = self.weights;
        let frame = self.frame(cues);
        let weapon = self.weapon(cues, &frame);
        let doing = frame.doing;
        let calm = 1.0 - weights.alert;
        // Eyes on the target, whatever the rest of the body does.
        let glance =
            (self.age * 0.7).sin() * (self.age * 0.43).cos() * 0.5 * calm * (1.0 - weights.walk);
        let nod = 0.3f32.mul_add(
            -weights.aloft,
            0.45f32.mul_add(
                -weights.cheer,
                0.2f32.mul_add(
                    weights.limp,
                    0.25f32.mul_add(
                        weights.busy,
                        doing.head.x.mul_add(
                            doing.weight,
                            self.flinch
                                .value
                                .x
                                .mul_add(-0.8, self.style.stoop.mul_add(0.35, 0.12)),
                        ),
                    ),
                ),
            ),
        );
        let head = leaning(frame.lean * 0.3)
            * frame.aim
            * yawed(
                doing
                    .head
                    .y
                    .mul_add(doing.weight, glance * (1.0 - doing.weight)),
            )
            * pitched(nod)
            * rolled(
                doing
                    .head
                    .z
                    .mul_add(doing.weight, self.flinch.value.z * -0.5),
            );
        let (cart, wheels, turns) = self.cart;
        let dangle = self.dangle.value;
        let cart = if self.style.cart == Cart::Pushed {
            let rattle = self.noise.x * 0.012 * weights.walk;
            let turn = yawed(cues.aim) * pitched(weights.rush.mul_add(-0.16, rattle));
            Transform3D::new(turn, Vector3::UP * weights.rush.mul_add(0.03, rattle.abs()))
        } else {
            Transform3D::new(leaning(dangle * 0.45) * yawed(wheels), cart - cues.place)
        };
        Pose {
            hips: frame.hips,
            torso: frame.torso,
            head,
            hat: head.inverse() * leaning(dangle * 0.22) * head,
            hands: self.hands(cues, &frame, &weapon),
            feet: self.feet(cues, &frame),
            knees: yawed(self.gait.yaw) * v(0.0, 0.25, 1.0),
            weapon,
            bag: leaning(dangle.limit_length(Some(1.1))) * yawed(self.gait.yaw),
            cart,
            wheels: (wheels, turns),
        }
    }
}
