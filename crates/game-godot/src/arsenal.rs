//! Everything that weapons send on its way: projectiles, trails, impacts, and puddles.

use std::collections::BTreeMap;

use game_data::Weapon;
use game_sim::{Bullet, Event, Player, Vec2, World};
use godot::prelude::*;

use crate::batch::{Batch, mesh};
use crate::bits::Bits;
use crate::effects::{Effects, Layer, Piece};
use crate::figure::BARREL_HEIGHT;
use crate::looks::{Bit, Look, Motion, look};
use crate::pockets::{self, Pockets};
use crate::space::{ground, random, upright, yaw};

/// Where the shells come out, seen from the end of the barrel: right, up, back.
const EJECTOR: Vector3 = Vector3::new(-0.16, 0.06, -0.95);
/// Bowling balls roll, mines lie.
const ROLLING_HEIGHT: f32 = 0.42;
const LYING_HEIGHT: f32 = 0.14;
const PHONE_SIZE: f32 = 2.4;
/// Bubbles or steam per second from every puddle.
const STEAM: f32 = 5.0;
/// Bolts per second around everyone who is stunned or goes wild.
const NERVES: f32 = 6.0;

pub(crate) struct Arsenal {
    /// One per model.
    projectiles: BTreeMap<String, Batch>,
    /// Phones on their way back to the scammers.
    batted: Batch,
    puddles: Batch,
    /// Needles that stick out of the ground.
    needles: Layer,
    pockets: Pockets,
    bits: Bits,
    age: f32,
}

/// How much of the growth of a projectile is visible, and the largest visible size.
const GROWTH: f32 = 0.4;
const LARGEST: f32 = 1.7;
/// With more projectiles than this, all of them shrink, down to this share.
const CROWD: f32 = 120.0;
const SMALLEST: f32 = 0.4;
/// Larger fireballs would hide the whole street.
const LARGEST_BLAST: f32 = 4.0;
/// Puddles are help, so they must not outshine the warnings of the enemies.
const PUDDLE_TRANSPARENCY: f32 = 0.5;

/// How large something looks compared to its usual size. It grows less than it really does, and
/// even less when the air is full: enemies must stay visible behind hundreds of shots.
fn visible_size(size: f32, crowd: usize) -> f32 {
    let grown = if size > 1.0 {
        (size - 1.0).mul_add(GROWTH, 1.0).min(LARGEST)
    } else {
        size
    };
    let crowd = u16::try_from(crowd).map_or(f32::MAX, f32::from);
    grown * (CROWD / crowd.max(CROWD)).sqrt().max(SMALLEST)
}

/// Whether something that happens this often per second happens in this frame.
fn chance(per_second: f32, seconds: f32) -> bool {
    random(0.0, 1.0) < per_second * seconds
}

fn weapon_of(world: &World, index: usize) -> (&'static Look, Option<&Weapon>) {
    let weapon = world.balance().weapons.get(index);
    (look(weapon.map_or("", |weapon| weapon.id.as_str())), weapon)
}

/// How a projectile lies in the air. `age` runs on, `phase` is different for each one.
fn pose(look: &Look, bullet: &Bullet, place: Vec2, share: f32, age: f32) -> Transform3D {
    let phase = bullet.range_left.mul_add(0.05, age);
    let facing = yaw(bullet.velocity);
    let turned = Basis::from_axis_angle(Vector3::UP, facing);
    let (basis, height) = match look.motion {
        Motion::Straight => (turned, BARREL_HEIGHT),
        Motion::Spin => (
            Basis::from_axis_angle(Vector3::UP, phase * 24.0),
            BARREL_HEIGHT,
        ),
        Motion::Roll => (
            turned * Basis::from_axis_angle(Vector3::RIGHT, bullet.range_left * -2.2),
            ROLLING_HEIGHT,
        ),
        Motion::Tumble => (
            turned * Basis::from_axis_angle(Vector3::BACK, phase * 13.0),
            (share * std::f32::consts::PI)
                .sin()
                .mul_add(0.7, BARREL_HEIGHT),
        ),
        Motion::Flap => {
            let flap = (phase * 26.0).sin();
            (
                turned * Basis::from_axis_angle(Vector3::BACK, flap * 0.7),
                flap.mul_add(-0.12, BARREL_HEIGHT + 0.15),
            )
        }
        Motion::Bite => {
            let open = (phase * 20.0).sin().abs().mul_add(0.75, 0.55);
            (
                turned * Basis::from_scale(Vector3::new(1.0, open, 1.0)),
                BARREL_HEIGHT,
            )
        }
        Motion::Spread => {
            let flicker = (phase * 40.0).sin().mul_add(0.15, 1.0);
            let size = share.mul_add(1.7, 0.45) * flicker;
            let roll = Basis::from_axis_angle(Vector3::BACK, phase * 9.0);
            (
                turned * roll * Basis::from_scale(Vector3::splat(size)),
                share.mul_add(0.4, BARREL_HEIGHT),
            )
        }
    };
    Transform3D::new(
        basis * Basis::from_scale(Vector3::splat(look.size)),
        ground(place, height),
    )
}

