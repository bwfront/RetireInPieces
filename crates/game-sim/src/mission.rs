use game_data::{Balance, Objective, SpotKind};

use crate::blasts::Blast;
use crate::loadout::factor;
use crate::world::{Event, World};
use crate::{Town, Vec2, players};

/// How far a place is dealt with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    Open,
    /// Someone has to wait next to it for this many seconds.
    Staying(f32),
    /// It blows up in this many seconds.
    Fuse(f32),
    Done,
}

/// The way out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bus {
    Away,
    /// Arrives in this many seconds.
    Coming(f32),
    /// Leaves in this many seconds, full or empty.
    Waiting(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The team has survived everything.
    Escaped { task_done: bool },
    /// Nobody is left.
    Lost,
}

/// A place where something can be done by holding the button.
#[derive(Debug, Clone)]
pub struct Spot {
    pub kind: SpotKind,
    pub position: Vec2,
    /// From 0 to 1.
    pub progress: f32,
    pub stage: Stage,
}

#[derive(Debug, Clone)]
pub struct Mission {
    pub objective: Objective,
    pub bus: Bus,
    /// How far everyone is with getting on the bus, from 0 to 1.
    pub boarding: f32,
    pub spots: Vec<Spot>,
    pub outcome: Option<Outcome>,
    paid: bool,
}

impl Mission {
    pub(crate) fn new(balance: &Balance, objective: Objective, town: &Town) -> Self {
        // Half a step in front of the wall, where people can stand.
        let places = town.places(&balance.town, balance.mission.use_radius * 0.5);
        Self {
            objective,
            bus: Bus::Away,
            boarding: 0.0,
            spots: places
                .into_iter()
                .map(|place| Spot {
                    kind: place.kind,
                    position: place.position,
                    progress: 0.0,
                    stage: Stage::Open,
                })
                .collect(),
            outcome: None,
            paid: false,
        }
    }

    /// Everyone in town knows where the pensioners are.
    pub fn is_alarmed(&self) -> bool {
        let busy = |spot: &Spot| matches!(spot.stage, Stage::Staying(_) | Stage::Fuse(_));
        self.spots.iter().any(busy)
    }

    /// The sites of the objective.
    pub fn sites(&self) -> impl Iterator<Item = &Spot> {
        self.spots
            .iter()
            .filter(|spot| spot.kind == SpotKind::Target)
    }

    /// Whether the job is finished.
    pub fn is_done(&self) -> bool {
        self.sites().all(|site| site.stage == Stage::Done)
    }

    /// Whether something can be done here right now.
    pub fn is_open(&self, spot: &Spot) -> bool {
        spot.stage == Stage::Open && spot.kind != SpotKind::BusStop
    }

    /// The closest place in reach where something can be done.
    pub fn spot_near(&self, point: Vec2, reach: f32) -> Option<&Spot> {
        self.spots
            .iter()
            .filter(|spot| self.is_open(spot) && spot.position.distance(point) < reach)
            .min_by(|a, b| {
                let distance = |spot: &Spot| spot.position.distance(point);
                distance(a).total_cmp(&distance(b))
            })
    }
}

const fn use_seconds(balance: &Balance, objective: &Objective, kind: SpotKind) -> f32 {
    let mission = &balance.mission;
    match kind {
        SpotKind::Target => objective.use_seconds,
        SpotKind::BusStop | SpotKind::Gear | SpotKind::Medicine | SpotKind::Recruit => {
            mission.loot.open_seconds
        }
    }
}

fn after_use(objective: &Objective) -> Stage {
    if objective.stay_seconds > 0.0 {
        Stage::Staying(objective.stay_seconds)
    } else {
        after_stay(objective)
    }
}

fn after_stay(objective: &Objective) -> Stage {
    if objective.fuse_seconds > 0.0 {
        Stage::Fuse(objective.fuse_seconds)
    } else {
        Stage::Done
    }
}

