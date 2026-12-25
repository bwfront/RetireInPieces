use game_data::{Balance, Weapon};

use crate::blasts::Blast;
use crate::impact::Field;
use crate::targets::{Contact, Force};
use crate::world::{Event, World};
use crate::{Town, Vec2, puddles};

/// What a projectile or a swing does to everyone it hits.
#[derive(Debug, Clone)]
pub(crate) struct Punch {
    pub(crate) force: Force,
    /// Index into the weapons of the balance data.
    pub(crate) weapon: usize,
    pub(crate) critical: bool,
    /// Radius and damage of the blast at every hit.
    pub(crate) blast: Option<(f32, f32)>,
    /// Whether the next hit sets off an extra explosion.
    pub(crate) explosive: bool,
    pub(crate) blast_factor: f32,
    /// Enemies the lightning of a hit jumps to.
    pub(crate) chain: u8,
    /// Projectiles that come out of the first hit.
    pub(crate) split: u8,
    /// Where it came from, and the damage factor for everyone close to that place.
    pub(crate) origin: Vec2,
    pub(crate) close: f32,
}

#[derive(Debug, Clone)]
pub struct Bullet {
    pub(crate) punch: Punch,
    /// Index into the weapons of the balance data.
    pub weapon: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    /// Meters it still flies.
    pub range_left: f32,
    /// Enemies it still passes through.
    pub(crate) pierce: u8,
    /// How often it still jumps on.
    pub(crate) bounces: u8,
    /// Radians per second towards enemies.
    pub(crate) homing: f32,
    /// On its way back to the owner.
    pub returning: bool,
    /// Something an enemy threw, on its way back to them.
    pub batted: bool,
    /// Seconds a mine still lies here.
    pub resting: Option<f32>,
    /// Enemies it has already hit on this way.
    pub(crate) past: Vec<u32>,
    /// Enemies it carries along.
    pub(crate) carried: Vec<u32>,
}