/// A mine fizzes, and its light blinks faster at the end.
fn lying(bullet: &Bullet, left: f32, age: f32) -> Transform3D {
    let hurry = if left < 3.0 { 16.0 } else { 6.0 };
    let pulse = age
        .mul_add(hurry, bullet.position.x)
        .sin()
        .mul_add(0.09, 1.45);
    upright(ground(bullet.position, LYING_HEIGHT), age * 0.6, pulse)
}

impl Arsenal {
    pub(crate) fn new(root: &mut Gd<Node3D>, world: &World) -> Option<Self> {
        let mut projectiles = BTreeMap::new();
        for weapon in &world.balance().weapons {
            if !projectiles.contains_key(&weapon.projectile) {
                let batch = Batch::new(root, &mesh(&weapon.projectile)?, 900, false);
                projectiles.insert(weapon.projectile.clone(), batch);
            }
        }
        let mut puddles = Batch::new(root, &mesh("puddle")?, 120, false);
        puddles.set_transparency(PUDDLE_TRANSPARENCY);
        Some(Self {
            projectiles,
            batted: Batch::new(root, &mesh("phone")?, 40, false),
            puddles,
            needles: Layer::new(root, "needle", 80, false)?,
            pockets: Pockets::new(root, world)?,
            bits: Bits::new(root)?,
            age: 0.0,
        })
    }

    /// How much flies around, from 0 to 1.
    pub(crate) fn set_amount(&mut self, share: f32) {
        self.bits.set_amount(share);
    }

    /// Around the feet of the local player, everything is smaller.
    pub(crate) fn set_calm(&mut self, feet: Vec2) {
        self.bits.set_calm(feet);
    }

    /// `muzzle` is the end of the barrel that has just fired.
    pub(crate) fn react(
        &mut self,
        world: &World,
        event: &Event,
        muzzle: Option<Transform3D>,
        effects: &mut Effects,
    ) {
        let place = |player: usize| {
            let player = world.players().get(player);
            player.map_or(Vec2::ZERO, |player| player.position)
        };
        match event {
            Event::Shot { player, weapon, .. } => {
                let shooter = world.players().get(*player);
                // The others hang on the back and do not flash in the hands.
                if let Some(player) = shooter.filter(|shooter| shooter.weapon() == *weapon) {
                    self.fire(player, muzzle);
                }
            }
            Event::Struck {
                weapon,
                position,
                direction,
                critical,
            } => {
                let (look, _) = weapon_of(world, *weapon);
                self.strike(look, *position, *direction, *critical);
            }
            Event::Splash {
                weapon,
                position,
                radius,
            } => self.splash(world, *weapon, *position, *radius, effects),
            Event::Zapped { from, to } => {
                self.bits.zap(*from, *to, BARREL_HEIGHT);
                let end = ground(*to, BARREL_HEIGHT);
                self.bits.pop(Bit::Spark, end, 1.3);
            }
            Event::Stuck {
                weapon,
                position,
                direction,
            } => {
                let (look, weapon) = weapon_of(world, *weapon);
                let seconds = weapon.map_or(0.0, |weapon| weapon.pin_seconds);
                let start = ground(*position, 0.75);
                let mut needle = Piece::new(start, seconds, (look.size, look.size));
                let down = Basis::from_axis_angle(Vector3::RIGHT, 0.5);
                needle.turn = Basis::from_axis_angle(Vector3::UP, yaw(*direction)) * down;
                self.needles.add(needle);
                self.bits.burst(Bit::Spark, start, Vec2::ZERO, 3, 0.8);
            }
            Event::Caught { player } => {
                let hand = ground(place(*player), 1.2);
                self.bits.pop(Bit::Spark, hand, 1.2);
            }
            Event::Batted { position } => {
                let place = ground(*position, 1.1);
                self.bits.pop(Bit::Flash, place, 2.6);
                self.bits.burst(Bit::Spark, place, Vec2::ZERO, 6, 1.1);
            }
            Event::FireSpread { position, radius } => {
                let place = ground(*position, 0.6);
                self.bits
                    .burst(Bit::Ember, place, Vec2::ZERO, 26, radius * 0.4);
            }
            Event::Frenzy { player } => {
                // Bingo! Everything there is goes up in the air.
                let place = ground(place(*player), 1.4);
                for bit in [Bit::Plume, Bit::Note, Bit::Brass, Bit::Tooth] {
                    self.bits.burst(bit, place, Vec2::ZERO, 12, 1.6);
                }
                self.ripple(world, *player, 5.0);
            }
            Event::Refused { player } => {
                self.ripple(world, *player, 9.0);
                effects.dust(ground(place(*player), 0.6), 20, 0.9);
            }
            _ => pockets::react(world, event, &mut self.bits, effects),
        }
    }

