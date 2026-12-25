//! Keeps the picture full: how many enemies come when, which kinds, and from where. What happens in
//! between is in `episodes`, and the end of a run in `finale`.

mod edge;
mod episodes;
pub(crate) mod finale;
#[cfg(test)]
mod tests;

use game_data::{Balance, Episode, Stage};

use crate::enemies::Presence;
use crate::herd::index_of;
use crate::loadout::factor;
use crate::math::Rng;
use crate::world::{Event, World};
use crate::{Enemy, Player, Vec2, elites};
use edge::Place;
use episodes::Ongoing;
use finale::Boss;

/// Every run likes some kinds more than others.
const MOODS: (f32, f32) = (0.4, 1.8); // not-balance: variety, the number of enemies stays the same

/// Whether this place is in the picture of any player.
pub(crate) fn is_seen(balance: &Balance, players: &[Player], place: Vec2) -> bool {
    let view = &balance.horde.view;
    let mut players = players.iter();
    players.any(|player| edge::shows(view, place - player.position))
}

/// Some enemies are more than one of many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rank {
    #[default]
    Common,
    /// Leaves a chest behind.
    Giant,
    /// Its death wins the run.
    Boss,
}

/// Goes straight ahead with the others instead of chasing someone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct March {
    pub(crate) direction: Vec2,
    pub(crate) left: f32,
    pub(crate) pace: f32,
}

/// Where a run is.
#[derive(Debug, Clone)]
pub(crate) struct Timeline {
    /// Seconds until the next look at how many are missing.
    delay: f32,
    /// Enemies that may still come right now.
    due: f32,
    /// How often each kind of the stream comes in this run.
    moods: Vec<f32>,
    /// Seconds until the next episode.
    next: f32,
    /// How many there were, and those that had their turn.
    count: u32,
    done: Vec<usize>,
    ongoing: Option<Ongoing>,
    boss: Option<Boss>,
}

impl Timeline {
    pub(crate) fn new(balance: &Balance, rng: &mut Rng) -> Self {
        let horde = &balance.horde;
        let (low, high) = MOODS;
        Self {
            delay: 0.0,
            due: 0.0,
            moods: horde.flows.iter().map(|_| rng.range(low, high)).collect(),
            next: horde.calendar.first_minute * 60.0, // not-balance: seconds per minute
            count: 0,
            done: Vec::new(),
            ongoing: None,
            boss: None,
        }
    }

    /// What the current episode does to something.
    fn effect(&self, balance: &Balance, percent: impl Fn(&Episode) -> f32) -> f32 {
        let ongoing = self.ongoing.as_ref();
        let episode = ongoing.and_then(|ongoing| balance.horde.episodes.get(ongoing.episode));
        episode.map_or(1.0, |episode| factor(percent(episode)))
    }

    /// Speed factor for everyone.
    pub(crate) fn pace(&self, balance: &Balance) -> f32 {
        self.effect(balance, |episode| episode.speed_percent)
    }
}

/// How much more happens with this many players.
pub(crate) fn player_factor(balance: &Balance, players: usize) -> f32 {
    let extra = u8::try_from(players.saturating_sub(1)).map_or(0.0, f32::from);
    let share = balance.horde.extra_percent_per_player / 100.0; // not-balance: percent
    share.mul_add(extra, 1.0)
}

/// Picks an index, the more often the higher its weight.
fn pick(weights: &[f32], rng: &mut Rng) -> Option<usize> {
    let sum: f32 = weights.iter().sum();
    let mut left = rng.range(0.0, sum);
    for (index, weight) in weights.iter().enumerate() {
        left -= weight;
        if *weight > 0.0 && left <= 0.0 {
            return Some(index);
        }
    }
    weights.iter().rposition(|weight| *weight > 0.0)
}

impl World {
    /// How it is at this moment of the timeline.
    pub(crate) fn stage(&self) -> Stage {
        let stage = self.balance.horde.stage(self.minutes());
        stage.unwrap_or(Stage {
            minute: 0.0,
            crowd: 0.0,
            per_second: 0.0,
            health_percent: 0.0,
            damage_percent: 0.0,
            wave_percent: 0.0,
        })
    }

