//! Everything that can be hit, and what a hit does to it. Projectiles, swings, lightning, puddles,
//! and gadgets find and hurt their targets only here, and explosions in `blasts`.

use game_data::Balance;

use crate::bullets::contact;
use crate::{Enemy, Town, Vec2};

/// What a hit does.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Force {
    /// The player who gets the credit.
    pub(crate) owner: usize,
    pub(crate) damage: f32,
    pub(crate) knockback: f32,
    /// Speed factor for whoever is hit, and damage per second.
    pub(crate) glue: f32,
    pub(crate) burn: f32,
    /// Seconds without moving or attacking. It also ends an attack that was about to come.
    pub(crate) stun: f32,
    /// Damage factor against those who are slowed or stunned.
    pub(crate) mean: f32,
}

/// Everyone who can be hit. Targets have the IDs of the enemies.
pub(crate) struct Targets<'a> {
    pub(crate) balance: &'a Balance,
    pub(crate) enemies: &'a mut Vec<Enemy>,
}

/// Where something touches a target: the share of the path until then, and the target.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Contact {
    pub(crate) share: f32,
    pub(crate) id: u32,
}

impl Enemy {
    pub fn is_stunned(&self) -> bool {
        self.slowed.0 > 0.0 && self.slowed.1 <= 0.0
    }

    pub const fn is_glued(&self) -> bool {
        self.slowed.0 > 0.0
    }

    /// Glue never makes anyone faster who is stuck even more.
    fn slow(&mut self, seconds: f32, factor: f32) {
        if self.is_glued() && self.slowed.1 < factor {
            return;
        }
        let left = if self.slowed.1 > factor {
            0.0
        } else {
            self.slowed.0
        };
        self.slowed = (left.max(seconds), factor);
    }

    /// Sets it on fire. The hotter fire wins.
    pub(crate) fn ignite(&mut self, seconds: f32, damage: f32) {
        let before = if self.is_burning() {
            self.burning.1
        } else {
            0.0
        };
        self.burning = (seconds, damage.max(before));
    }

    pub(crate) fn stun(&mut self, seconds: f32) {
        self.slow(seconds, 0.0);
        self.attack_delay = self.attack_delay.max(seconds);
        self.interrupt();
    }
}

impl Targets<'_> {
    fn radius(&self, enemy: &Enemy) -> f32 {
        let stats = self.balance.enemies.get(enemy.kind);
        stats.map_or(0.0, |stats| stats.radius * enemy.size)
    }

    fn alive(&self) -> impl Iterator<Item = &Enemy> {
        self.enemies.iter().filter(|enemy| enemy.health > 0.0)
    }

    /// The first one that something of this radius touches on its path, except for `past`.
    pub(crate) fn on_path(
        &self,
        start: Vec2,
        path: Vec2,
        radius: f32,
        past: &[u32],
    ) -> Option<Contact> {
        self.alive()
            .filter_map(|enemy| {
                let reach = self.radius(enemy) + radius;
                let share = contact(start, path, enemy.position, reach)?;
                (!past.contains(&enemy.id)).then_some(Contact {
                    share,
                    id: enemy.id,
                })
            })
            .min_by(|a, b| a.share.total_cmp(&b.share))
    }

    /// The closest one, except for `past`.
    pub(crate) fn closest(&self, point: Vec2, range: f32, past: &[u32]) -> Option<(u32, Vec2)> {
        self.closest_by(range, past, |place| place.distance(point))
    }

    /// The one with the smallest cost below `limit`, except for `past`.
    pub(crate) fn closest_by(
        &self,
        limit: f32,
        past: &[u32],
        cost: impl Fn(Vec2) -> f32,
    ) -> Option<(u32, Vec2)> {
        self.alive()
            .map(|enemy| (cost(enemy.position), enemy))
            .filter(|(cost, enemy)| *cost < limit && !past.contains(&enemy.id))
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, enemy)| (enemy.id, enemy.position))
    }

    /// Everyone who touches this circle.
    pub(crate) fn within(&self, center: Vec2, radius: f32) -> Vec<(u32, Vec2)> {
        self.alive()
            .filter(|enemy| enemy.position.distance(center) < radius + self.radius(enemy))
            .map(|enemy| (enemy.id, enemy.position))
            .collect()
    }

    /// Everyone whose feet are in this circle.
    pub(crate) fn standing_in(&self, center: Vec2, radius: f32) -> Vec<(u32, Vec2)> {
        let flies = |id: u32| {
            let enemy = self.enemies.iter().find(|enemy| enemy.id == id);
            let stats = enemy.and_then(|enemy| self.balance.enemies.get(enemy.kind));
            stats.is_some_and(|stats| stats.flies)
        };
        let mut found = self.within(center, radius);
        found.retain(|(id, _)| !flies(*id));
        found
    }

    pub(crate) fn position(&self, id: u32) -> Option<Vec2> {
        let mut alive = self.alive();
        let enemy = alive.find(|enemy| enemy.id == id);
        enemy.map(|enemy| enemy.position)
    }

    /// Hits one of them from this direction, which is also where the knockback goes. Returns the
    /// share of the damage that armor lets through.
    pub(crate) fn strike(&mut self, id: u32, direction: Vec2, force: &Force) -> f32 {
        let upgrades = &self.balance.upgrades;
        let Some(enemy) = self.enemies.iter_mut().find(|enemy| enemy.id == id) else {
            return 1.0;
        };
        let stats = self.balance.enemies.get(enemy.kind);
        let exposure = stats.map_or(1.0, |stats| enemy.exposure(stats, direction));
        let mean = if enemy.is_glued() { force.mean } else { 1.0 };
        enemy.hurt(force.damage * mean * exposure, Some(force.owner));
        if force.glue < 1.0 {
            enemy.slow(upgrades.slow_seconds, force.glue);
        }
        if force.burn > 0.0 {
            enemy.ignite(upgrades.burn_seconds, force.burn);
        }
        if force.stun > 0.0 {
            enemy.stun(force.stun);
        }
        enemy.velocity += direction * force.knockback;
        exposure
    }

    /// Whether this one is light enough to be carried along by a projectile.
    pub(crate) fn is_light(&self, id: u32) -> bool {
        let mut enemies = self.enemies.iter();
        let enemy = enemies.find(|enemy| enemy.id == id);
        enemy.is_some_and(|enemy| self.radius(enemy) <= self.balance.mechanics.pin_radius)
    }

    /// Puts someone who is carried along at this place.
    pub(crate) fn carry(&mut self, id: u32, place: Vec2, town: &Town) {
        let radius = self.balance.mechanics.pin_radius;
        if let Some(enemy) = self.enemies.iter_mut().find(|enemy| enemy.id == id) {
            enemy.position = town.keep_free(place, radius);
            enemy.velocity = Vec2::ZERO;
        }
    }
}
