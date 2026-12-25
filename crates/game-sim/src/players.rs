use game_data::Balance;

use crate::math::Rng;
use crate::world::{Event, MAX_PLAYERS, World};
use crate::{Bullet, Loadout, Town, Urn, Vec2, blasts};

/// What one player wants to do in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Input {
    pub movement: Vec2,
    /// Where to aim. Without a direction, the pensioner looks where they walk.
    pub aim: Vec2,
    pub fire: bool,
    pub dash: bool,
    /// Held while planting, opening, or calling.
    pub interact: bool,
}

impl Input {
    /// Inputs may come from other computers, so nothing in them is trusted.
    fn sanitized(self) -> Self {
        let usable = |v: Vec2| {
            if v.length().is_finite() {
                v
            } else {
                Vec2::ZERO
            }
        };
        Self {
            movement: usable(self.movement).limited(1.0),
            aim: usable(self.aim),
            ..self
        }
    }
}

/// Whether someone is in the fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Life {
    Alive,
    /// The next pensioner arrives in this many seconds.
    Waiting(f32),
    /// Nobody is left for this player.
    Out,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub position: Vec2,
    pub velocity: Vec2,
    /// Always has length 1.
    pub aim: Vec2,
    pub health: f32,
    pub life: Life,
    /// How many pensioners this player has used up so far.
    pub generation: u32,
    /// Indexes into the upgrades of the balance data. Lost at death until the urn is found.
    pub upgrades: Vec<usize>,
    /// Follows from the weapon and the upgrades.
    pub loadout: Loadout,
    /// Index into the weapons of the balance data. The heirs keep it.
    pub weapon: usize,
    /// From 0 (still) to 1 (fires).
    pub spin: f32,
    pub firing: bool,
    pub interacting: bool,
    /// The button went down in this tick.
    pub(crate) pressed: bool,
    pub protection: f32,
    pub dash_left: f32,
    pub dash_cooldown: f32,
    dash_direction: Vec2,
    shot_delay: f32,
    /// Leaf blowers push people around. Lasts one tick.
    pub(crate) wind: Vec2,
}

impl Player {
    pub(crate) fn new(balance: &Balance, weapon: usize, position: Vec2) -> Option<Self> {
        let loadout = Loadout::new(balance, balance.weapons.get(weapon)?, &[]);
        Some(Self {
            position,
            velocity: Vec2::ZERO,
            aim: Vec2::AHEAD,
            health: loadout.health,
            life: Life::Alive,
            generation: 0,
            upgrades: Vec::new(),
            loadout,
            weapon,
            spin: 0.0,
            firing: false,
            interacting: false,
            pressed: false,
            protection: balance.pensioner.arrival_protection_seconds,
            dash_left: 0.0,
            dash_cooldown: 0.0,
            dash_direction: Vec2::ZERO,
            shot_delay: 0.0,
            wind: Vec2::ZERO,
        })
    }

    pub fn is_alive(&self) -> bool {
        self.life == Life::Alive
    }

    /// Adds upgrades. More health arrives filled.
    pub(crate) fn equip(&mut self, balance: &Balance, upgrades: &[usize]) {
        self.upgrades.extend_from_slice(upgrades);
        self.refresh(balance);
    }

    /// Swaps the weapon. It starts cold.
    pub(crate) fn arm(&mut self, balance: &Balance, weapon: usize) {
        self.weapon = weapon;
        self.spin = 0.0;
        self.refresh(balance);
    }

    fn refresh(&mut self, balance: &Balance) {
        let Some(weapon) = balance.weapons.get(self.weapon) else {
            return;
        };
        let loadout = Loadout::new(balance, weapon, &self.upgrades);
        self.health += (loadout.health - self.loadout.health).max(0.0);
        self.loadout = loadout;
    }

    pub(crate) fn heal(&mut self, amount: f32) {
        if self.is_alive() {
            self.health = (self.health + amount).min(self.loadout.health);
        }
    }

    fn arrive(&mut self, balance: &Balance, position: Vec2) {
        if let Some(heir) = Self::new(balance, self.weapon, position) {
            *self = Self {
                generation: self.generation + 1,
                aim: self.aim,
                ..heir
            };
        }
    }