    /// Seconds until the finale.
    pub fn time_left(&self) -> f32 {
        let all = self.balance.horde.minutes * 60.0; // not-balance: seconds per minute
        (all - self.elapsed).max(0.0)
    }

    /// What is happening right now, as an index into the episodes of the balance data.
    pub fn episode(&self) -> Option<usize> {
        self.horde.ongoing.as_ref().map(|ongoing| ongoing.episode)
    }

    /// The most important enemy: the boss, or else a giant.
    pub fn chief(&self) -> Option<&Enemy> {
        let of = |rank: Rank| self.enemies.iter().find(|enemy| enemy.rank == rank);
        of(Rank::Boss).or_else(|| of(Rank::Giant))
    }

    /// What giants left behind.
    pub fn chests(&self) -> &[Vec2] {
        &self.chests
    }

    /// Pension points that an enemy leaves behind right now.
    pub fn worth(&self, enemy: &Enemy) -> u32 {
        let balance = &self.balance;
        let stats = balance.enemies.get(enemy.kind);
        let worth = match enemy.rank {
            Rank::Common => stats.map_or(0, |stats| stats.worth),
            Rank::Giant | Rank::Boss => balance.horde.giant.worth,
        };
        let special = if enemy.elite.is_some() {
            balance.elites.worth_percent / 100.0 // not-balance: percent
        } else {
            1.0
        };
        let now = self.horde.effect(balance, |episode| episode.points_percent);
        let times = (special * now).round().max(1.0);
        // Factors are small and whole.
        (1..=u8::MAX)
            .take_while(|count| f32::from(*count) <= times)
            .map(|_| worth)
            .sum()
    }
}

/// Sends one enemy to a place. Returns `None` when too many are there already.
fn send(world: &mut World, kind: usize, position: Vec2) -> Option<&mut Enemy> {
    if world.enemies.len() >= world.balance.horde.most_alive {
        return None;
    }
    let stage = world.stage();
    let chance = world
        .horde
        .effect(&world.balance, |episode| episode.elites_percent);
    let minutes = world.minutes();
    let stats = world.balance.enemies.get(kind)?;
    let mut enemy = Enemy::new(world.next_id, kind, stats, position);
    enemy.presence = Presence::Arriving;
    enemy.full_health *= factor(stage.health_percent);
    enemy.health = enemy.full_health;
    enemy.strength *= factor(stage.damage_percent);
    if let Some(index) = elites::roll(&world.balance, minutes, chance, &mut world.rng)
        && let Some(elite) = world.balance.elites.list.get(index)
    {
        enemy.promote(index, elite);
    }
    if let Some(toward) = edge::middle(world, position) {
        enemy.facing = (toward - position).direction().unwrap_or(enemy.facing);
    }
    world.next_id = world.next_id.wrapping_add(1);
    world.enemies.push(enemy);
    world.enemies.last_mut()
}

/// The enemy at this place in the list becomes something much larger.
const fn enlarge(enemy: &mut Enemy, radius: f32, full: f32, rank: Rank) {
    enemy.rank = rank;
    enemy.size = radius;
    enemy.full_health = full;
    enemy.health = full;
}

/// Whoever is missing comes, clump after clump.
fn stream(world: &mut World) {
    let stage = world.stage();
    let horde = &world.balance.horde;
    let breather = &horde.breather;
    let clock = world.elapsed % breather.every_seconds;
    let is_calm = clock > breather.every_seconds - breather.seconds;
    let mut crowd = player_factor(&world.balance, world.players.len());
    if world.horde.boss.is_some() {
        crowd *= horde.finale.crowd_percent / 100.0; // not-balance: percent
    } else if world.horde.ongoing.is_none() && is_calm {
        crowd *= breather.percent / 100.0; // not-balance: percent
    }
    crowd *= world
        .horde
        .effect(&world.balance, |episode| episode.crowd_percent);
    let rate = stage.per_second * crowd;
    world.horde.due = rate.mul_add(horde.interval, world.horde.due).min(rate);
    let mut alive = vec![0_usize; world.balance.enemies.len()];
    for enemy in &world.enemies {
        if let Some(count) = alive.get_mut(enemy.kind) {
            *count += 1;
        }
    }
    let wanted = stage.crowd * crowd;
    let mut there = count(world.enemies.len());
    while world.horde.due >= 1.0 && there < wanted {
        let Some((kind, clump)) = next_clump(world, &alive) else {
            break;
        };
        // The rest of a clump comes on credit.
        world.horde.due -= f32::from(clump);
        there += f32::from(clump);
        let Some(center) = Place::anywhere(world) else {
            break;
        };
        let spread = world.balance.horde.clump_spread;
        for _ in 0..clump {
            let shift = Vec2::new(
                world.rng.range(-spread, spread),
                world.rng.range(-spread, spread),
            );
            let place = center.beside(world, kind, shift);
            if let Some(count) = alive.get_mut(kind) {
                *count += 1;
            }
            if let Some(place) = place {
                send(world, kind, place);
            }
        }
    }
}

