//! Where something will hit in a moment. The presentation marks these places on the ground, and
//! everyone who can read keeps away from them.

use game_data::Attack;

use crate::Vec2;
use crate::attacks::Act;
use crate::world::World;

/// Everything closer than `radius` to the line between the two points gets hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Warning {
    pub from: Vec2,
    pub to: Vec2,
    pub radius: f32,
    /// From 0 (just announced) to 1 (now).
    pub share: f32,
}

impl Warning {
    /// The closest point on the line.
    pub fn closest(&self, point: Vec2) -> Vec2 {
        let path = self.to - self.from;
        let length = path.dot(path);
        let share = if length > 0.0 {
            ((point - self.from).dot(path) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.from + path * share
    }
}

impl World {
    pub fn warnings(&self) -> Vec<Warning> {
        let charges = self.enemies.iter().filter_map(|enemy| {
            let stats = self.balance.enemies.get(enemy.kind)?;
            let Attack::Charge { speed, seconds, .. } = stats.attack else {
                return None;
            };
            let (direction, seconds, share) = match enemy.act {
                Act::WindUp { aim, .. } => {
                    let direction = (aim - enemy.position).direction()?;
                    (direction, seconds, enemy.windup(stats)?)
                }
                Act::Rush {
                    left, direction, ..
                } => (direction, left.max(0.0), 1.0),
                _ => return None,
            };
            Some(Warning {
                from: enemy.position,
                to: enemy.position + direction * (speed * seconds),
                radius: stats.radius * enemy.size,
                share,
            })
        });
        let blasts = self.parcels.iter().filter_map(|parcel| {
            Some(Warning {
                from: parcel.position,
                to: parcel.position,
                radius: parcel.radius,
                share: parcel.share()?,
            })
        });
        charges.chain(blasts).collect()
    }
}