    /// Returns whether a dash started and whether one ended.
    fn walk(&mut self, balance: &Balance, town: &Town, input: Input, seconds: f32) -> (bool, bool) {
        let stats = &balance.pensioner;
        self.dash_cooldown = (self.dash_cooldown - seconds).max(0.0);
        let dashed = input.dash && self.dash_cooldown <= 0.0;
        if dashed {
            self.dash_direction = input.movement.direction().unwrap_or(self.aim);
            self.dash_left = stats.dash_seconds;
            self.dash_cooldown = self.loadout.dash_cooldown;
        }
        let mut ended = false;
        if self.dash_left > 0.0 {
            self.dash_left -= seconds;
            ended = self.dash_left <= 0.0;
            self.velocity = self.dash_direction * stats.dash_speed;
        } else {
            let factor = if self.firing {
                stats.firing_speed_factor
            } else {
                1.0
            };
            let wanted = input.movement * (self.loadout.speed * factor);
            self.velocity = self.velocity.approach(wanted, stats.acceleration * seconds);
        }
        let push = if self.dash_left > 0.0 {
            Vec2::ZERO
        } else {
            self.wind
        };
        self.wind = Vec2::ZERO;
        let target = self.position + (self.velocity + push) * seconds;
        self.position = town.keep_free(target, stats.radius);
        (dashed, ended)
    }

    /// Spins the weapon up or down and says whether it is time for a shot.
    fn pull_trigger(&mut self, trigger: bool, seconds: f32) -> bool {
        let weapon = &self.loadout.weapon;
        let change = seconds / weapon.spin_up_seconds;
        self.spin = if trigger {
            (self.spin + change).min(1.0)
        } else {
            (self.spin - change).max(0.0)
        };
        self.firing = trigger && self.spin >= 1.0;
        self.shot_delay = (self.shot_delay - seconds).max(-seconds);
        let shoots = self.firing && self.shot_delay <= 0.0;
        if shoots {
            self.shot_delay += weapon.shots_per_second.recip();
        }
        shoots
    }

    pub(crate) fn shoot(
        &self,
        balance: &Balance,
        index: usize,
        town: &Town,
        rng: &mut Rng,
    ) -> Vec<Bullet> {
        let critical = balance.upgrades.critical_percent / 100.0; // not-balance: percent
        let weapon = &self.loadout.weapon;
        // More barrels spread more, more pellets do not.
        let barrels = f32::from(self.loadout.bullets) / f32::from(weapon.pellets.max(1));
        let half = weapon.spread_degrees.to_radians() * barrels * 0.5;
        let wounded = self.health < self.loadout.health * 0.5;
        let rage = if wounded {
            self.loadout.wounded_factor
        } else {
            1.0
        };
        // The barrels must not reach through a wall.
        let muzzle = self.position + self.aim * weapon.muzzle_distance;
        let position = if town.is_clear(self.position, muzzle, weapon.bullet_radius) {
            muzzle
        } else {
            self.position
        };
        (0..self.loadout.bullets)
            .map(|_| Bullet {
                owner: index,
                weapon: self.weapon,
                position,
                velocity: self.aim.rotated(rng.range(-half, half)) * weapon.bullet_speed,
                radius: weapon.bullet_radius,
                range_left: weapon.range,
                damage: if rng.percent(self.loadout.critical_chance) {
                    weapon.damage * rage * critical
                } else {
                    weapon.damage * rage
                },
                knockback: weapon.knockback,
                pierce: weapon.pierce,
                blast: (weapon.blast_radius > 0.0)
                    .then_some((weapon.blast_radius, weapon.blast_damage * rage)),
                blast_factor: self.loadout.blast_factor,
                glue: self.loadout.glue,
                burn: self.loadout.burn,
                explosive: rng.percent(self.loadout.explode_percent),
                last_hit: None,
            })
            .collect()
    }
}

/// Players line up next to each other.
pub(crate) fn start_position(balance: &Balance, town: &Town, index: usize, count: usize) -> Vec2 {
    let slot = |value: usize| u8::try_from(value.min(MAX_PLAYERS)).map_or(0.0, f32::from);
    let shift = (slot(count) - 1.0).mul_add(-0.5, slot(index));
    let gap = balance.pensioner.radius.mul_add(2.0, 0.5);
    town.start() + Vec2::new(shift * gap, 0.0)
}

/// The next pensioner joins a teammate, or gets off the taxi a little away from the grave.
fn arrival(world: &World, index: usize) -> Vec2 {
    let grave = world
        .players
        .get(index)
        .map_or(Vec2::ZERO, |player| player.position);
    let radius = world.balance.pensioner.radius;
    let friend = world
        .players
        .iter()
        .filter(|player| player.is_alive())
        .map(|player| player.position)
        .min_by(|a, b| a.distance(grave).total_cmp(&b.distance(grave)));
    if let Some(friend) = friend {
        return world
            .town
            .keep_free(friend + Vec2::new(radius * 2.0, 0.0), radius);
    }
    let home = (world.town.start() - grave)
        .direction()
        .unwrap_or(Vec2::AHEAD);
    let eighth = std::f32::consts::FRAC_PI_4;
    // The closest direction to home from which the grave can be reached.
    [0.0, 1.0, -1.0, 2.0, -2.0]
        .into_iter()
        .map(|turn| grave + home.rotated(turn * eighth) * world.balance.rules.respawn_distance)
        .find(|point| !world.town.is_blocked(*point, 1.0))
        .unwrap_or_else(|| world.town.keep_free(grave, radius))
}

