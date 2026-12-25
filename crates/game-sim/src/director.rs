use game_data::{Balance, SpotKind};

use crate::math::Rng;
use crate::world::World;
use crate::{Enemy, Vec2};

/// Places tried for each group before waiting for the next chance.
const TRIES: u8 = 12; // not-balance: search effort

#[derive(Debug, Clone)]
pub(crate) struct Director {
    pub(crate) delay: f32,
    /// Enemies that are due, also in fractions.
    due: f32,
}

impl Director {
    pub(crate) const fn new(first_delay: f32) -> Self {
        Self {
            delay: first_delay,
            due: 0.0,
        }
    }
}

/// How much more happens with this many players.
pub(crate) fn player_factor(balance: &Balance, players: usize) -> f32 {
    let extra = u8::try_from(players.saturating_sub(1)).map_or(0.0, f32::from);
    let share = balance.director.extra_percent_per_player / 100.0; // not-balance: percent
    share.mul_add(extra, 1.0)
}

/// Enemies per second.
pub(crate) fn rate(balance: &Balance, minutes: f32, players: usize, alarm: bool) -> f32 {
    let stats = &balance.director;
    let percent = |value: f32| value / 100.0; // not-balance: percent
    let growth = percent(stats.growth_percent_per_minute).mul_add(minutes, 1.0);
    let alarm = if alarm {
        percent(stats.alarm_percent)
    } else {
        1.0
    };
    stats.rate * growth * player_factor(balance, players) * alarm
}

/// Picks a kind that may already appear, by weight.
fn pick_kind(balance: &Balance, minutes: f32, rng: &mut Rng) -> Option<usize> {
    let mut lots = Vec::new();
    for entry in &balance.director.entries {
        let kind = balance
            .enemies
            .iter()
            .position(|enemy| enemy.id == entry.enemy)?;
        if entry.from_minute <= minutes {
            lots.extend((0..entry.weight).map(|_| kind));
        }
    }
    rng.pick(&lots)
}

fn add(world: &mut World, minutes: f32, center: Vec2, spread: f32, awake: bool) {
    let Some(kind) = pick_kind(&world.balance, minutes, &mut world.rng) else {
        return;
    };
    let Some(stats) = world.balance.enemies.get(kind) else {
        return;
    };
    let shift = Vec2::new(
        world.rng.range(-spread, spread),
        world.rng.range(-spread, spread),
    );
    let position = world.town.keep_free(center + shift, stats.radius);
    let id = world.next_id;
    world.next_id = world.next_id.wrapping_add(1);
    world.enemies.push(Enemy {
        awake,
        ..Enemy::new(id, kind, stats, position)
    });
}

/// Puts sleeping guards at every place worth visiting.
pub(crate) fn place_guards(world: &mut World) {
    let places: Vec<Vec2> = world
        .mission
        .spots
        .iter()
        .filter(|spot| spot.kind != SpotKind::BusStop)
        .map(|spot| spot.position)
        .collect();
    let latest = world
        .balance
        .director
        .entries
        .iter()
        .map(|entry| entry.from_minute)
        .fold(0.0, f32::max);
    let spread = world.balance.director.guard_spread;
    let guards = world.balance.director.guards;
    for place in places {
        for _ in (0..u8::MAX).take_while(|count| f32::from(*count) < guards) {
            // Guards come from the whole range, so the strong ones wait at a place.
            add(world, latest * 0.5, place, spread, false);
        }
    }
}

/// A place out of sight, close enough to matter, and away from every player.
fn find_place(world: &mut World) -> Option<Vec2> {
    let stats = &world.balance.director;
    let alive = || world.players.iter().filter(|player| player.is_alive());
    let players: Vec<Vec2> = alive().map(|player| player.position).collect();
    // Nobody likes to be hit from behind, so enemies come from where people walk or look.
    let fronts: Vec<(Vec2, Vec2)> = alive()
        .map(|player| {
            let walks = player.velocity.length() > 1.0;
            let front = player.velocity.direction().filter(|_| walks);
            (player.position, front.unwrap_or(player.aim))
        })
        .collect();
    let half = stats.spawn_arc_degrees.to_radians() * 0.5;
    let (target, front) = world.rng.pick(&fronts)?;
    for _ in 0..TRIES {
        let angle = world.rng.range(-half, half);
        let distance = world.rng.range(stats.spawn_near, stats.spawn_far);
        let point = target + front.rotated(angle) * distance;
        let away = players
            .iter()
            .all(|player| player.distance(point) >= stats.spawn_near);
        if away && !world.town.is_blocked(point, 1.0) {
            return Some(point);
        }
    }
    None
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    let minutes = world.minutes();
    if minutes >= world.balance.mission.minutes {
        return;
    }
    let alarm = world.mission.is_alarmed();
    let rate = rate(&world.balance, minutes, world.players.len(), alarm);
    world.director.delay -= seconds;
    if world.director.delay > 0.0 {
        return;
    }
    world.director.delay += world.balance.director.interval;
    let interval = world.balance.director.interval;
    world.director.due = rate.mul_add(interval, world.director.due);
    let mut place = None;
    let mut group = 0;
    for _ in 0..world.balance.director.max_alive {
        if world.director.due < 1.0 {
            break;
        }
        // Several small groups come from several directions.
        if group == 0 {
            place = find_place(world);
            group = world.balance.director.group_size;
        }
        let Some(place) = place else {
            break;
        };
        group -= 1;
        world.director.due -= 1.0;
        // Guards that still sleep do not count, or they would keep the streets quiet.
        let awake = world.enemies.iter().filter(|enemy| enemy.awake).count();
        if awake < world.balance.director.max_alive {
            add(world, minutes, place, 2.0, true);
        }
    }
}
