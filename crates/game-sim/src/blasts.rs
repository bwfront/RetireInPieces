use crate::world::{Event, World};
use crate::{Enemy, Vec2, players};

/// An explosion.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Blast {
    pub(crate) position: Vec2,
    pub(crate) radius: f32,
    pub(crate) damage: f32,
    /// The player who gets the credit.
    pub(crate) owner: Option<usize>,
}

impl Blast {
    /// Damages enemies. Pensioners are safe from what they set off themselves.
    pub(crate) fn hit(&self, enemies: &mut [Enemy], events: &mut Vec<Event>) {
        events.push(Event::Blast {
            position: self.position,
            radius: self.radius,
        });
        self.hurt(enemies);
    }

    /// Damages enemies without a fireball.
    pub(crate) fn hurt(&self, enemies: &mut [Enemy]) {
        for enemy in enemies.iter_mut() {
            if enemy.position.distance(self.position) < self.radius {
                enemy.hurt(self.damage, self.owner);
            }
        }
    }

    /// Damages everyone, pensioners by this share.
    pub(crate) fn hit_all(&self, world: &mut World, share: f32) {
        self.hit(&mut world.enemies, &mut world.events);
        for (index, player) in world.players.iter_mut().enumerate() {
            if player.position.distance(self.position) < self.radius {
                players::hurt(player, index, self.damage * share, &mut world.events);
            }
        }
    }
}
