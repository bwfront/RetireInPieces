//! Things that explode at a marked place: parcels, flat-packed furniture, and swollen batteries.

use game_data::{Attack, Balance, Elite};

use crate::blasts::Blast;
use crate::bullets::contact;
use crate::world::{Event, World};
use crate::{Enemy, Vec2};

/// What a parcel is up to, and for how many more seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Delivery {
    InTheAir(f32),
    /// You were not at home.
    Waiting(f32),
    /// Beeps.
    Fuse(f32),
}

#[derive(Debug, Clone)]
pub struct Parcel {
    /// The kind of enemy that sent it, or `None` when nobody did.
    pub sender: Option<usize>,
    /// Where it was sent from.
    pub from: Vec2,
    pub position: Vec2,
    /// Of the explosion.
    pub radius: f32,
    pub stage: Delivery,
    /// Seconds in the air, waiting, and beeping.
    times: (f32, f32, f32),
    damage: f32,
    /// Who shot it.
    hit_by: Option<usize>,
}

impl Parcel {
    pub(crate) const fn sent(
        sender: &Enemy,
        position: Vec2,
        (damage, radius): (f32, f32),
        times: (f32, f32, f32),
    ) -> Self {
        Self {
            sender: Some(sender.kind),
            from: sender.position,
            position,
            radius,
            stage: Delivery::InTheAir(times.0),
            times,
            damage,
            hit_by: None,
        }
    }

    /// Something that explodes here in a moment.
    pub(crate) const fn fused(
        position: Vec2,
        (damage, radius): (f32, f32),
        fuse: f32,
        by: Option<usize>,
    ) -> Self {
        Self {
            sender: None,
            from: position,
            position,
            radius,
            stage: Delivery::Fuse(fuse),
            times: (0.0, 0.0, fuse),
            damage,
            hit_by: by,
        }
    }

    /// What a dead elite leaves behind.
    pub(crate) const fn left_by(elite: &Elite, position: Vec2, by: Option<usize>) -> Self {
        let blast = (elite.blast_damage, elite.blast_radius);
        Self::fused(position, blast, elite.blast_seconds, by)
    }

    /// How soon it explodes, from 0 to 1. Nothing for one that waits.
    pub fn share(&self) -> Option<f32> {
        let (flight, waits, fuse) = self.times;
        let done = |left: f32, all: f32| (1.0 - left / all).clamp(0.0, 1.0);
        match self.stage {
            Delivery::InTheAir(left) => (waits <= 0.0).then(|| done(left, flight)),
            Delivery::Waiting(_) => None,
            Delivery::Fuse(left) => Some(done(left, fuse)),
        }
    }

    /// How far it has flown, from 0 to 1.
    pub fn flown(&self) -> f32 {
        match self.stage {
            Delivery::InTheAir(left) => (1.0 - left / self.times.0).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// Whether someone at this distance sets it off.
    fn notices(&self, distance: f32) -> bool {
        distance < self.radius * 0.5
    }

    /// Returns whether it explodes now.
    fn wait(&mut self, seconds: f32, events: &mut Vec<Event>) -> bool {
        let (_, waits, fuse) = self.times;
        match &mut self.stage {
            Delivery::InTheAir(left) => {
                *left -= seconds;
                if *left > 0.0 {
                    return false;
                }
                self.stage = Delivery::Waiting(waits);
                if waits > 0.0 {
                    events.push(Event::ParcelLanded {
                        position: self.position,
                    });
                }
                waits <= 0.0
            }
            Delivery::Waiting(left) => {
                *left -= seconds;
                if *left <= 0.0 {
                    self.stage = Delivery::Fuse(fuse);
                    events.push(Event::ParcelBeeped {
                        position: self.position,
                    });
                }
                false
            }
            Delivery::Fuse(left) => {
                *left -= seconds;
                *left <= 0.0
            }
        }
    }
}

/// What a parcel of this enemy looks like.
pub fn cargo(balance: &Balance, sender: usize) -> Option<&str> {
    match &balance.enemies.get(sender)?.attack {
        Attack::Lob { cargo, .. } => Some(cargo),
        _ => None,
    }
}

/// Parcels land, wait for someone, beep, and explode. A shot sets them off right away, and then
/// they only hurt whoever stands next to them.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let World {
        parcels,
        players,
        bullets,
        events,
        ..
    } = world;
    let mut due = Vec::new();
    parcels.retain_mut(|parcel| {
        if let Delivery::Waiting(_) = parcel.stage {
            let position = parcel.position;
            let near = players.iter().any(|player| {
                player.is_alive() && parcel.notices(player.position.distance(position))
            });
            let shot = bullets.iter_mut().find(|bullet| {
                let path = bullet.velocity * seconds;
                let reach = bullet.radius + 0.5;
                contact(bullet.position - path, path, position, reach).is_some()
            });
            if let Some(bullet) = shot {
                bullet.range_left = 0.0;
                parcel.hit_by = Some(bullet.punch.force.owner);
                due.push(parcel.clone());
                return false;
            }
            if near {
                parcel.stage = Delivery::Fuse(parcel.times.2);
                events.push(Event::ParcelBeeped { position });
            }
        }
        let explodes = parcel.wait(seconds, events);
        if explodes {
            due.push(parcel.clone());
        }
        !explodes
    });
    // Pensioners get the damage from the data, and enemies feel it as strongly as any other blast.
    let share = world.balance.rules.blast_on_pensioners_percent / 100.0; // not-balance: percent
    for parcel in due {
        let blast = Blast {
            position: parcel.position,
            radius: parcel.radius,
            damage: parcel.damage / share,
            owner: parcel.hit_by,
        };
        blast.hit_all(world, share);
        // Other parcels nearby take it personally.
        for other in &mut world.parcels {
            let near = other.position.distance(parcel.position) < parcel.radius;
            if near && matches!(other.stage, Delivery::Waiting(_)) {
                other.stage = Delivery::Fuse(other.times.2 * 0.5);
            }
        }
    }
}
