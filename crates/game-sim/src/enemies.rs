use game_data::{Attack, Enemy as Stats};

use crate::attacks::Act;
use crate::blasts::Blast;
use crate::herd::Herd;
use crate::horde::{self, March, Rank};
use crate::loadout::factor;
use crate::parcels::Parcel;
use crate::world::{Event, MAX_PLAYERS, World};
use crate::{Player, Routes, Throw, Town, Vec2, arms, elites, players, points, tally};

/// Enemies recognize pensioners up to this distance; farther away they follow the routes.
const SIGHT: f32 = 30.0; // not-balance: saves work, routes lead to the same place
/// Looking for walls in between is slow, so everyone does it only every few ticks.
const LOOK_TICKS: u32 = 6; // not-balance: search effort
/// So close, nobody bothers with a zigzag, and everyone faces their victim.
const CLOSE: f32 = 10.0; // not-balance: looks and feel
/// Formations forget everything else when somebody is this close.
const REACH: f32 = 2.5; // not-balance: as far as an arm
/// Whoever gets less far than this share of its way is stuck.
const STUCK: f32 = 0.3; // not-balance: looks

/// Whether it has been in the picture of a player. Nobody dies where nobody sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Presence {
    Arriving,
    There,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    /// Stays the same for the whole life, so the presentation can follow it.
    pub id: u32,
    /// Index into the enemies of the balance data.
    pub kind: usize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub health: f32,
    /// Where it looks. Always has length 1.
    pub facing: Vec2,
    /// What it is busy with.
    pub act: Act,
    /// Index into the elites of the balance data.
    pub elite: Option<usize>,
    pub rank: Rank,
    /// Compared to an ordinary one of its kind.
    pub size: f32,
    pub full_health: f32,
    /// Speed factor from someone else's music.
    pub hurry: f32,
    /// Someone is patching it up.
    pub healing: bool,
    /// Factors for its speed, for the damage it does, and for the damage it takes.
    pub(crate) pace: f32,
    pub(crate) strength: f32,
    pub(crate) toughness: f32,
    /// Whether nothing was between it and its victim when it last looked.
    sees: bool,
    pub(crate) presence: Presence,
    /// Walks in a formation.
    pub(crate) march: Option<March>,
    pub(crate) attack_delay: f32,
    /// Seconds and speed factor of the glue on it.
    pub(crate) slowed: (f32, f32),
    /// Seconds and damage per second of the fire on it.
    pub(crate) burning: (f32, f32),
    /// Seconds until a garden gnome can bump into it again.
    pub(crate) gnome_delay: f32,
    /// The player who gets the credit.
    pub(crate) hurt_by: Option<usize>,
    /// The gadget that killed it, as an index into the balance data.
    pub(crate) finished_by: Option<usize>,
    /// The weapon that hit it last, as an index into the balance data.
    pub(crate) weapon: Option<usize>,
    /// Whether one of the last hits was critical.
    pub(crate) critical: bool,
    /// Damage by player since the last tick.
    pub(crate) wounds: [f32; MAX_PLAYERS],
}

impl Enemy {
    pub(crate) const fn new(id: u32, kind: usize, stats: &Stats, position: Vec2) -> Self {
        Self {
            id,
            kind,
            position,
            velocity: Vec2::ZERO,
            health: stats.health,
            facing: Vec2::AHEAD,
            act: Act::Free,
            elite: None,
            rank: Rank::Common,
            size: 1.0,
            full_health: stats.health,
            hurry: 1.0,
            healing: false,
            pace: 1.0,
            strength: 1.0,
            toughness: 1.0,
            sees: false,
            presence: Presence::There,
            march: None,
            attack_delay: 0.0,
            slowed: (0.0, 1.0),
            burning: (0.0, 0.0),
            gnome_delay: 0.0,
            hurt_by: None,
            finished_by: None,
            weapon: None,
            critical: false,
            wounds: [0.0; MAX_PLAYERS],
        }
    }

    pub(crate) const fn is_arriving(&self) -> bool {
        matches!(self.presence, Presence::Arriving)
    }

    pub(crate) fn hurt(&mut self, damage: f32, by: Option<usize>) {
        if self.is_arriving() {
            return;
        }
        self.hurt_by = by.or(self.hurt_by);
        self.lose(damage * self.toughness);
    }

    fn lose(&mut self, damage: f32) {
        let wound = self.hurt_by.and_then(|by| self.wounds.get_mut(by));
        if let Some(wound) = wound {
            *wound += damage.min(self.health).max(0.0);
        }
        self.health -= damage;
    }

