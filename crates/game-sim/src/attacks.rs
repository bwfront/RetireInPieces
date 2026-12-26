//! Attacks that announce themselves: enemies stop, take aim, and only then rush ahead, throw
//! something, or send a parcel.

use game_data::{Attack, Enemy as Stats};

use crate::enemies::{Scene, scatter};
use crate::horde::Rank;
use crate::loadout::factor;
use crate::parcels::Parcel;
use crate::world::Event;
use crate::{Enemy, Player, Throw, Vec2, players};

/// What an enemy is busy with.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Act {
    /// Walks, and looks for a chance.
    #[default]
    Free,
    /// Everybody can see what comes next. `aim` is where it is meant to hit.
    WindUp { left: f32, aim: Vec2 },
    /// Rushes ahead and cannot turn.
    Rush {
        left: f32,
        direction: Vec2,
        /// Already hit someone.
        struck: bool,
    },
    /// Sees stars after hitting a wall.
    Dazed { left: f32 },
}

impl Enemy {
    pub const fn is_dazed(&self) -> bool {
        matches!(self.act, Act::Dazed { .. })
    }

    /// How far the preparation of the attack is, from 0 to 1, or `None` when nothing is coming.
    pub fn windup(&self, stats: &Stats) -> Option<f32> {
        match self.act {
            Act::WindUp { left, .. } => Some((1.0 - left / stats.attack.windup()).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// Goes on with what it has begun. Returns the wanted velocity, or `None` when it is free.
    pub(crate) fn carry_on(
        &mut self,
        stats: &Stats,
        target: Option<(usize, &mut Player)>,
        scene: &mut Scene<'_>,
        seconds: f32,
    ) -> Option<Vec2> {
        match &mut self.act {
            Act::Free => None,
            Act::Dazed { left } => {
                *left -= seconds;
                if *left <= 0.0 {
                    self.act = Act::Free;
                }
                Some(Vec2::ZERO)
            }
            Act::WindUp { left, aim } => {
                *left -= seconds;
                // The aim follows the pensioner at first, and then it is too late to change it.
                if let Some((_, player)) = &target
                    && *left > stats.attack.windup() * 0.5
                {
                    *aim = lead(&stats.attack, player);
                }
                if *left <= 0.0 {
                    let aim = *aim;
                    self.act = Act::Free;
                    self.release(stats, aim, scene);
                }
                Some(Vec2::ZERO)
            }
            Act::Rush {
                left,
                direction,
                struck,
            } => {
                *left -= seconds;
                let (over, direction) = (*left <= 0.0, *direction);
                if let Attack::Charge {
                    damage,
                    speed,
                    push,
                    ..
                } = stats.attack
                {
                    let reach = self.size.mul_add(stats.radius, scene.player_radius);
                    if let Some((index, player)) = target
                        && !*struck
                        && player.position.distance(self.position) < reach
                    {
                        *struck = true;
                        player.velocity += direction * push;
                        players::hurt(player, index, damage * self.strength, scene.events);
                    }
                    self.velocity = direction * speed;
                }
                if over {
                    self.act = Act::Free;
                }
                Some(self.velocity)
            }
        }
    }

    /// Whoever cannot move does not attack either.
    pub(crate) const fn interrupt(&mut self) {
        if self.is_attacking() {
            self.act = Act::Free;
        }
    }

    pub(crate) const fn is_attacking(&self) -> bool {
        matches!(self.act, Act::WindUp { .. } | Act::Rush { .. })
    }

    /// Starts to take aim, unless too many others do. Giants never wait.
    pub(crate) fn wind_up(&mut self, stats: &Stats, player: &Player, scene: &mut Scene<'_>) {
        if scene.attacks_left == 0 && self.rank == Rank::Common {
            // Everyone asks again at another moment, so it is not always the same few.
            self.attack_delay = stats.attack.windup() * (1.0 + scatter(self.id));
            return;
        }
        scene.attacks_left = scene.attacks_left.saturating_sub(1);
        self.act = Act::WindUp {
            left: stats.attack.windup(),
            aim: lead(&stats.attack, player),
        };
        scene.events.push(Event::WindUp {
            kind: self.kind,
            position: self.position,
        });
    }

    fn release(&mut self, stats: &Stats, aim: Vec2, scene: &mut Scene<'_>) {
        let direction = (aim - self.position).direction().unwrap_or(self.facing);
        match stats.attack {
            Attack::Throw {
                damage,
                cooldown,
                range,
                speed,
                radius,
                ..
            } => {
                self.attack_delay = cooldown;
                scene.throws.push(Throw {
                    position: self.position,
                    velocity: direction * speed,
                    radius,
                    range_left: range * 2.0,
                    damage: damage * self.strength,
                });
                scene.events.push(Event::Thrown {
                    position: self.position,
                });
            }
            Attack::Charge {
                cooldown, seconds, ..
            } => {
                self.attack_delay = cooldown;
                self.act = Act::Rush {
                    left: seconds,
                    direction,
                    struck: false,
                };
            }
            Attack::Lob {
                damage,
                cooldown,
                flight,
                radius,
                lies_seconds,
                fuse_seconds,
                ..
            } => {
                self.attack_delay = cooldown;
                scene.parcels.push(Parcel::sent(
                    self,
                    scene.town.keep_free(aim, scene.player_radius),
                    (damage * self.strength, radius),
                    (flight, lies_seconds, fuse_seconds),
                ));
                scene.events.push(Event::Thrown {
                    position: self.position,
                });
            }
            Attack::Ram { .. } | Attack::Blow { .. } | Attack::Support { .. } => {}
        }
    }

    /// Hits a wall while rushing.
    pub(crate) fn crash(&mut self, stats: &Stats, events: &mut Vec<Event>) {
        if let (Act::Rush { .. }, Attack::Charge { dazed_seconds, .. }) = (self.act, &stats.attack)
        {
            self.act = Act::Dazed {
                left: *dazed_seconds,
            };
            self.velocity = Vec2::ZERO;
            events.push(Event::Crashed {
                kind: self.kind,
                position: self.position,
            });
        }
    }

    /// The share of the damage of a shot that gets through, depending on where it comes from.
    pub(crate) fn exposure(&self, stats: &Stats, shot: Vec2) -> f32 {
        let dazed = match stats.attack {
            Attack::Charge { dazed_percent, .. } if self.is_dazed() => factor(dazed_percent),
            _ => 1.0,
        };
        let Some(armor) = stats.armor.filter(|_| !self.is_dazed()) else {
            return dazed;
        };
        let against = shot.direction().map_or(0.0, |shot| -shot.dot(self.facing));
        let edge = (armor.arc_degrees * 0.5).to_radians().cos();
        if against > edge {
            1.0 - armor.percent / 100.0 // not-balance: percent
        } else {
            1.0
        }
    }
}

/// Where to aim. What takes a moment to arrive is sent to where the pensioner is going.
fn lead(attack: &Attack, player: &Player) -> Vec2 {
    let ahead = match attack {
        Attack::Lob { flight, .. } => flight * 0.5,
        _ => 0.0,
    };
    player.position + player.velocity * ahead
}

#[cfg(test)]
mod tests;