fn arrive(world: &mut World, seconds: f32) {
    for index in 0..world.players.len() {
        let Some(Life::Waiting(left)) = world.players.get(index).map(|player| player.life) else {
            continue;
        };
        let position = arrival(world, index);
        let Some(player) = world.players.get_mut(index) else {
            continue;
        };
        if left > seconds {
            player.life = Life::Waiting(left - seconds);
        } else {
            player.arrive(&world.balance, position);
            world.events.push(Event::PlayerArrived { player: index });
            let rules = &world.balance.rules;
            let blast = blasts::Blast {
                position,
                radius: rules.arrival_blast_radius,
                damage: rules.arrival_blast_damage,
                owner: Some(index),
            };
            blast.hit(&mut world.enemies, &mut world.events);
        }
    }
}

pub(crate) fn step(world: &mut World, inputs: &[Input], seconds: f32) {
    arrive(world, seconds);
    let World {
        balance,
        town,
        players,
        enemies,
        bullets,
        rng,
        events,
        ..
    } = world;
    for (index, player) in players.iter_mut().enumerate() {
        if !player.is_alive() {
            continue;
        }
        let input = inputs.get(index).copied().unwrap_or_default().sanitized();
        player.protection = (player.protection - seconds).max(0.0);
        player.heal(player.loadout.regeneration * seconds);
        player.pressed = input.interact && !player.interacting;
        player.interacting = input.interact;
        if let Some(aim) = input.aim.direction().or_else(|| input.movement.direction()) {
            player.aim = aim;
        }
        let (dashed, ended) = player.walk(balance, town, input, seconds);
        if dashed {
            events.push(Event::Dashed { player: index });
        }
        if ended && player.loadout.dash_blast {
            let upgrades = &balance.upgrades;
            let blast = blasts::Blast {
                position: player.position,
                radius: upgrades.dash_blast_radius * player.loadout.blast_factor.sqrt(),
                damage: upgrades.dash_blast_damage * player.loadout.blast_factor,
                owner: Some(index),
            };
            blast.hit(enemies, events);
        }
        if player.pull_trigger(input.fire && !input.interact, seconds) {
            events.push(Event::Shot { player: index });
            bullets.extend(player.shoot(balance, index, town, rng));
        }
    }
}

/// Damages a player and reports it. Dashing and new pensioners are protected.
pub(crate) fn hurt(player: &mut Player, index: usize, damage: f32, events: &mut Vec<Event>) {
    if player.is_alive() && player.protection <= 0.0 && player.dash_left <= 0.0 {
        player.health = damage.mul_add(-player.loadout.toughness, player.health);
        events.push(Event::PlayerHurt { player: index });
    }
}

/// Buries the dead. Their upgrades stay behind in an urn.
pub(crate) fn bury(world: &mut World) {
    let mut farewells = Vec::new();
    for (index, player) in world.players.iter_mut().enumerate() {
        if !player.is_alive() || player.health > 0.0 {
            continue;
        }
        player.health = 0.0;
        player.firing = false;
        player.interacting = false;
        player.spin = 0.0;
        player.velocity = Vec2::ZERO;
        player.life = if world.reserves > 0 {
            world.reserves -= 1;
            Life::Waiting(world.balance.rules.respawn_seconds)
        } else {
            Life::Out
        };
        let upgrades = std::mem::take(&mut player.upgrades);
        if !upgrades.is_empty() {
            world.urns.push(Urn {
                position: player.position,
                owner: index,
                upgrades,
            });
        }
        world.score.deaths += 1;
        world.score.pension_saved += world.balance.rules.pension_saved;
        world.events.push(Event::PlayerDied {
            player: index,
            position: player.position,
        });
        if player.loadout.farewell {
            let upgrades = &world.balance.upgrades;
            farewells.push(blasts::Blast {
                position: player.position,
                radius: upgrades.farewell_radius * player.loadout.blast_factor.sqrt(),
                damage: upgrades.farewell_damage * player.loadout.blast_factor,
                owner: Some(index),
            });
        }
    }
    for blast in farewells {
        blast.hit(&mut world.enemies, &mut world.events);
    }
}

/// More pensioners for the team. Players without one get theirs first.
pub(crate) fn recruit(world: &mut World, count: u32) {
    world.reserves += count;
    for player in &mut world.players {
        if player.life == Life::Out && world.reserves > 0 {
            world.reserves -= 1;
            player.life = Life::Waiting(world.balance.rules.respawn_seconds);
        }
    }
}

impl World {
    /// Where the next pensioner of this player will land, as long as one is on the way. It may
    /// still move with the teammate they join.
    pub fn landing_place(&self, index: usize) -> Option<Vec2> {
        let player = self.players.get(index)?;
        matches!(player.life, Life::Waiting(_)).then(|| arrival(self, index))
    }
}