    /// Starts again somewhere else.
    pub(crate) const fn reappear(&mut self, position: Vec2) {
        self.position = position;
        self.velocity = Vec2::ZERO;
        self.act = Act::Free;
        self.sees = false;
        self.presence = Presence::Arriving;
    }

    /// The way of its formation, as long as nobody is right in front of it.
    fn keep_step(&mut self, distance: f32, seconds: f32) -> Option<Vec2> {
        let march = self.march.as_mut()?;
        march.left -= seconds;
        let way = march.direction * march.pace;
        if march.left <= 0.0 {
            self.march = None;
        }
        (distance > REACH).then_some(way)
    }

    pub fn is_burning(&self) -> bool {
        self.burning.0 > 0.0
    }

    /// Glue dries and fire burns down. Returns the speed factor.
    fn suffer(&mut self, seconds: f32) -> f32 {
        self.attack_delay = (self.attack_delay - seconds).max(0.0);
        self.gnome_delay = (self.gnome_delay - seconds).max(0.0);
        if self.is_burning() {
            self.burning.0 -= seconds;
            self.lose(self.burning.1 * seconds);
        }
        self.slowed.0 = (self.slowed.0 - seconds).max(0.0);
        if self.slowed.0 > 0.0 {
            self.slowed.1
        } else {
            1.0
        }
    }

    /// Where to go: straight ahead when the way is free, otherwise around the buildings.
    fn heading(&self, stats: &Stats, target: Vec2, clear: bool, scene: &Scene<'_>) -> Vec2 {
        let offset = target - self.position;
        let straight = offset.direction().unwrap_or(Vec2::AHEAD);
        let heading = if clear {
            straight
        } else {
            let route = scene.routes.direction(self.position);
            route.unwrap_or(straight)
        };
        let Some(weave) = stats.weave.filter(|_| offset.length() > CLOSE * 0.5) else {
            return heading;
        };
        // Everyone swings at another moment.
        let turns = scene.elapsed / weave.seconds + scatter(self.id);
        let swing = (turns * std::f32::consts::TAU).sin();
        heading.rotated(weave.degrees.to_radians() * swing)
    }

    /// Turns towards its victim when it is close, and otherwise to where it goes.
    fn look(&mut self, stats: &Stats, target: Option<Vec2>, seconds: f32) {
        let offset = target.map(|target| target - self.position);
        let wanted = match self.act {
            Act::Dazed { .. } => return,
            Act::Rush { direction, .. } => Some(direction),
            Act::WindUp { aim, .. } => Some(aim - self.position),
            Act::Free => offset
                .filter(|offset| offset.length() < CLOSE)
                .or_else(|| Some(self.velocity).filter(|velocity| velocity.length() > 1.0))
                .or(offset),
        };
        if let Some(wanted) = wanted.and_then(Vec2::direction) {
            let most = stats.turn_degrees.to_radians() * seconds;
            self.facing = self.facing.turned(wanted, most);
        }
    }

    /// Attacks if possible and returns the wanted velocity.
    fn act(
        &mut self,
        stats: &Stats,
        (index, player): (usize, &mut Player),
        clear: bool,
        scene: &mut Scene<'_>,
    ) -> Vec2 {
        let offset = player.position - self.position;
        let distance = offset.length();
        let direction = offset.direction().unwrap_or(Vec2::AHEAD);
        let heading = self.heading(stats, player.position, clear, scene);
        let ready = self.attack_delay <= 0.0;
        match stats.attack {
            Attack::Ram {
                damage,
                cooldown,
                recoil,
            } => {
                if ready && distance < self.size.mul_add(stats.radius, scene.player_radius) {
                    self.attack_delay = cooldown;
                    self.velocity = direction * -recoil;
                    players::hurt(player, index, damage * self.strength, scene.events);
                }
                heading * stats.speed
            }
            Attack::Throw { range, .. } | Attack::Lob { range, .. } => {
                if !clear || distance > range {
                    return heading * stats.speed;
                }
                if ready {
                    self.wind_up(stats, player, scene);
                }
                if distance < range * 0.5 {
                    direction * -stats.speed
                } else {
                    Vec2::ZERO
                }
            }
            Attack::Blow {
                damage,
                cooldown,
                range,
                push,
            } => {
                if !clear || distance > range {
                    return heading * stats.speed;
                }
                player.wind = (player.wind + direction * push).limited(push);
                if ready {
                    self.attack_delay = cooldown;
                    players::hurt(player, index, damage * self.strength, scene.events);
                }
                if distance > range * 0.5 {
                    heading * stats.speed
                } else {
                    Vec2::ZERO
                }
            }
            Attack::Charge { range, .. } => {
                if ready && clear && distance < range {
                    self.wind_up(stats, player, scene);
                    return Vec2::ZERO;
                }
                // Circles while it cannot attack yet.
                if clear && distance < range * 0.5 {
                    direction * -stats.speed
                } else {
                    heading * stats.speed
                }
            }
            Attack::Support { range } => {
                if !clear || distance > range {
                    heading * stats.speed
                } else if distance < range * 0.5 {
                    direction * -stats.speed
                } else {
                    Vec2::ZERO
                }
            }
        }
    }
}

