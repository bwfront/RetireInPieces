//! Pension points on the ground, what else the dead leave behind, and the account of the team.

use game_data::{Balance, Points};

use crate::horde::player_factor;
use crate::loadout::factor;
use crate::math::Rng;
use crate::tally::whole;
use crate::world::{Event, World};
use crate::{Player, Point, TeamLevel, Vec2};

/// The account of a team on this level.
pub(crate) fn level(balance: &Balance, number: u32, points: u32, players: usize) -> TeamLevel {
    let curve = &balance.growth.level;
    let before = u16::try_from(number.saturating_sub(1)).unwrap_or(u16::MAX);
    let growth = factor(curve.growth_percent).powi(before.into());
    let needed = curve.more.mul_add(f32::from(before), curve.first) * growth;
    TeamLevel {
        number,
        points,
        // Bigger teams meet more enemies.
        needed: whole(needed * player_factor(balance, players)).max(1),
    }
}

/// Leaves points behind. Many small ones become a big one, which is easier to see and to compute.
/// When too many lie around, the most distant one moves here: there is always something to collect
/// where the team fights, and nothing is lost.
pub(crate) fn drop(
    rules: &Points,
    points: &mut Vec<Point>,
    players: &[Player],
    position: Vec2,
    worth: u32,
) {
    if worth == 0 {
        return;
    }
    let is_full = points.len() >= rules.most;
    let free = points.iter_mut().filter(|point| point.to.is_none());
    let distance = |point: &Point| point.position.distance(position);
    let closest = free.min_by(|a, b| distance(a).total_cmp(&distance(b)));
    if let Some(closest) = closest.filter(|point| distance(point) < rules.merge_radius) {
        closest.worth = closest.worth.saturating_add(worth);
        return;
    }
    if is_full {
        // How far the closest player has to walk.
        let way = |point: &Point| {
            let alive = players.iter().filter(|player| player.is_alive());
            let ways = alive.map(|player| player.position.distance(point.position));
            ways.min_by(f32::total_cmp).unwrap_or_default()
        };
        let free = points.iter_mut().filter(|point| point.to.is_none());
        if let Some(lost) = free.max_by(|a, b| way(a).total_cmp(&way(b))) {
            lost.position = position;
            lost.worth = lost.worth.saturating_add(worth);
            return;
        }
    }
    points.push(Point {
        position,
        worth,
        to: None,
    });
}

/// Every so often, one of the dead has something useful in their pockets.
fn leave_extras(world: &mut World, seconds: f32) {
    let rules = &world.balance.growth.points;
    world.magnet_delay -= seconds;
    world.pills_delay -= seconds;
    let dead = world.events.iter().find_map(|event| match event {
        Event::EnemyDied { position, .. } => Some(*position),
        _ => None,
    });
    let Some(place) = dead else {
        return;
    };
    let wait = |rng: &mut Rng, seconds: f32| rng.range(0.5, 2.0) * seconds;
    if world.magnet_delay <= 0.0 {
        world.magnet_delay = wait(&mut world.rng, rules.magnet_seconds);
        world.magnets.push(place);
    } else if world.pills_delay <= 0.0 {
        world.pills_delay = wait(&mut world.rng, rules.pills_seconds);
        world.pills.push(place);
    }
}

fn collect_magnets(world: &mut World) {
    let reach = world.balance.mission.pickup_radius;
    for (index, player) in world.players.iter().enumerate() {
        if !player.is_alive() {
            continue;
        }
        let near = |place: &mut Vec2| place.distance(player.position) < reach;
        if world.magnets.extract_if(.., near).next().is_none() {
            continue;
        }
        world.events.push(Event::MagnetTaken { player: index });
        for point in &mut world.points {
            point.to = Some(index);
        }
    }
}

/// Points fly to whoever comes close, and arrive.
fn attract(world: &mut World, seconds: f32) {
    let rules = &world.balance.growth.points;
    let players = &world.players;
    let events = &mut world.events;
    let mut earned = 0.0;
    world.points.retain_mut(|point| {
        let alive = players
            .iter()
            .enumerate()
            .filter(|(_, player)| player.is_alive());
        if point.to.is_none() {
            point.to = alive
                .clone()
                .find(|(_, player)| {
                    let reach = rules.pickup_radius * factor(player.loadout.habit.magnet_percent);
                    player.position.distance(point.position) < reach
                })
                .map(|(index, _)| index);
        }
        let Some((index, player)) = alive.clone().find(|(index, _)| point.to == Some(*index))
        else {
            point.to = None;
            return true;
        };
        let step = rules.fly_speed * seconds;
        if player.position.distance(point.position) > step {
            point.position = point.position.approach(player.position, step);
            return true;
        }
        // Not everyone who collects has loyalty stamps, but the account belongs to everybody.
        let worth = u16::try_from(point.worth).unwrap_or(u16::MAX);
        let share = factor(player.loadout.habit.points_percent);
        earned = share.mul_add(worth.into(), earned);
        events.push(Event::PointTaken {
            player: index,
            worth: point.worth,
        });
        false
    });
    world.earned += earned;
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    leave_extras(world, seconds);
    collect_magnets(world);
    attract(world, seconds);
    let new = whole(world.earned);
    if new > 0 {
        world.earned = world.earned.fract();
        world.level.points = world.level.points.saturating_add(new);
    }
    while world.level.points >= world.level.needed {
        let left = world.level.points - world.level.needed;
        let next = world.level.number + 1;
        world.level = level(&world.balance, next, left, world.players.len());
        world.due.push_back(Some(next));
    }
}