    /// Waves in all directions around a player.
    fn ripple(&mut self, world: &World, player: usize, reach: f32) {
        if let Some(player) = world.players().get(player) {
            self.bits.ring(player.position, reach);
        }
    }

    fn fire(&mut self, player: &Player, muzzle: Option<Transform3D>) {
        let weapon = &player.loadout.weapon;
        let look = look(&weapon.id);
        let sides = if player.shoots_back() {
            [Some(player.aim), Some(player.aim * -1.0)]
        } else {
            [Some(player.aim), None]
        };
        for aim in sides.into_iter().flatten() {
            if weapon.arc_degrees <= 0.0 {
                continue;
            }
            let center = ground(player.position, 0.8);
            if look.muzzle == Bit::Swoosh {
                self.bits.sweep(Bit::Swoosh, center, aim, weapon.range);
            } else {
                for share in [0.45, 0.75, 1.0] {
                    self.bits
                        .sweep(Bit::Wave, center, aim, weapon.range * share);
                }
            }
        }
        let Some(muzzle) = muzzle else {
            return;
        };
        if weapon.through_walls {
            // The air stays charged along the way of the seat.
            let step = player.aim * (weapon.range / 6.0);
            let mut from = Vec2::new(muzzle.origin.x, -muzzle.origin.z);
            for _ in 0..6 {
                self.bits.zap(from, from + step, muzzle.origin.y);
                from += step;
            }
        }
        if let Some((bit, count)) = look.spray {
            self.bits
                .burst(bit, muzzle.origin, player.aim * 7.0, count, 0.7);
        }
        if let Some(shell) = look.shell {
            let right = Vec2::new(player.aim.y, -player.aim.x);
            self.bits
                .burst(shell, muzzle * EJECTOR, right * 5.0, 1, 1.5);
        }
    }

    fn strike(&mut self, look: &Look, position: Vec2, direction: Vec2, critical: bool) {
        let place = ground(position, 0.95);
        let (bit, count) = look.impact;
        self.bits.burst(bit, place, direction * 4.0, count, 0.9);
        // Reading glasses: this one hit exactly the right spot.
        if critical {
            self.bits.pop(Bit::Flash, place, 2.3);
            self.bits.burst(Bit::Spark, place, direction * 6.0, 3, 1.3);
        } else {
            self.bits.pop(Bit::Flash, place, 0.8);
        }
    }

    /// Soup splashes, tablets foam, and everything else burns.
    fn splash(
        &mut self,
        world: &World,
        weapon: usize,
        position: Vec2,
        radius: f32,
        effects: &mut Effects,
    ) {
        let (_, weapon) = weapon_of(world, weapon);
        let place = ground(position, 0.3);
        let radius = radius.min(LARGEST_BLAST);
        if weapon.is_some_and(|weapon| weapon.puddle_radius > 0.0) {
            self.bits.pop(Bit::Splash, place, radius * 1.1);
            self.bits
                .burst(Bit::Drop, place, Vec2::ZERO, 12, radius * 0.55);
        } else if weapon.is_some_and(|weapon| weapon.mine_seconds > 0.0) {
            self.bits.pop(Bit::Splash, place, radius * 0.9);
            for _ in 0..7 {
                let shift = Vec2::new(random(-0.6, 0.6), random(-0.6, 0.6)) * radius;
                let foam = ground(position + shift, random(0.2, 1.0));
                self.bits.pop(Bit::Bubbles, foam, radius * 0.55);
            }
        } else {
            effects.blast(position, radius, 0.4);
            self.bits
                .burst(Bit::Ember, place, Vec2::ZERO, 10, radius * 0.4);
        }
    }