/// A number from 0 to 1 that belongs to an enemy.
pub(crate) fn scatter(id: u32) -> f32 {
    let [low, ..] = id.wrapping_mul(97).to_le_bytes(); // not-balance: any odd number will do
    f32::from(low) / f32::from(u8::MAX)
}

/// What enemies need to know about the world while they move.
pub(crate) struct Scene<'a> {
    pub(crate) town: &'a Town,
    pub(crate) routes: &'a Routes,
    pub(crate) throws: &'a mut Vec<Throw>,
    pub(crate) parcels: &'a mut Vec<Parcel>,
    pub(crate) events: &'a mut Vec<Event>,
    pub(crate) player_radius: f32,
    pub(crate) elapsed: f32,
    /// How many may still begin an attack that announces itself.
    pub(crate) attacks_left: usize,
}

fn closest(players: &mut [Player], position: Vec2) -> Option<(usize, &mut Player)> {
    let distance = |player: &Player| player.position.distance(position);
    players
        .iter_mut()
        .enumerate()
        .filter(|(_, player)| player.is_alive())
        .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
}

/// Someone who takes up space.
struct Body {
    id: u32,
    position: Vec2,
    radius: f32,
    flies: bool,
}

/// Everybody at the beginning of a tick.
struct Crowd {
    herd: Herd,
    /// In the order of the lists of the herd.
    small: Vec<Body>,
    large: Vec<Body>,
}

impl Crowd {
    fn new(enemies: &[Enemy], kinds: &[Stats]) -> Self {
        let herd = Herd::new(enemies, kinds);
        let body = |index: &usize| {
            let enemy = enemies.get(*index)?;
            let stats = kinds.get(enemy.kind)?;
            Some(Body {
                id: enemy.id,
                position: enemy.position,
                radius: stats.radius * enemy.size,
                flies: stats.flies,
            })
        };
        let (small, large) = herd.lists();
        Self {
            small: small.iter().filter_map(body).collect(),
            large: large.iter().filter_map(body).collect(),
            herd,
        }
    }

    /// How far to move so that nobody stands inside someone else.
    fn keep_apart(&self, enemy: &Enemy, radius: f32, flies: bool) -> Vec2 {
        let mut shift = Vec2::ZERO;
        let here = enemy.position;
        let parts = self.herd.parts(here, here, radius);
        let close = parts.flat_map(|part| self.small.get(part).unwrap_or_default());
        for other in self.large.iter().chain(close) {
            let gap = here - other.position;
            let near = radius + other.radius;
            let square = gap.dot(gap);
            if square >= near * near || other.id == enemy.id || other.flies != flies {
                continue;
            }
            // Two on the same spot part sideways, in a fixed order.
            let sideways = if enemy.id > other.id { 1.0 } else { -1.0 };
            let away = gap.direction().unwrap_or_else(|| Vec2::new(sideways, 0.0));
            shift += away * ((near - square.sqrt()) * 0.5);
        }
        // In a dense crowd, nobody jumps.
        shift.limited(radius * 0.5)
    }
}

