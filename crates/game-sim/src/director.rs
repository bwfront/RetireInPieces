use game_data::{Balance, Director as Stats, SpotKind, Squad};

use crate::math::Rng;
use crate::world::{Event, World};
use crate::{Enemy, Vec2, elites};

/// Places tried for each group before waiting for the next chance.
const TRIES: u8 = 12; // not-balance: search effort
/// Squads stay close together.
const SQUAD_SPREAD: f32 = 2.5; // not-balance: must be small compared to spawn_near

#[derive(Debug, Clone)]
pub(crate) struct Director {
    pub(crate) delay: f32,
    /// Points to spend on enemies. Expensive ones come on credit.
    due: f32,
    /// Seconds since the last quiet moment began.
    pub(crate) clock: f32,
}

impl Director {
    /// A trip begins with a wave as soon as the first enemies may come.
    pub(crate) fn new(stats: &Stats) -> Self {
        Self {
            delay: stats.first_delay,
            due: 0.0,
            clock: (stats.tide.calm_seconds - stats.first_delay).max(0.0),
        }
    }
}

/// How much more happens with this many players.
pub(crate) fn player_factor(balance: &Balance, players: usize) -> f32 {
    let extra = u8::try_from(players.saturating_sub(1)).map_or(0.0, f32::from);
    let share = balance.director.extra_percent_per_player / 100.0; // not-balance: percent
    share.mul_add(extra, 1.0)
}

/// Points per second, on average.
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

/// The share of the average rate at this moment, and whether it is a wave.
fn tide(balance: &Balance, clock: f32) -> (f32, bool) {
    let tide = &balance.director.tide;
    let is_wave = clock >= tide.calm_seconds;
    let percent = if is_wave {
        tide.wave_percent
    } else {
        tide.calm_percent
    };
    (percent / 100.0, is_wave) // not-balance: percent
}

/// Picks a squad that may already come, by weight.
fn pick_squad(balance: &Balance, minutes: f32, rng: &mut Rng) -> Option<Squad> {
    let mut lots = Vec::new();
    for (index, squad) in balance.director.squads.iter().enumerate() {
        if squad.from_minute <= minutes {
            lots.extend((0..squad.weight).map(|_| index));
        }
    }
    let index = rng.pick(&lots)?;
    balance.director.squads.get(index).cloned()
}

/// Sends a whole squad to a place. Returns what it costs.
fn send(world: &mut World, squad: &Squad, minutes: f32, (center, spread): (Vec2, f32)) -> f32 {
    let mut cost = 0.0;
    for member in &squad.members {
        let mut kinds = world.balance.enemies.iter();
        let Some(kind) = kinds.position(|enemy| enemy.id == member.enemy) else {
            continue;
        };
        for _ in 0..member.count {
            cost += add(world, kind, minutes, center, spread).unwrap_or(0.0);
        }
    }
    cost
}

/// Adds one enemy and returns what it costs.
fn add(world: &mut World, kind: usize, minutes: f32, center: Vec2, spread: f32) -> Option<f32> {
    let stats = world.balance.enemies.get(kind)?;
    let shift = Vec2::new(
        world.rng.range(-spread, spread),
        world.rng.range(-spread, spread),
    );
    let position = world.town.keep_free(center + shift, stats.radius);
    let mut enemy = Enemy::new(world.next_id, kind, stats, position);
    world.next_id = world.next_id.wrapping_add(1);
    let mut cost = stats.threat;
    let elites = &world.balance.elites;
    if let Some(index) = elites::roll(&world.balance, minutes, &mut world.rng)
        && let Some(elite) = elites.list.get(index)
    {
        enemy.promote(index, elite);
        cost *= elites.threat_percent / 100.0; // not-balance: percent
    }
    world.enemies.push(enemy);
    Some(cost)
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
    let director = &world.balance.director;
    let (points, minutes, spread) = (
        director.guards,
        director.guard_minute,
        director.guard_spread,
    );
    let first = world.enemies.len();
    for place in places {
        let mut spent = 0.0;
        for _ in (0..TRIES).take_while(|_| points > 0.0) {
            if spent >= points {
                break;
            }
            let Some(squad) = pick_squad(&world.balance, minutes, &mut world.rng) else {
                break;
            };
            spent += send(world, &squad, minutes, (place, spread));
        }
    }
    for guard in world.enemies.iter_mut().skip(first) {
        guard.awake = false;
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
    let alarm = world.mission.is_alarmed();
    let mut share = 1.0;
    if !alarm {
        let tide = &world.balance.director.tide;
        let cycle = tide.calm_seconds + tide.wave_seconds;
        let was_wave = world.director.clock >= tide.calm_seconds;
        world.director.clock = (world.director.clock + seconds) % cycle;
        let (percent, is_wave) = self::tide(&world.balance, world.director.clock);
        share = percent;
        if is_wave && !was_wave {
            world.events.push(Event::WaveCame);
        }
    }
    let rate = rate(&world.balance, minutes, world.players.len(), alarm) * share;
    world.director.delay -= seconds;
    if world.director.delay > 0.0 {
        return;
    }
    world.director.delay += world.balance.director.interval;
    let interval = world.balance.director.interval;
    world.director.due = rate.mul_add(interval, world.director.due);
    for _ in 0..world.balance.director.max_alive {
        if world.director.due <= 0.0 {
            break;
        }
        // Guards that still sleep do not count, or they would keep the streets quiet.
        let awake = world.enemies.iter().filter(|enemy| enemy.awake).count();
        if awake >= world.balance.director.max_alive {
            world.director.due = 0.0;
            break;
        }
        // Every squad comes from another direction.
        let Some(place) = find_place(world) else {
            break;
        };
        let Some(squad) = pick_squad(&world.balance, minutes, &mut world.rng) else {
            break;
        };
        world.director.due -= send(world, &squad, minutes, (place, SQUAD_SPREAD));
    }
}