fn use_spots(world: &mut World, seconds: f32) {
    let reach = world.balance.mission.use_radius;
    let busy: Vec<(Vec2, f32)> = world
        .players
        .iter()
        .filter(|player| player.is_alive() && player.interacting)
        .filter_map(|player| {
            let spot = world.mission.spot_near(player.position, reach)?;
            Some((spot.position, factor(player.loadout.habit.use_percent)))
        })
        .collect();
    let mut finished = Vec::new();
    let Mission {
        spots, objective, ..
    } = &mut world.mission;
    for spot in spots {
        let hands = busy.iter().filter(|(place, _)| *place == spot.position);
        // The quickest one does it.
        let Some(speed) = hands.map(|(_, speed)| *speed).reduce(f32::max) else {
            spot.progress = 0.0;
            continue;
        };
        spot.progress += speed * seconds / use_seconds(&world.balance, objective, spot.kind);
        if spot.progress >= 1.0 {
            spot.progress = 0.0;
            spot.stage = match spot.kind {
                SpotKind::Target => after_use(objective),
                _ => Stage::Done,
            };
            finished.push((spot.kind, spot.position));
        }
    }
    for (kind, position) in finished {
        finish(world, kind, position);
    }
}

fn finish(world: &mut World, kind: SpotKind, position: Vec2) {
    world.events.push(Event::SpotUsed { kind, position });
    match kind {
        // Its next stage has already begun, and the bus does not come anymore.
        SpotKind::Target | SpotKind::BusStop => {}
        // Better cards than usual.
        SpotKind::Gear => world.due.push_back(None),
        SpotKind::Medicine => {
            let amount = world.balance.mission.loot.heal;
            for player in &mut world.players {
                player.heal(amount);
            }
        }
        SpotKind::Recruit => players::recruit(world, world.balance.mission.loot.recruits),
    }
}

/// Queues get shorter while someone waits, and fuses burn down.
fn advance_sites(world: &mut World, seconds: f32) {
    let mut blasts = Vec::new();
    let Mission {
        spots, objective, ..
    } = &mut world.mission;
    for spot in spots {
        match spot.stage {
            Stage::Staying(left) => {
                let someone = world.players.iter().any(|player| {
                    let distance = player.position.distance(spot.position);
                    player.is_alive() && distance < objective.stay_radius
                });
                if someone && left > seconds {
                    spot.stage = Stage::Staying(left - seconds);
                } else if someone {
                    spot.stage = after_stay(objective);
                    world.events.push(Event::QueueOver {
                        position: spot.position,
                    });
                }
            }
            Stage::Fuse(left) if left > seconds => spot.stage = Stage::Fuse(left - seconds),
            Stage::Fuse(_) => {
                spot.stage = Stage::Done;
                blasts.push(Blast {
                    position: spot.position,
                    radius: objective.blast_radius,
                    damage: objective.blast_damage,
                    owner: None,
                });
            }
            Stage::Open | Stage::Done => {}
        }
    }
    for blast in blasts {
        world.events.push(Event::SiteExploded {
            position: blast.position,
        });
        blast.hit_all(world, 1.0);
    }
}

/// Pays out when the last site is dealt with.
fn finish_job(world: &mut World) {
    if !world.mission.paid && world.mission.is_done() {
        world.mission.paid = true;
        world.score.pension_saved += world.mission.objective.reward;
        world.score.bottles += world.mission.objective.bottles;
        world.due.push_back(None);
        world.events.push(Event::JobDone);
    }
}

/// When the time is up, nobody new comes. Whoever finishes off the rest has made it.
fn end_shift(world: &mut World) {
    let is_over = world.minutes() >= world.balance.mission.minutes;
    if is_over && !world.enemies.iter().any(|enemy| enemy.awake) {
        world.mission.outcome = Some(Outcome::Escaped { task_done: true });
    }
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    use_spots(world, seconds);
    advance_sites(world, seconds);
    finish_job(world);
    end_shift(world);
}

/// The run is over when nobody is left and nobody is on the way.
pub(crate) fn check_loss(world: &mut World) {
    let out = |player: &crate::Player| player.life == crate::Life::Out;
    if world.mission.outcome.is_none() && world.players.iter().all(out) {
        world.mission.outcome = Some(Outcome::Lost);
    }
}