/// Enemies chase the closest pensioner, keep apart from each other, and attack.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let World {
        balance,
        town,
        routes,
        players,
        enemies,
        throws,
        parcels,
        events,
        elapsed,
        tick,
        horde,
        ..
    } = world;
    let everyone = horde.pace(balance);
    let mut lost = Vec::new();
    let crowd = Crowd::new(enemies, &balance.enemies);
    let tick = u32::try_from(*tick % u64::from(LOOK_TICKS)).unwrap_or(0);
    let busy = enemies.iter().filter(|enemy| enemy.is_attacking());
    let mut scene = Scene {
        attacks_left: balance.horde.most_attacks.saturating_sub(busy.count()),
        town,
        routes,
        throws,
        parcels,
        events,
        player_radius: balance.pensioner.radius,
        elapsed: *elapsed,
    };
    enemies.retain_mut(|enemy| {
        let Some(stats) = balance.enemies.get(enemy.kind) else {
            return false;
        };
        let pace = enemy.suffer(seconds) * enemy.pace * enemy.hurry * everyone;
        if enemy.is_arriving() && horde::is_seen(balance, players, enemy.position) {
            enemy.presence = Presence::There;
        }
        let target = closest(players, enemy.position);
        let goal = target.as_ref().map(|(_, player)| player.position);
        let distance = goal.map_or(f32::MAX, |goal| goal.distance(enemy.position));
        if let Some(goal) = goal
            && enemy.id % LOOK_TICKS == tick
        {
            enemy.sees =
                distance < SIGHT && (stats.flies || sees(town, enemy.position, goal, stats));
            if distance > balance.horde.straggler_distance && enemy.march.is_none() {
                lost.push(enemy.id);
            }
        }
        // What flies does not care about walls.
        let clear = enemy.sees || stats.flies;
        let busy = enemy.act != Act::Free;
        let wanted = if busy {
            let velocity = enemy.carry_on(stats, target, &mut scene, seconds);
            velocity.unwrap_or(Vec2::ZERO)
        } else if let Some(way) = enemy.keep_step(distance, seconds) {
            way * stats.speed * pace
        } else {
            target.map_or(Vec2::ZERO, |target| {
                enemy.act(stats, target, clear, &mut scene) * pace
            })
        };
        enemy.velocity = enemy
            .velocity
            .approach(wanted, stats.acceleration * seconds);
        enemy.look(stats, goal, seconds);
        let radius = stats.radius * enemy.size;
        let rushes = matches!(enemy.act, Act::Rush { .. });
        let apart = if rushes {
            Vec2::ZERO
        } else {
            crowd.keep_apart(enemy, radius, stats.flies)
        };
        let before = enemy.position;
        let moved = before + enemy.velocity * seconds + apart;
        enemy.position = if stats.flies {
            town.keep_inside(moved, radius)
        } else {
            town.keep_free(moved, radius)
        };
        if rushes && moved.distance(enemy.position) > seconds {
            enemy.crash(stats, scene.events);
        }
        if let Some(march) = enemy.march {
            // Buildings end the best formation.
            let gone = (enemy.position - before).dot(march.direction);
            let wanted = enemy.velocity.dot(march.direction) * seconds;
            if wanted > 0.0 && gone < wanted * STUCK && !stats.flies {
                enemy.march = None;
            }
        }
        true
    });
    horde::regroup(world, &lost);
}

fn sees(town: &Town, from: Vec2, to: Vec2, stats: &Stats) -> bool {
    // A little slimmer than the body, so touching a wall does not block the view.
    town.is_clear(from, to, stats.radius * 0.5)
}

/// Removes dead enemies. Exploding batteries can set off a chain reaction.
pub(crate) fn bury(world: &mut World) {
    let share = world.balance.rules.blast_on_pensioners_percent / 100.0; // not-balance: percent
    // Batteries keep up with those they are meant to hurt, but not at the expense of pensioners.
    let growth = factor(world.stage().health_percent);
    let share = share / growth;
    loop {
        let dead: Vec<Enemy> = world
            .enemies
            .extract_if(.., |enemy| enemy.health <= 0.0)
            .collect();
        if dead.is_empty() {
            return;
        }
        for mut enemy in dead {
            tally::credit(&mut world.players, &mut enemy, &mut world.events);
            world.score.kills += 1;
            world.events.push(Event::EnemyDied {
                id: enemy.id,
                kind: enemy.kind,
                elite: enemy.elite,
                position: enemy.position,
                velocity: enemy.velocity,
            });
            let Some(stats) = world.balance.enemies.get(enemy.kind).cloned() else {
                continue;
            };
            if let Some(player) = enemy.hurt_by.and_then(|by| world.players.get_mut(by)) {
                player.heal(player.loadout.kill_heal);
                let weapon = enemy.weapon.unwrap_or_else(|| player.weapon());
                let tally = &mut player.tally;
                tally.kill(enemy.kind, weapon, enemy.finished_by);
                tally.elites += u32::from(enemy.elite.is_some());
            }
            arms::count_kill(world, &enemy);
            let worth = world.worth(&enemy);
            let rules = &world.balance.growth.points;
            let players = &world.players;
            points::drop(rules, &mut world.points, players, enemy.position, worth);
            horde::mourn(world, &enemy);
            elites::bequeath(world, &enemy, &stats);
            if world.rng.percent(stats.blast_percent) {
                let blast = Blast {
                    position: enemy.position,
                    radius: stats.blast_radius,
                    damage: stats.blast_damage * growth,
                    owner: enemy.hurt_by,
                };
                blast.hit_all(world, share);
            }
        }
    }
}
