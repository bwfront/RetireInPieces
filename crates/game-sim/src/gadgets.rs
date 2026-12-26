//! The second thing in the pocket: it flies, lies there, and then does something.

use game_data::{Drive, Gadget};

use crate::impact::Field;
use crate::targets::Force;
use crate::world::{Event, World};
use crate::{Act, Enemy, Player, Vec2, blasts::Blast};

/// Thickness of a wall, as the radius around its middle line.
const WALL: f32 = 0.5;

/// A gadget that somebody has used.
#[derive(Debug, Clone)]
pub struct Prop {
    /// Index into the gadgets of the balance data.
    pub gadget: usize,
    pub(crate) owner: usize,
    pub position: Vec2,
    /// The direction of the throw. Always has length 1.
    pub direction: Vec2,
    /// Meters it still flies.
    pub flight: f32,
    /// Seconds it still lies there.
    pub left: f32,
}

/// Something that drives straight on and does not brake.
#[derive(Debug, Clone)]
pub struct Vehicle {
    pub(crate) owner: usize,
    /// Index into the gadgets of the balance data.
    pub(crate) gadget: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub(crate) range_left: f32,
    pub(crate) drive: Drive,
    pub(crate) past: Vec<u32>,
}

/// Uses the gadget of a player, if one is left in the pockets.
pub(crate) fn throw(world: &mut World, index: usize) {
    let Some(player) = world.players.get_mut(index) else {
        return;
    };
    let gadget = player.arms.gadget;
    let Some(stats) = world.balance.gadgets.get(gadget) else {
        return;
    };
    if player.arms.stock == 0 {
        return;
    }
    player.arms.stock -= 1;
    world.props.push(Prop {
        gadget,
        owner: index,
        position: player.position,
        direction: player.aim,
        flight: stats.throw_range,
        left: stats.seconds,
    });
    world.events.push(Event::GadgetUsed {
        player: index,
        gadget,
    });
}

impl Prop {
    fn fly(&mut self, stats: &Gadget, world: &World, seconds: f32) {
        let step = (stats.throw_speed * seconds).min(self.flight);
        let next = self.position + self.direction * step;
        self.flight -= step;
        if world.town.is_blocked(next, WALL) {
            self.flight = 0.0;
        } else {
            self.position = next;
        }
        if self.flight <= 0.0 {
            self.flight = 0.0;
        }
    }

    /// The point of the wall that is closest to someone.
    fn nearest(&self, stats: &Gadget, point: Vec2) -> Vec2 {
        let along = Vec2::new(-self.direction.y, self.direction.x);
        let half = stats.wall_length * 0.5;
        let shift = (point - self.position).dot(along).clamp(-half, half);
        self.position + along * shift
    }

    /// What it does in the end.
    fn burst(&self, stats: &Gadget, world: &mut World) {
        let factor = world
            .players
            .get(self.owner)
            .map_or(1.0, |player| player.loadout.blast_factor);
        let radius = stats.radius * factor.sqrt();
        world.events.push(Event::GadgetBurst {
            gadget: self.gadget,
            position: self.position,
            radius,
        });
        if stats.knockback > 0.0 || stats.stun_seconds > 0.0 {
            Field::with(world, |field| {
                for (id, place) in field.targets.within(self.position, radius) {
                    let away = (place - self.position).direction();
                    let force = Force {
                        owner: self.owner,
                        weapon: None,
                        critical: false,
                        damage: 0.0,
                        knockback: stats.knockback,
                        glue: 1.0,
                        burn: 0.0,
                        stun: stats.stun_seconds,
                        mean: 1.0,
                    };
                    let away = away.unwrap_or(self.direction);
                    field.targets.strike(id, away, &force);
                }
            });
        }
        if stats.damage > 0.0 {
            let blast = Blast {
                position: self.position,
                radius,
                damage: stats.damage * factor,
                owner: Some(self.owner),
            };
            blast.hit(&mut world.enemies, &mut world.events);
            claim(&mut world.enemies, self.gadget);
        }
        if stats.heal > 0.0 {
            for player in &mut world.players {
                if player.position.distance(self.position) < radius {
                    player.heal(stats.heal);
                }
            }
        }
        if let Some(drive) = &stats.drive {
            let vehicle = self.call(drive, world);
            world.vehicles.push(vehicle);
        }
    }

    /// The vehicle starts as far back as the street allows.
    fn call(&self, drive: &Drive, world: &World) -> Vehicle {
        let mut start = self.position;
        let mut back = 0.0;
        for _ in 0..u8::MAX {
            if back >= drive.distance {
                break;
            }
            let next = start - self.direction * WALL;
            if world.town.is_blocked(next, drive.radius) {
                break;
            }
            start = next;
            back += WALL;
        }
        Vehicle {
            owner: self.owner,
            gadget: self.gadget,
            position: start,
            velocity: self.direction * drive.speed,
            range_left: back + drive.distance,
            drive: drive.clone(),
            past: Vec::new(),
        }
    }
}

/// Calls the vehicle of a gadget to a place without anybody using one.
pub(crate) fn dispatch(world: &mut World, gadget: usize, position: Vec2, direction: Vec2) {
    let stats = world.balance.gadgets.get(gadget);
    let Some(drive) = stats.and_then(|stats| stats.drive.clone()) else {
        return;
    };
    let call = Prop {
        gadget,
        owner: 0,
        position,
        direction,
        flight: 0.0,
        left: 0.0,
    };
    let vehicle = call.call(&drive, world);
    world.vehicles.push(vehicle);
}