/// How far along `path` (0 to 1) a moving point comes within `reach` of `center`.
pub(crate) fn contact(start: Vec2, path: Vec2, center: Vec2, reach: f32) -> Option<f32> {
    let length = path.dot(path);
    let share = if length > 0.0 {
        ((center - start).dot(path) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((start + path * share).distance(center) < reach).then_some(share)
}

/// What a projectile does after something happened to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    FliesOn,
    /// It flies on in another direction, from the next tick on.
    Turns,
    Ends,
}

impl Bullet {
    pub(crate) fn new(weapon: &Weapon, punch: Punch, position: Vec2, direction: Vec2) -> Self {
        Self {
            weapon: punch.weapon,
            punch,
            position,
            velocity: direction * weapon.bullet_speed,
            radius: weapon.bullet_radius,
            range_left: weapon.range,
            pierce: weapon.pierce,
            bounces: weapon.bounces,
            homing: weapon.homing_degrees.to_radians(),
            returning: false,
            batted: false,
            resting: None,
            past: Vec::new(),
            carried: Vec::new(),
        }
    }

    fn explode(&self, field: &mut Field<'_>) {
        if let Some((radius, damage)) = self.punch.blast {
            let blast = Blast {
                position: self.position,
                radius,
                damage,
                owner: Some(self.punch.force.owner),
            };
            field.splashes.push((self.weapon, blast));
        }
    }

    /// Turns towards an enemy, or back to the owner.
    fn steer(&mut self, field: &Field<'_>, seconds: f32) {
        let speed = self.velocity.length();
        let direction = self.velocity.direction().unwrap_or(Vec2::AHEAD);
        if self.returning {
            let home = field.owner(self.punch.force.owner);
            let home = home.and_then(|home| (home - self.position).direction());
            self.velocity = home.unwrap_or(direction) * speed;
            return;
        }
        if self.homing <= 0.0 {
            return;
        }
        let range = field.balance.mechanics.homing_range;
        // Someone ahead is closer than someone behind.
        let near = (self.position, range * 2.0);
        let target = field.targets.closest_by(near, range, &self.past, |place| {
            let offset = place - self.position;
            direction.dot(offset).mul_add(-0.5, offset.length())
        });
        let Some(wanted) = target.and_then(|(_, place)| (place - self.position).direction()) else {
            return;
        };
        let side = direction.x.mul_add(wanted.y, -(direction.y * wanted.x));
        let angle = side.atan2(direction.dot(wanted));
        let most = self.homing * seconds;
        self.velocity = direction.rotated(angle.clamp(-most, most)) * speed;
    }

    /// Hits an enemy and decides what is next.
    fn hit(&mut self, field: &mut Field<'_>, contact: Contact, path: Vec2) -> Fate {
        let place = self.position + path * contact.share;
        let direction = path.direction().unwrap_or(Vec2::AHEAD);
        let first = self.past.is_empty() && !self.returning;
        self.past.push(contact.id);
        field.land(&self.punch, contact.id, place, direction);
        self.punch.explosive = false;
        if first && self.punch.split > 0 {
            field.split(self, contact.id, place, direction);
        }
        let weapon = field.balance.weapons.get(self.weapon);
        let carries = weapon.is_some_and(|weapon| weapon.pin_seconds > 0.0);
        if carries && field.targets.is_light(contact.id) {
            self.carried.push(contact.id);
        }
        if self.returning {
            return Fate::FliesOn;
        }
        if self.pierce > 0 {
            self.pierce -= 1;
            return Fate::FliesOn;
        }
        self.position = place;
        if self.bounce(field, contact.id) {
            return Fate::Turns;
        }
        if weapon.is_some_and(|weapon| weapon.returns) && self.land(field, false) {
            return Fate::Turns;
        }
        self.settle(field, false);
        Fate::Ends
    }

    /// Jumps on to the closest enemy that can be reached.
    fn bounce(&mut self, field: &Field<'_>, from: u32) -> bool {
        if self.bounces == 0 {
            return false;
        }
        let mechanics = &field.balance.mechanics;
        let find = |past: &[u32]| {
            let cost = |place: Vec2| {
                if field.town.is_clear(self.position, place, self.radius * 0.5) {
                    place.distance(self.position)
                } else {
                    f32::MAX
                }
            };
            let targets = &field.targets;
            let range = mechanics.bounce_range;
            targets.closest_by((self.position, range), range, past, cost)
        };
        // New victims first, but between two of them it goes back and forth.
        let fresh = find(&self.past);
        let is_fresh = fresh.is_some();
        let next = fresh.or_else(|| find(&[from]));
        let Some((_, place)) = next else {
            return false;
        };
        let direction = (place - self.position).direction().unwrap_or(Vec2::AHEAD);
        self.bounces -= 1;
        self.velocity = direction * self.velocity.length();
        self.range_left = self.range_left.max(mechanics.bounce_range * 2.0);
        self.punch.force.damage *= mechanics.bounce_percent / 100.0; // not-balance: percent
        if !is_fresh {
            self.past = vec![from];
        }
        true
    }

    /// Comes off a wall like a billiard ball.
    fn rebound(&mut self, town: &Town, seconds: f32) {
        let flipped = [
            Vec2::new(-self.velocity.x, self.velocity.y),
            Vec2::new(self.velocity.x, -self.velocity.y),
        ];
        let free = |velocity: &Vec2| {
            !town.is_blocked(self.position + *velocity * (seconds * 2.0), self.radius)
        };
        self.velocity = flipped
            .into_iter()
            .find(free)
            .unwrap_or(self.velocity * -1.0);
        self.bounces -= 1;
        self.past.clear();
    }

    /// The end of the flight, on a wall or on the ground.
    fn settle(&mut self, field: &mut Field<'_>, wall: bool) {
        self.explode(field);
        let Some(weapon) = field.balance.weapons.get(self.weapon) else {
            return;
        };
        if weapon.puddle_radius > 0.0 {
            // The puddle is as big as the upgrades of the owner make it.
            let own = field.weapon_of(self.punch.force.owner).unwrap_or(weapon);
            let force = Force {
                damage: own.puddle_damage,
                knockback: 0.0,
                ..self.punch.force
            };
            let puddle = puddles::Puddle::new(self.position, own.puddle_radius, force)
                .lasting(weapon.puddle_seconds);
            field.puddles.push(puddle);
        }
        for id in std::mem::take(&mut self.carried) {
            let share = field.balance.mechanics.pin_wall_percent / 100.0; // not-balance: percent
            let force = Force {
                damage: if wall {
                    self.punch.force.damage * share
                } else {
                    0.0
                },
                knockback: 0.0,
                stun: weapon.pin_seconds,
                ..self.punch.force
            };
            field.targets.strike(id, Vec2::ZERO, &force);
        }
        if weapon.pin_seconds > 0.0 {
            field.events.push(Event::Stuck {
                weapon: self.weapon,
                position: self.position,
                direction: self.velocity.direction().unwrap_or(Vec2::AHEAD),
            });
        }
    }

    /// The flight is over, unless it lies down as a mine or comes back. Says whether it stays.
    fn land(&mut self, field: &mut Field<'_>, wall: bool) -> bool {
        let Some(weapon) = field.balance.weapons.get(self.weapon) else {
            return false;
        };
        if weapon.returns && !self.returning && field.owner(self.punch.force.owner).is_some() {
            self.returning = true;
            self.past.clear();
            // Long enough for every way back.
            self.range_left = weapon.range * 2.0;
            self.pierce = weapon.pierce;
            return true;
        }
        if weapon.mine_seconds > 0.0 {
            self.velocity = Vec2::ZERO;
            self.resting = Some(weapon.mine_seconds);
            self.past.clear();
            return true;
        }
        self.settle(field, wall);
        false
    }

    /// A mine waits. Whatever would let it pierce or bounce lets it go off again.
    fn lie(&mut self, field: &mut Field<'_>, left: f32, seconds: f32) -> bool {
        let trigger = field.balance.mechanics.mine_trigger;
        let steps = field.targets.closest(self.position, trigger, &[]);
        if steps.is_none() && left > seconds {
            self.resting = Some(left - seconds);
            return true;
        }
        self.explode(field);
        if let Some((id, place)) = steps {
            let direction = (place - self.position).direction().unwrap_or(Vec2::AHEAD);
            field.land(&self.punch, id, place, direction);
            if self.punch.split > 0 {
                field.split(self, id, place, direction);
            }
            self.punch.split = 0;
        }
        let again = self.pierce > 0 || self.bounces > 0;
        if self.pierce > 0 {
            self.pierce -= 1;
        } else {
            self.bounces = self.bounces.saturating_sub(1);
        }
        // A moment to foam up again.
        self.resting = Some((left - 1.0).max(seconds));
        again && steps.is_some() && left > 1.0
    }

    /// One tick. Says whether it still exists.
    fn fly(&mut self, field: &mut Field<'_>, seconds: f32) -> bool {
        if let Some(left) = self.resting {
            return self.lie(field, left, seconds);
        }
        self.steer(field, seconds);
        let path = self.velocity * seconds;
        for _ in 0..=self.pierce {
            let hit = field
                .targets
                .on_path(self.position, path, self.radius, &self.past);
            let Some(contact) = hit else {
                break;
            };
            match self.hit(field, contact, path) {
                Fate::FliesOn => {}
                Fate::Turns => return true,
                Fate::Ends => return false,
            }
        }
        let before = self.position;
        self.position += path;
        self.range_left -= path.length();
        for (id, place) in self.carried.iter().zip(1_u8..) {
            let behind = path.direction().unwrap_or(Vec2::AHEAD) * (f32::from(place) * 0.5);
            field.targets.carry(*id, self.position - behind, field.town);
        }
        if self.returning {
            return self.come_home(field);
        }
        let weapon = field.balance.weapons.get(self.weapon);
        let ghost = weapon.is_some_and(|weapon| weapon.through_walls);
        if !ghost && field.town.is_blocked(self.position, self.radius) {
            field.events.push(Event::Hit {
                position: self.position,
            });
            self.position = before;
            if self.bounces > 0 && self.carried.is_empty() {
                self.rebound(field.town, seconds);
                return true;
            }
            return self.land(field, true);
        }
        self.range_left > 0.0 || self.land(field, false)
    }

    /// Flies over everything until the owner catches it.
    fn come_home(&self, field: &mut Field<'_>) -> bool {
        let owner = self.punch.force.owner;
        let Some(home) = field.owner(owner) else {
            return false;
        };
        if home.distance(self.position) < field.balance.mechanics.catch_radius {
            field.caught.push(owner);
            return false;
        }
        true
    }
}

/// Projectiles fly, hit enemies on their way, and stop at walls.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let mut bullets = std::mem::take(&mut world.bullets);
    Field::with(world, |field| {
        bullets.retain_mut(|bullet| bullet.fly(field, seconds));
        bullets.append(&mut field.shards);
    });
    bullets.append(&mut world.bullets);
    world.bullets = bullets;
}

/// A smaller copy that comes out of a hit enemy.
pub(crate) fn shard(balance: &Balance, bullet: &Bullet, from: u32, direction: Vec2) -> Bullet {
    let mechanics = &balance.mechanics;
    let share = mechanics.split_percent / 100.0; // not-balance: percent
    let speed = balance
        .weapons
        .get(bullet.weapon)
        .map_or(0.0, |weapon| weapon.bullet_speed);
    let punch = &bullet.punch;
    Bullet {
        punch: Punch {
            force: Force {
                damage: punch.force.damage * share,
                ..punch.force
            },
            blast: punch
                .blast
                .map(|(radius, damage)| (radius * share.sqrt(), damage * share)),
            split: 0,
            explosive: false,
            ..punch.clone()
        },
        velocity: direction * speed,
        range_left: mechanics.split_range,
        resting: None,
        returning: false,
        past: vec![from],
        carried: Vec::new(),
        ..bullet.clone()
    }
}
