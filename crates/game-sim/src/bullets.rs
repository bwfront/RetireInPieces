use crate::Vec2;
use crate::blasts::Blast;
use crate::world::{Event, World};

#[derive(Debug, Clone)]
pub struct Bullet {
    pub(crate) owner: usize,
    /// Index into the weapons of the balance data.
    pub weapon: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub(crate) range_left: f32,
    pub(crate) damage: f32,
    pub(crate) knockback: f32,
    /// Enemies it still passes through.
    pub(crate) pierce: u8,
    /// Radius and damage of the blast at every hit.
    pub(crate) blast: Option<(f32, f32)>,
    /// Whether the next hit sets off an extra explosion.
    pub(crate) explosive: bool,
    pub(crate) blast_factor: f32,
    /// Speed factor for whoever is hit, and damage per second.
    pub(crate) glue: f32,
    pub(crate) burn: f32,
    /// The enemy it is just passing through.
    pub(crate) last_hit: Option<u32>,
}

impl Bullet {
    fn explode(&self, position: Vec2) -> Option<Blast> {
        self.blast.map(|(radius, damage)| Blast {
            position,
            radius,
            damage,
            owner: Some(self.owner),
        })
    }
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

/// Bullets fly straight, hit the first enemy on their way, and stop at walls.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let World {
        balance,
        town,
        bullets,
        enemies,
        events,
        ..
    } = world;
    let mut explosions = Vec::new();
    bullets.retain_mut(|bullet| {
        let path = bullet.velocity * seconds;
        let hit = enemies
            .iter_mut()
            .filter(|enemy| enemy.health > 0.0 && bullet.last_hit != Some(enemy.id))
            .filter_map(|enemy| {
                let radius = enemy
                    .size
                    .mul_add(balance.enemies.get(enemy.kind)?.radius, bullet.radius);
                let share = contact(bullet.position, path, enemy.position, radius)?;
                Some((share, enemy))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b));
        if let Some((share, enemy)) = hit {
            let stats = balance.enemies.get(enemy.kind);
            let exposure = stats.map_or(1.0, |stats| enemy.exposure(stats, path));
            enemy.hurt(bullet.damage * exposure, Some(bullet.owner));
            if bullet.glue < 1.0 {
                enemy.slowed = (balance.upgrades.slow_seconds, bullet.glue);
            }
            if bullet.burn > 0.0 {
                enemy.burning = (balance.upgrades.burn_seconds, bullet.burn);
            }
            if let Some(direction) = path.direction() {
                enemy.velocity += direction * bullet.knockback;
            }
            let position = bullet.position + path * share;
            events.push(if exposure < 0.5 {
                Event::ArmorHit { position }
            } else {
                Event::Hit { position }
            });
            if bullet.explosive {
                let upgrades = &balance.upgrades;
                explosions.push(Blast {
                    position,
                    radius: upgrades.explosion_radius * bullet.blast_factor.sqrt(),
                    damage: upgrades.explosion_damage * bullet.blast_factor,
                    owner: Some(bullet.owner),
                });
            }
            explosions.extend(bullet.explode(position));
            if bullet.pierce == 0 {
                return false;
            }
            bullet.pierce -= 1;
            bullet.explosive = false;
            bullet.last_hit = Some(enemy.id);
        }
        bullet.position += path;
        bullet.range_left -= path.length();
        if town.is_blocked(bullet.position, bullet.radius) {
            events.push(Event::Hit {
                position: bullet.position,
            });
            explosions.extend(bullet.explode(bullet.position));
            return false;
        }
        if bullet.range_left <= 0.0 {
            explosions.extend(bullet.explode(bullet.position));
        }
        bullet.range_left > 0.0
    });
    for blast in explosions {
        blast.hit(enemies, events);
    }
}
