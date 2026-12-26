//! Headless bots that play runs to check balance and budgets.

use game_data::Gadget;
use game_sim::{Input, Player, Routes, Run, Vec2, World};

/// How long bots keep to their way before they look at the map again, in ticks.
const REPLAN_TICKS: u32 = 30;
/// People need a moment to react, so bots do too.
const REACTION_TICKS: u32 = 10;
/// How many directions a bot compares.
const WAYS: u8 = 16;
/// From how far away enemies count when a bot looks for a gap.
const SIGHT: f32 = 14.0;
/// How many seconds a bot thinks ahead, and how much each moment counts.
const MOMENTS: [(f32, f32); 3] = [(0.3, 1.0), (0.7, 0.6), (1.3, 0.3)];

/// The circle that lazy bots walk, in meters, and how fast they go around, in radians per second.
const STROLL_RADIUS: f32 = 16.0;
const STROLL_TURN: f32 = 0.3;

/// A simple but honest player. It walks through the gaps, collects what lies around, and picks the
/// card that sounds best.
#[derive(Debug, Clone)]
struct Bot {
    /// Collects only what lies on its way, like most people.
    is_lazy: bool,
    routes: Routes,
    goal: Vec2,
    /// What the bot decided last.
    input: Input,
}

impl Bot {
    fn new(world: &World, is_lazy: bool) -> Self {
        Self {
            is_lazy,
            routes: Routes::new(world.town()),
            goal: Vec2::ZERO,
            input: Input::default(),
        }
    }

    fn plan(&mut self, world: &World, player: &Player) {
        let goal = if self.is_lazy {
            stroll(world)
        } else {
            goal(world, player)
        };
        if goal.distance(self.goal) > 0.5 {
            self.goal = goal;
            self.routes.update([goal]);
        }
    }

    fn decide(&self, world: &World, index: usize, player: &Player) -> Input {
        let here = player.position;
        let onward = if world.town().is_clear(here, self.goal, 0.5) {
            (self.goal - here).direction()
        } else {
            self.routes.direction(here)
        };
        let mut enemies = world.enemies().iter();
        let pressed = enemies.any(|enemy| enemy.position.distance(here) < 1.6);
        Input {
            movement: way(world, player, onward.unwrap_or_default()),
            dash: pressed,
            gadget: wants_gadget(world, player),
            // Bots never aim, because nobody has to.
            pick: world
                .advice(index)
                .and_then(|place| u8::try_from(place).ok()),
            ..Input::default()
        }
    }
}

/// The direction with the best mix of getting on and staying alive.
fn way(world: &World, player: &Player, onward: Vec2) -> Vec2 {
    let here = player.position;
    let turn = std::f32::consts::TAU / f32::from(WAYS);
    let ways = (0..WAYS).map(|way| Vec2::AHEAD.rotated(f32::from(way) * turn));
    let enemies: Vec<(Vec2, f32)> = world
        .enemies()
        .iter()
        .filter(|enemy| enemy.position.distance(here) < SIGHT)
        .filter_map(|enemy| {
            let stats = world.balance().enemies.get(enemy.kind)?;
            Some((enemy.position, stats.speed))
        })
        .collect();
    let score = |way: Vec2| {
        let mut score = way.x.mul_add(onward.x, way.y * onward.y) * 1.5;
        for (seconds, weight) in MOMENTS {
            let there = here + way * (player.loadout.speed * seconds);
            if !world.town().is_clear(here, there, 0.5) {
                score = weight.mul_add(-5.0, score);
            }
            // Everyone who could be there by then.
            for (place, speed) in &enemies {
                let gap = place.distance(there) - speed * seconds;
                score = weight.mul_add(-(1.6 - gap).clamp(0.0, 2.5), score);
            }
            let mut droppings = world.droppings().iter();
            if droppings.any(|item| item.position.distance(there) < item.radius + 1.0) {
                score = weight.mul_add(-4.0, score);
            }
        }
        score
    };
    let rated = ways.map(|way| (score(way), way));
    let best = rated.max_by(|(a, _), (b, _)| a.total_cmp(b));
    best.map_or(Vec2::ZERO, |(_, way)| way)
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
    let enemies = world.enemies().iter();
    let close = enemies.filter(|enemy| enemy.position.distance(place) < radius.max(5.0));
    close.count() >= 4
}

/// Around the start, again and again.
fn stroll(world: &World) -> Vec2 {
    world.town().start() + Vec2::AHEAD.rotated(world.elapsed() * STROLL_TURN) * STROLL_RADIUS
}

/// The next thing worth walking to.
fn goal(world: &World, player: &Player) -> Vec2 {
    let here = player.position;
    let hurt = player.health < player.loadout.health * 0.7;
    let pills = world.pills().iter().filter(|_| hurt);
    let treasures = world.magnets().iter().chain(pills);
    let treasures = treasures.map(|place| (*place, 25.0));
    let points = world.points().iter().filter(|point| point.to.is_none());
    let points = points.map(|point| {
        let worth = u16::try_from(point.worth).unwrap_or(u16::MAX);
        (point.position, f32::from(worth).min(25.0))
    });
    let value = |(place, worth): &(Vec2, f32)| worth.sqrt() / (place.distance(here) + 4.0);
    let best = treasures
        .chain(points)
        .filter(|(place, _)| place.distance(here) < 40.0)
        .max_by(|a, b| value(a).total_cmp(&value(b)));
    // Without anything to collect, home is as good as everywhere else.
    best.map_or_else(|| world.town().start(), |(place, _)| place)
}

/// Lets bots play until the run ends, but no longer than this many ticks.
pub fn play(world: &mut World, ticks: u32) {
    watch(world, ticks, |_| {});
}

/// The same, and shows the world after every step.
pub fn watch(world: &mut World, ticks: u32, look: impl FnMut(&World)) {
    let team = Team::new(world, false);
    team.play(world, ticks, look);
}

/// The same with bots that never go out of their way to collect something.
pub fn watch_lazy(world: &mut World, ticks: u32, look: impl FnMut(&World)) {
    let team = Team::new(world, true);
    team.play(world, ticks, look);
}

/// Bots play a run until it ends, but no longer than this many ticks.
pub fn play_run(run: &mut Run, ticks: u32) {
    let mut team = Team::new(run.world(), false);
    for _ in 0..ticks {
        if run.world().mission().outcome.is_some() {
            run.leave();
            return;
        }
        let inputs = team.inputs(run.world());
        run.step(&inputs);
    }
}

/// One bot per player.
struct Team {
    bots: Vec<Bot>,
    tick: u32,
}

impl Team {
    fn new(world: &World, is_lazy: bool) -> Self {
        Self {
            bots: vec![Bot::new(world, is_lazy); world.players().len()],
            tick: 0,
        }
    }

    fn play(mut self, world: &mut World, ticks: u32, mut look: impl FnMut(&World)) {
        for _ in 0..ticks {
            if world.mission().outcome.is_some() {
                return;
            }
            let inputs = self.inputs(world);
            world.step(&inputs);
            look(world);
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
                    bot.plan(world, player);
                }
                // Everyone reacts at a different moment.
                let moment = u32::try_from(index).unwrap_or(0) * 5;
                bot.input.dash = false;
                bot.input.pick = None;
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