/// Numbers of enemies are small enough for this.
fn count(items: usize) -> f32 {
    u16::try_from(items).unwrap_or(u16::MAX).into()
}

/// Which kind comes next, and how many together.
fn next_clump(world: &mut World, alive: &[usize]) -> Option<(usize, u8)> {
    let minutes = world.minutes();
    let balance = &world.balance;
    let kind = |id: &str| balance.enemies.iter().position(|enemy| enemy.id == id);
    let weights: Vec<f32> = balance
        .horde
        .flows
        .iter()
        .zip(&world.horde.moods)
        .map(|(flow, mood)| {
            let there = kind(&flow.enemy).and_then(|kind| alive.get(kind));
            let full = flow
                .most
                .zip(there)
                .is_some_and(|(most, there)| *there >= most);
            if full || flow.from_minute > minutes {
                0.0
            } else {
                flow.weight * mood
            }
        })
        .collect();
    let index = pick(&weights, &mut world.rng)?;
    let flow = balance.horde.flows.get(index)?;
    Some((kind(&flow.enemy)?, flow.clump))
}

/// Those left behind come back from where the players are going.
pub(crate) fn regroup(world: &mut World, lost: &[u32]) {
    for id in lost {
        let Some(center) = Place::anywhere(world) else {
            return;
        };
        let Some(index) = index_of(&world.enemies, *id) else {
            continue;
        };
        let kind = world.enemies.get(index).map_or(0, |enemy| enemy.kind);
        let place = center.beside(world, kind, Vec2::ZERO);
        let enemy = world.enemies.get_mut(index);
        if let Some((enemy, place)) = enemy.zip(place) {
            enemy.reappear(place);
        }
    }
}

/// What is special about the death of some enemies.
pub(crate) fn mourn(world: &mut World, enemy: &Enemy) {
    match enemy.rank {
        Rank::Common => {}
        Rank::Giant => {
            world.chests.push(world.town.keep_free(enemy.position, 1.0));
            world.events.push(Event::GiantDied {
                position: enemy.position,
            });
        }
        Rank::Boss => finale::win(world),
    }
}

/// Whoever walks over a chest opens it. Everyone gets something out of it.
fn open_chests(world: &mut World) {
    let reach = world.balance.mission.pickup_radius;
    let World {
        chests, players, ..
    } = world;
    let mut opened = Vec::new();
    chests.retain(|chest| {
        let finder = players
            .iter()
            .position(|player| player.is_alive() && player.position.distance(*chest) < reach);
        opened.extend(finder.map(|player| (player, *chest)));
        finder.is_none()
    });
    for (player, position) in opened {
        world.due.push_back(None);
        for player in &mut world.players {
            player.heal(world.balance.horde.giant.heal);
        }
        world.events.push(Event::ChestOpened { player, position });
    }
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    open_chests(world);
    if world.elapsed < world.balance.horde.first_delay {
        return;
    }
    if world.horde.boss.is_some() {
        finale::step(world);
    } else if world.time_left() <= 0.0 {
        finale::begin(world);
    } else {
        episodes::step(world, seconds);
    }
    world.horde.delay -= seconds;
    if world.horde.delay <= 0.0 {
        world.horde.delay += world.balance.horde.interval;
        stream(world);
    }
}
