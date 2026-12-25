//! Headless bots that play runs to check balance and budgets.

use game_data::{Gadget, SpotKind};
use game_sim::{Bus, Input, Player, Routes, Run, Stage, StartError, Vec2, Vote, World};

/// How long bots keep to their way before they look at the map again, in ticks.
const REPLAN_TICKS: u32 = 30;
/// People need a moment to react, so bots do too.
const REACTION_TICKS: u32 = 12;

/// A simple but honest player. It visits every place, does the job, and takes the bus.
#[derive(Debug, Clone)]
struct Bot {
    routes: Routes,
    goal: Vec2,
    /// What the bot decided last.
    input: Input,
}

impl Bot {
    fn new(world: &World) -> Self {
        Self {
            routes: Routes::new(world.town()),
            goal: Vec2::ZERO,
            input: Input::default(),
        }
    }

    fn plan(&mut self, world: &World, index: usize, player: &Player) {
        let goal = goal(world, index, player);
        if goal.distance(self.goal) > 0.5 {
            self.goal = goal;
            self.routes.update([goal]);
        }
    }

    fn decide(&self, world: &World, index: usize, player: &Player) -> Input {
        let here = player.position;
        let danger = danger(world, here);
        let enemy = world
            .enemies()
            .iter()
            .map(|enemy| (enemy.position - here, enemy.velocity))
            .filter(|(offset, _)| offset.length() < player.loadout.weapon.range)
            .min_by(|(a, _), (b, _)| a.length().total_cmp(&b.length()))
            .filter(|(offset, _)| world.town().is_clear(here, here + *offset, 0.2));
        let aim = enemy.map(|(offset, velocity)| {
            // Slow projectiles need a place where the enemy will be, not where it is.
            let speed = player.loadout.weapon.bullet_speed;
            offset + velocity * (offset.length() / speed)
        });
        let enemy = enemy.map(|(offset, _)| offset);
        let distance = enemy.map_or(f32::MAX, Vec2::length);
        let arrived = self.goal.distance(here) < 1.0;
        let onward = if arrived {
            Vec2::ZERO
        } else {
            self.routes
                .direction(here)
                .or_else(|| (self.goal - here).direction())
                .unwrap_or_default()
        };
        let is_short = player.loadout.weapon.range < 6.0 && distance < 9.0;
        let movement = match (danger, enemy) {
            (Some(place), _) => (here - place).direction().unwrap_or(Vec2::new(1.0, 0.0)),
            // Whoever swings a stick has to go where it hurts, but not all the way.
            (None, Some(offset)) if is_short && distance > player.loadout.weapon.range * 0.7 => {
                offset.direction().unwrap_or_default() + onward * 0.5
            }
            // Circle around whatever comes too close, the more the closer it is, but keep going:
            // there is always another one. After the job, the only way out is the bus.
            (None, Some(offset)) if distance < 6.0 => {
                let away = Vec2::new(offset.y, -offset.x) * -0.4 - offset;
                let caution = if world.mission().is_done() { 0.25 } else { 0.5 };
                away.direction().unwrap_or_default() * (6.0 - distance) * caution + onward
            }
            _ => onward,
        };
        let mission = world.mission();
        let reach = world.balance().mission.use_radius;
        let pickup = world.balance().mission.pickup_radius;
        let mut offers = world.offers().iter();
        let can_take = offers.any(|offer| offer.within(index, here, pickup).is_some());
        let busy = distance > 5.0 && mission.spot_near(here, reach).is_some();
        Input {
            movement: if busy && danger.is_none() {
                (self.goal - here) * 0.5
            } else {
                movement
            },
            aim: aim.unwrap_or(onward),
            fire: distance < reach_of(player) && !busy,
            dash: (distance < 1.8 && !is_short)
                || (danger.is_some() && player.dash_cooldown <= 0.0),
            interact: (busy && self.goal.distance(here) < reach)
                || (can_take && !player.interacting),
            gadget: !busy && wants_gadget(world, player),
            pick: None,
            reroll: false,
        }
    }
}

/// The middle of a place that gets hit in a moment, if the bot stands on it. Bots only know what
/// is marked on the ground for everyone.
fn danger(world: &World, here: Vec2) -> Option<Vec2> {
    let inside = |place: &Vec2, radius: f32| place.distance(here) < radius + 1.0;
    let droppings = world.droppings().iter();
    let warnings = world.warnings();
    droppings
        .map(|dropping| (dropping.position, dropping.radius))
        .chain(
            warnings
                .iter()
                .map(|warning| (warning.closest(here), warning.radius)),
        )
        .chain(
            world
                .parcels()
                .iter()
                .map(|parcel| (parcel.position, parcel.radius * 0.5)),
        )
        .find(|(place, radius)| inside(place, *radius))
        .map(|(place, _)| place)
}

/// From how far away it makes sense to fire.
fn reach_of(player: &Player) -> f32 {
    let weapon = &player.loadout.weapon;
    let share = if weapon.mine_seconds > 0.0 {
        // They come to the mines, not the other way around.
        1.7
    } else if weapon.arc_degrees > 0.0 {
        0.95
    } else {
        0.7
    };
    weapon.range * share
}