impl Vehicle {
    fn roll(&mut self, field: &mut Field<'_>, seconds: f32) -> bool {
        let path = self.velocity * seconds;
        let force = Force {
            owner: self.owner,
            weapon: None,
            critical: false,
            damage: self.drive.damage,
            knockback: self.drive.knockback,
            glue: 1.0,
            burn: 0.0,
            stun: 0.0,
            mean: 1.0,
        };
        for _ in 0..u8::MAX {
            let hit = field
                .targets
                .on_path(self.position, path, self.drive.radius, &self.past);
            let Some(contact) = hit else {
                break;
            };
            self.past.push(contact.id);
            let place = self.position + path * contact.share;
            // Whoever is hit flies off to the side.
            let side = field.targets.position(contact.id).unwrap_or(place) - place;
            let away = side + path.direction().unwrap_or(Vec2::AHEAD);
            field.events.push(Event::Hit { position: place });
            let away = away.direction().unwrap_or(Vec2::AHEAD);
            field.targets.strike(contact.id, away, &force);
            claim(field.targets.enemies, self.gadget);
        }
        self.position += path;
        self.range_left -= path.length();
        self.range_left > 0.0 && !field.town.is_blocked(self.position, WALL)
    }
}

/// Whoever has just died was killed by this gadget.
fn claim(enemies: &mut [Enemy], gadget: usize) {
    for enemy in enemies.iter_mut().filter(|enemy| enemy.health <= 0.0) {
        enemy.finished_by = enemy.finished_by.or(Some(gadget));
    }
}

/// Before the enemies move: gadgets fly, wait, and go off.
pub(crate) fn step(world: &mut World, seconds: f32) {
    // Whoever is dead already was killed by a weapon in this tick.
    let dead = |enemy: &&Enemy| enemy.health <= 0.0;
    let before: Vec<u32> = world.enemies.iter().filter(dead).map(|e| e.id).collect();
    let mut props = std::mem::take(&mut world.props);
    let gadgets = world.balance.gadgets.clone();
    props.retain_mut(|prop| {
        let Some(stats) = gadgets.get(prop.gadget) else {
            return false;
        };
        if prop.flight > 0.0 {
            prop.fly(stats, world, seconds);
            return true;
        }
        prop.left -= seconds;
        if prop.left <= 0.0 {
            prop.burst(stats, world);
        }
        prop.left > 0.0
    });
    world.props = props;
    let mut vehicles = std::mem::take(&mut world.vehicles);
    Field::with(world, |field| {
        vehicles.retain_mut(|vehicle| vehicle.roll(field, seconds));
    });
    world.vehicles = vehicles;
    for enemy in &mut world.enemies {
        if before.contains(&enemy.id) {
            enemy.finished_by = None;
        }
    }
}

/// After the enemies have moved: some run to a lure instead, and nobody passes a wall.
pub(crate) fn hold_back(world: &mut World, seconds: f32) {
    let World {
        balance,
        town,
        props,
        enemies,
        throws,
        events,
        ..
    } = world;
    let lying = || {
        props
            .iter()
            .filter(|prop| prop.flight <= 0.0)
            .filter_map(|prop| Some((prop, balance.gadgets.get(prop.gadget)?)))
    };
    if props.is_empty() {
        return;
    }
    for enemy in enemies.iter_mut() {
        let Some(stats) = balance.enemies.get(enemy.kind) else {
            continue;
        };
        let lure = lying().find(|(prop, gadget)| {
            // Nobody turns around in the middle of a charge.
            let is_free =
                !enemy.is_stunned() && !enemy.is_dazed() && !matches!(enemy.act, Act::Rush { .. });
            is_free && prop.position.distance(enemy.position) < gadget.lure_radius
        });
        let radius = stats.radius * enemy.size;
        let mut position = enemy.position;
        if let Some((prop, _)) = lure {
            enemy.interrupt();
            let offset = prop.position - enemy.position;
            let wanted = if offset.length() > radius * 2.0 {
                offset.direction().unwrap_or(Vec2::AHEAD) * stats.speed
            } else {
                Vec2::ZERO
            };
            // It keeps its distance to the others, but runs the other way.
            position += (wanted - enemy.velocity) * seconds;
            enemy.velocity = wanted;
            enemy.attack_delay = enemy.attack_delay.max(seconds * 2.0);
        }
        let walls = lying().filter(|(_, gadget)| gadget.wall_length > 0.0 && !stats.flies);
        for (prop, gadget) in walls {
            let nearest = prop.nearest(gadget, position);
            let gap = position - nearest;
            let reach = WALL + radius;
            if gap.length() < reach {
                let away = gap.direction().unwrap_or(prop.direction);
                position = nearest + away * reach;
                // As good as any other wall.
                enemy.crash(stats, events);
            }
        }
        if position != enemy.position {
            enemy.position = if stats.flies {
                town.keep_inside(position, radius)
            } else {
                town.keep_free(position, radius)
            };
        }
    }
    throws.retain(|throw| {
        lying().all(|(prop, gadget)| {
            let nearest = prop.nearest(gadget, throw.position);
            gadget.wall_length <= 0.0 || nearest.distance(throw.position) > WALL + throw.radius
        })
    });
}

/// Seconds until the pockets hold one more, as a share of the whole time.
pub fn gadget_progress(world: &World, player: &Player) -> f32 {
    let gadget = world.balance.gadgets.get(player.arms.gadget);
    let cooldown = gadget.map_or(1.0, |gadget| {
        gadget.cooldown * player.loadout.tricks.gadget_cooldown
    });
    1.0 - (player.arms.recharge / cooldown).clamp(0.0, 1.0)
}
