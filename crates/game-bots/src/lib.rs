//! Headless bots that play runs to check balance and budgets.

use game_data::Gadget;
use game_sim::{Input, Player, Routes, Vec2, World};

/// How long bots keep to their way before they look at the map again, in ticks.
const REPLAN_TICKS: u32 = 30;
/// People need a moment to react, so bots do too.
const REACTION_TICKS: u32 = 10;
/// How many directions a bot compares.
const WAYS: u8 = 16;
/// From how far away enemies count when a bot looks for a gap, and how far ahead it thinks.
const SIGHT: f32 = 9.0;
const AHEAD: f32 = 2.6;

/// A simple but honest player. It walks through the gaps, collects what lies around, and picks the
/// card that sounds best.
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

    fn plan(&mut self, world: &World, player: &Player) {
        let goal = goal(world, player);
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
        let close = || {
            let offsets = world.enemies().iter().map(|enemy| enemy.position - here);
            offsets.filter(|offset| offset.length() < SIGHT)
        };
        let pressure = close().filter(|offset| offset.length() < 2.2).count();
        Input {
            movement: way(world, here, onward.unwrap_or_default(), close),
            dash: pressure >= 4,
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
fn way<I: Iterator<Item = Vec2>>(
    world: &World,
    here: Vec2,
    onward: Vec2,
    close: impl Fn() -> I,
) -> Vec2 {
    let turn = std::f32::consts::TAU / f32::from(WAYS);
    let ways = (0..WAYS).map(|way| Vec2::AHEAD.rotated(f32::from(way) * turn));
    let score = |way: Vec2| {
        let there = here + way * AHEAD;
        // Bodies on the way, and how crowded it is where it leads.
        let threat: f32 = close()
            .map(|offset| {
                let along = (offset.x * way.x + offset.y * way.y).clamp(0.0, AHEAD);
                let gap = offset.distance(way * along);
                let crowd = offset.distance(way * AHEAD);
                (1.9 - gap).max(0.0) * 1.6 + (4.5 - crowd).max(0.0) * 0.12
            })
            .sum();
        let droppings = world.droppings().iter();
        let hit = droppings.filter(|item| item.position.distance(there) < item.radius + 1.0);
        let walls = if world.town().is_clear(here, there, 0.5) {
            0.0
        } else {
            6.0
        };
        (way.x * onward.x + way.y * onward.y) * 1.2
            - threat
            - walls
            - 4.0 * hit.map(|_| 1.0).sum::<f32>()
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
    let enemies = world.enemies().iter().filter(|enemy| enemy.awake);
    let close = enemies.filter(|enemy| enemy.position.distance(place) < radius.max(5.0));
    close.count() >= 4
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
pub fn watch(world: &mut World, ticks: u32, mut look: impl FnMut(&World)) {
    let mut team = Team::new(world);
    for _ in 0..ticks {
        if world.mission().outcome.is_some() {
            return;
        }
        let inputs = team.inputs(world);
        world.step(&inputs);
        look(world);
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
mod tests;