/// Whether the gadget would help right now.
fn wants_gadget(world: &World, player: &Player) -> bool {
    let Some(gadget) = world.balance().gadgets.get(player.arms.gadget) else {
        return false;
    };
    let Gadget {
        throw_range,
        radius,
        heal,
        ..
    } = gadget;
    if *heal > 0.0 {
        return player.health < player.loadout.health * 0.55;
    }
    let place = player.position + player.aim * *throw_range;
    let enemies = world.enemies().iter().filter(|enemy| enemy.awake);
    let close = enemies.filter(|enemy| enemy.position.distance(place) < radius.max(5.0));
    close.count() >= 4
}

/// The next thing worth walking to.
fn goal(world: &World, index: usize, player: &Player) -> Vec2 {
    let here = player.position;
    let mission = world.mission();
    let closest = |points: &mut dyn Iterator<Item = Vec2>| {
        points.min_by(|a, b| a.distance(here).total_cmp(&b.distance(here)))
    };
    let stop = world.town().bus_stop();
    if mission.bus != Bus::Away {
        // Everyone else is waiting.
        return stop;
    }
    let urns = world.urns().iter().filter(|urn| urn.owner == index);
    let offers = world
        .offers()
        .iter()
        .filter(|offer| offer.taken.get(index) == Some(&false))
        .filter_map(|offer| {
            let mut choices = offer.choices.iter().cycle();
            Some(choices.nth(index)?.position)
        });
    let loot = closest(&mut urns.map(|urn| urn.position).chain(offers));
    // Enemies never stop to drop things, so someone has to say when it is enough.
    let detour = if mission.is_done() { 20.0 } else { 45.0 };
    if let Some(loot) = loot.filter(|loot| loot.distance(here) < detour) {
        return loot;
    }
    if mission.is_done() {
        return stop;
    }
    // Waiting means walking around next to it.
    let queue = mission
        .sites()
        .find(|site| matches!(site.stage, Stage::Staying(_)));
    if let Some(queue) = queue {
        return queue.position;
    }
    let open = |wanted: fn(SpotKind) -> bool| {
        closest(
            &mut mission
                .spots
                .iter()
                .filter(|spot| mission.is_open(spot) && wanted(spot.kind))
                .map(|spot| spot.position),
        )
    };
    open(|kind| {
        matches!(
            kind,
            SpotKind::Gear | SpotKind::Medicine | SpotKind::Recruit
        )
    })
    .or_else(|| open(|kind| kind == SpotKind::Target))
    .unwrap_or(stop)
}

/// Bots play a whole run and always take the first destination. `level` picks the care level for the
/// number of trips behind them. A trip that takes longer than this
/// many ticks stops the run.
///
/// # Errors
/// When a trip cannot start.
pub fn play_run(
    run: &mut Run,
    ticks: u32,
    level: impl Fn(usize) -> usize,
    mut after_trip: impl FnMut(&World),
) -> Result<(), StartError> {
    while run.ending().is_none() {
        for player in 0..run.votes().len() {
            let level = level(usize::from(run.trips()));
            run.vote(player, Vote::Go { place: 0, level })?;
        }
        let Some(world) = run.world() else {
            return Ok(());
        };
        let mut team = Team::new(world);
        for _ in 0..ticks {
            let Some(world) = run.world().filter(|w| w.mission().outcome.is_none()) else {
                break;
            };
            let inputs = team.inputs(world);
            run.step(&inputs);
        }
        let Some(world) = run.world().filter(|w| w.mission().outcome.is_some()) else {
            return Ok(());
        };
        after_trip(world);
        run.leave();
    }
    Ok(())
}

/// Lets bots play until the trip ends, but no longer than this many ticks.
pub fn play(world: &mut World, ticks: u32) {
    let mut team = Team::new(world);
    for _ in 0..ticks {
        if world.mission().outcome.is_some() {
            return;
        }
        let inputs = team.inputs(world);
        world.step(&inputs);
    }
}

/// One bot per player.
struct Team {
    bots: Vec<Bot>,
    tick: u32,
}

impl Team {
    fn new(world: &World) -> Self {
        Self {
            bots: vec![Bot::new(world); world.players().len()],
            tick: 0,
        }
    }

    fn inputs(&mut self, world: &World) -> Vec<Input> {
        let tick = self.tick;
        self.tick += 1;
        let players = world.players().iter().enumerate();
        players
            .zip(&mut self.bots)
            .map(|((index, player), bot)| {
                if tick.is_multiple_of(REPLAN_TICKS) {
                    bot.plan(world, index, player);
                }
                // Everyone reacts at a different moment.
                let moment = u32::try_from(index).unwrap_or(0) * 5;
                bot.input.dash = false;
                if (tick + moment).is_multiple_of(REACTION_TICKS) {
                    bot.input = bot.decide(world, index, player);
                }
                bot.input
            })
            .collect()
    }
}

#[cfg(test)]
mod career;
#[cfg(test)]
mod tests;