    /// `behind` is how many seconds the picture is behind the simulation.
    pub(crate) fn draw(&mut self, world: &World, behind: f32, seconds: f32) {
        self.age += seconds;
        self.fly(world, behind, seconds);
        self.puddles.show(world.puddles().iter().map(|puddle| {
            // It pours out quickly and dries from the edge.
            let grown = ((puddle.seconds - puddle.left) * 7.0).clamp(0.2, 1.0);
            let dry = (puddle.left * 1.5).clamp(0.0, 1.0);
            let size = puddle.radius * grown * dry;
            let flat = Basis::from_scale(Vector3::new(size, 1.0, size));
            let turn = Basis::from_axis_angle(Vector3::UP, puddle.position.x * 7.0);
            Transform3D::new(flat * turn, ground(puddle.position, 0.05))
        }));
        for puddle in world.puddles() {
            if chance(STEAM, seconds) {
                let shift = Vec2::new(random(-0.7, 0.7), random(-0.7, 0.7)) * puddle.radius;
                let place = ground(puddle.position + shift, 0.2);
                self.bits.burst(Bit::Smoke, place, Vec2::ZERO, 1, 0.22);
            }
        }
        self.shiver(world, seconds);
        self.pockets.draw(world, behind, self.age);
        self.needles.update(seconds);
        self.bits.update(seconds);
    }

    fn fly(&mut self, world: &World, behind: f32, seconds: f32) {
        let age = self.age;
        let crowd = world.bullets().len();
        for (projectile, batch) in &mut self.projectiles {
            let shown = world.bullets().iter().filter(|bullet| !bullet.batted);
            let shown = shown.filter_map(|bullet| {
                let (look, weapon) = weapon_of(world, bullet.weapon);
                let weapon = weapon.filter(|weapon| weapon.projectile == *projectile)?;
                if let Some(left) = bullet.resting {
                    return Some(lying(bullet, left, age));
                }
                let place = bullet.position - bullet.velocity * behind;
                let share = 1.0 - (bullet.range_left / weapon.range).clamp(0.0, 1.0);
                let pose = pose(look, bullet, place, share, age);
                // Thick glasses make everything bigger, also the slippers.
                let size = visible_size(bullet.radius / weapon.bullet_radius, crowd);
                // Light from a barrel only becomes thinner, not shorter.
                let long = if look.motion == Motion::Straight {
                    size.max(1.0)
                } else {
                    size
                };
                let basis = pose.basis * Basis::from_scale(Vector3::new(size, size, long));
                Some(Transform3D::new(basis, pose.origin))
            });
            batch.show(shown);
        }
        let batted = world.bullets().iter().filter(|bullet| bullet.batted);
        self.batted.show(batted.map(|bullet| {
            let place = bullet.position - bullet.velocity * behind;
            upright(ground(place, 1.1), age * 25.0, PHONE_SIZE)
        }));
        for bullet in world.bullets() {
            let (look, _) = weapon_of(world, bullet.weapon);
            let trail = if bullet.batted {
                Some((Bit::Spark, 40.0))
            } else {
                look.trail.filter(|_| bullet.resting.is_none())
            };
            if let Some((bit, _)) = trail.filter(|(_, rate)| chance(*rate, seconds)) {
                let place = bullet.position - bullet.velocity * (behind + random(0.0, 0.03));
                let push = bullet.velocity * -0.12;
                self.bits
                    .burst(bit, ground(place, BARREL_HEIGHT), push, 1, 0.8);
            }
        }
    }

    /// Whoever is stunned sees stars, and whoever goes wild gives off sparks.
    fn shiver(&mut self, world: &World, seconds: f32) {
        for enemy in world.enemies().iter().filter(|enemy| enemy.is_stunned()) {
            if chance(NERVES, seconds) {
                let shift = Vec2::new(random(-0.6, 0.6), random(-0.6, 0.6));
                self.bits.zap(
                    enemy.position + shift,
                    enemy.position - shift,
                    random(1.2, 1.9),
                );
            }
        }
        let wild = world.players().iter();
        for player in wild.filter(|player| player.arms.frenzy > 0.0 && player.is_alive()) {
            if chance(NERVES * 5.0, seconds) {
                let place = ground(player.position, 0.6);
                let bit = if chance(0.5, 1.0) {
                    Bit::Note
                } else {
                    Bit::Ember
                };
                self.bits.burst(bit, place, Vec2::ZERO, 1, 1.4);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LARGEST, visible_size};

    #[test]
    fn projectiles_never_hide_everything() {
        assert!((visible_size(1.0, 10) - 1.0).abs() < 1.0e-5);
        assert!(visible_size(2.0, 10) > visible_size(1.0, 10));
        assert!(visible_size(50.0, 10) <= LARGEST);
        assert!(visible_size(50.0, 900) < 1.0);
        assert!(visible_size(1.0, 100_000) > 0.3);
    }
}
