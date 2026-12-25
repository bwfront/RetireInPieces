//! Decides what the simulation sounds like.

use game_data::{Attack, SpotKind};
use game_sim::{Bus, Event, Item, Outcome, Stage, Vec2, World};
use godot::prelude::*;

use crate::draft::DraftCue;
use crate::figure::BARREL_HEIGHT;
use crate::foe_sounds;
use crate::menus::Cue;
use crate::reports::{lasting, report};
use crate::sound::{LoopSound, Sound, Sounds};
use crate::space::{ground, random};

/// Loops fade out over this distance.
const LOOP_REACH: f32 = 45.0;
/// Enemies this close make the music louder, and this many of them make a proper fight.
const FIGHT_DISTANCE: f32 = 22.0;
const FIGHT_SIZE: f32 = 12.0;
/// How the sound of coins climbs.
const SCALE_STEP: f32 = 0.035;
const SCALE_STEPS: u8 = 30;
const SCALE_SECONDS: f32 = 0.7;

fn weapon_id(world: &World, player: usize) -> &str {
    let player = world.players().get(player);
    player.map_or("", |player| player.loadout.weapon.id.as_str())
}

/// Coins that arrive in quick succession sound higher and higher.
#[derive(Default)]
struct Scale {
    steps: u8,
    /// Seconds until it starts from the bottom again.
    left: f32,
}

impl Scale {
    /// Returns how much higher the next coin sounds.
    fn climb(&mut self) -> f32 {
        let tune = f32::from(self.steps).mul_add(SCALE_STEP, 1.0);
        self.steps = (self.steps + 1).min(SCALE_STEPS);
        self.left = SCALE_SECONDS;
        tune
    }

    fn update(&mut self, seconds: f32) {
        self.left -= seconds;
        if self.left <= 0.0 {
            self.steps = 0;
        }
    }
}

pub(crate) struct Hearing {
    sounds: Sounds,
    /// Seconds until a scammer says something again.
    chatter: f32,
    ended: bool,
    /// Gadgets in the pockets of the local player.
    stock: u8,
    scale: Scale,
}

/// What does not come from a place.
const fn everywhere(event: &Event) -> Option<Sound> {
    Some(match event {
        Event::EpisodeBegan { .. } | Event::FinaleBegan => Sound::WaveHorn,
        Event::LevelUp { .. } => Sound::LevelUp,
        Event::Evolved { .. } => Sound::Evolve,
        Event::MagnetTaken { .. } => Sound::Magnet,
        Event::PigeonCame => Sound::PigeonCoo,
        Event::JobDone => Sound::ObjectiveDone,
        _ => return None,
    })
}

impl Hearing {
    pub(crate) fn new(root: &mut Gd<Node3D>) -> Option<Self> {
        Some(Self {
            sounds: Sounds::new(root)?,
            chatter: 0.0,
            ended: false,
            stock: 0,
            scale: Scale::default(),
        })
    }

    /// Gets ready for a run, with a jingle for the way to the town.
    pub(crate) fn start(&mut self) {
        self.ended = false;
        self.sounds.play_flat(Sound::Travel);
    }

    /// Nothing but music and the clicks of a menu.
    pub(crate) fn rest(&mut self, seconds: f32, cue: Option<Cue>) {
        for index in 0..game_sim::MAX_PLAYERS {
            self.sounds.set_firing(index, 0.0, Vector3::ZERO);
        }
        for id in LoopSound::ALL {
            self.sounds.set_loop(id, 0.0);
        }
        if let Some(cue) = cue {
            self.sounds.play_flat(match cue {
                Cue::Move | Cue::Count => Sound::UiMove,
                Cue::Accept => Sound::UiAccept,
                Cue::Back => Sound::UiBack,
                Cue::Refuse => Sound::UiRefuse,
                Cue::Buy => Sound::BottlesClink,
                Cue::Reward => Sound::Upgrade,
                Cue::Fanfare => Sound::ObjectiveDone,
            });
        }
        self.sounds.update(seconds, 0.0);
    }

    pub(crate) fn draft(&mut self, cue: DraftCue) {
        self.sounds.play_flat(match cue {
            DraftCue::Move => Sound::UiMove,
            DraftCue::Pick => Sound::CardPick,
            DraftCue::Swap => Sound::CrateOpen,
            DraftCue::Refuse => Sound::UiRefuse,
        });
    }

    pub(crate) fn react(&mut self, world: &World, local: usize) {
        let near = |position: Vec2| ground(position, 1.0);
        let player = |index: usize| {
            let player = world.players().get(index);
            near(player.map_or(Vec2::ZERO, |player| player.position))
        };
        let objective = &world.mission().objective;
        let (stays, explodes) = (objective.stay_seconds > 0.0, objective.fuse_seconds > 0.0);
        for event in world.events() {
            let sound = match event {
                Event::Dashed { player: index } => Some((Sound::Dash, player(*index))),
                Event::PlayerHurt { player: index } | Event::LastStand { player: index } => {
                    Some((Sound::Hurt, player(*index)))
                }
                Event::PlayerArrived { player: index } => Some((Sound::Arrive, player(*index))),
                Event::ItemTaken {
                    player: index,
                    item: Item::Bottles(_),
                } => Some((Sound::BottlesClink, player(*index))),
                Event::ItemTaken { player: index, .. } => Some((Sound::Upgrade, player(*index))),
                Event::UrnTaken { player: index } | Event::PillsTaken { player: index } => {
                    Some((Sound::Pickup, player(*index)))
                }
                Event::PlayerDied { position, .. } => Some((Sound::Death, near(*position))),
                Event::Hit { position } => Some((Sound::HitMetal, near(*position))),
                Event::EnemyDied { .. }
                | Event::WindUp { .. }
                | Event::ArmorHit { .. }
                | Event::Crashed { .. }
                | Event::ParcelLanded { .. }
                | Event::ParcelBeeped { .. }
                | Event::GiantDied { .. }
                | Event::ChestOpened { .. }
                | Event::BagTaken { .. } => {
                    foe_sounds::report(world, event).map(|(sound, place)| (sound, near(place)))
                }
                Event::Blast { position, .. } | Event::SiteExploded { position } => {
                    Some((Sound::Explosion, near(*position)))
                }
                Event::DroppingLanded { position, .. } => {
                    Some((Sound::DroppingLand, near(*position)))
                }
                Event::Thrown { position } => Some((Sound::PhoneThrow, near(*position))),
                Event::OfferDropped { position } => Some((Sound::CrateOpen, near(*position))),
                Event::SpotUsed { kind, position } => {
                    let sound = match kind {
                        SpotKind::BusStop => Sound::PhoneRing,
                        SpotKind::Recruit => Sound::Arrive,
                        SpotKind::Target if stays => Sound::QueueGong,
                        SpotKind::Target if !explodes => Sound::BottlesClink,
                        _ => Sound::Pickup,
                    };
                    Some((sound, near(*position)))
                }
                Event::BusArrived | Event::BusLeft => {
                    Some((Sound::BusHorn, near(world.town().bus_stop())))
                }
                Event::PointTaken { player, .. } if *player == local => {
                    self.sounds.play_pitched(Sound::Point, self.scale.climb());
                    None
                }
                Event::QueueOver { position } => Some((Sound::QueueGong, near(*position))),
                Event::EpisodeBegan { .. }
                | Event::FinaleBegan
                | Event::FinaleWon
                | Event::LevelUp { .. }
                | Event::Evolved { .. }
                | Event::MagnetTaken { .. }
                | Event::PigeonCame
                | Event::JobDone
                | Event::CardsPicked
                | Event::PointTaken { .. }
                | Event::Wounded { .. } => {
                    if let Some(sound) = everywhere(event) {
                        self.sounds.play_flat(sound);
                    }
                    None
                }
                Event::Shot { .. }
                | Event::Struck { .. }
                | Event::Splash { .. }
                | Event::Zapped { .. }
                | Event::Stuck { .. }
                | Event::Caught { .. }
                | Event::Batted { .. }
                | Event::GadgetUsed { .. }
                | Event::GadgetBurst { .. }
                | Event::FireSpread { .. }
                | Event::Frenzy { .. }
                | Event::Refused { .. } => {
                    report(world, event).map(|(sound, position)| (sound, near(position)))
                }
            };
            if let Some((sound, position)) = sound {
                self.sounds.play(sound, position);
            }
        }
        self.announce(world);
    }

    /// What just began to fall, and the end.
    fn announce(&mut self, world: &World) {
        let warning = world.balance().droppings.warning_seconds;
        for dropping in world.droppings() {
            // It has just appeared.
            if dropping.fall > world.seconds_per_tick().mul_add(-1.5, warning) {
                self.sounds
                    .play(Sound::DroppingFall, ground(dropping.position, 1.0));
            }
        }
        if let Some(outcome) = world.mission().outcome.filter(|_| !self.ended) {
            self.ended = true;
            self.sounds.play_flat(match outcome {
                Outcome::Escaped { .. } => Sound::RunWon,
                Outcome::Lost => Sound::RunLost,
            });
        }
    }

    pub(crate) fn update(&mut self, world: &World, local: usize, seconds: f32) {
        self.scale.update(seconds);
        for (index, player) in world.players().iter().enumerate() {
            let position = ground(player.position, BARREL_HEIGHT);
            let motor = if weapon_id(world, index) == "minigun" {
                player.spin
            } else {
                0.0
            };
            self.sounds.set_firing(index, motor, position);
        }
        let here = world
            .players()
            .get(local)
            .map_or(Vec2::ZERO, |player| player.position);
        let volume = |position: Vec2| (1.0 - position.distance(here) / LOOP_REACH).max(0.0);
        let mission = world.mission();
        let running = mission.outcome.is_none();

        let is = |kind: usize, wanted: fn(&Attack) -> bool| {
            let stats = world.balance().enemies.get(kind);
            stats.is_some_and(|stats| wanted(&stats.attack))
        };
        let blowers = world.enemies().iter().filter(|enemy| {
            running && is(enemy.kind, |attack| matches!(attack, Attack::Blow { .. }))
        });
        let blowing = blowers
            .map(|enemy| volume(enemy.position))
            .fold(0.0, f32::max);
        self.sounds.set_loop(LoopSound::LeafBlower, blowing * 0.7);
        for (id, sound) in [("boombox", LoopSound::Boombox), ("drone", LoopSound::Drone)] {
            let closest = foe_sounds::closest(world, id, here).filter(|_| running);
            let loudness = closest.map_or(0.0, |distance| (1.0 - distance / LOOP_REACH).max(0.0));
            self.sounds.set_loop(sound, loudness);
        }

        for (id, loudness) in lasting(world, volume) {
            self.sounds.set_loop(id, loudness);
        }

        let tick = mission
            .sites()
            .filter(|site| running && matches!(site.stage, Stage::Fuse(_)))
            .map(|site| volume(site.position).max(0.25))
            .fold(0.0, f32::max);
        self.sounds.set_loop(LoopSound::BombTick, tick);

        let driving = match mission.bus {
            Bus::Coming(left) => (1.0 - left / 8.0).max(0.0),
            Bus::Waiting(_) => 1.0,
            Bus::Away => 0.0,
        };
        let engine = driving * volume(world.town().bus_stop());
        self.sounds.set_loop(LoopSound::BusEngine, engine);

        let stock = world
            .players()
            .get(local)
            .map_or(0, |player| player.arms.stock);
        if stock > self.stock && running {
            self.sounds.play_flat(Sound::GadgetReady);
        }
        self.stock = stock;

        self.chat(world, here, seconds);
        let close = world
            .enemies()
            .iter()
            .filter(|enemy| enemy.position.distance(here) < FIGHT_DISTANCE)
            .count();
        let crowd = u8::try_from(close).map_or(1.0, f32::from) / FIGHT_SIZE;
        let alarm = if mission.is_alarmed() { 0.6 } else { 0.0 };
        let tension = if running {
            crowd.max(alarm).min(1.0)
        } else {
            0.0
        };
        self.sounds.update(seconds, tension);
    }

    /// "Grandma, it's me!"
    fn chat(&mut self, world: &World, here: Vec2, seconds: f32) {
        self.chatter -= seconds;
        if self.chatter > 0.0 || world.mission().outcome.is_some() {
            return;
        }
        let throws = |kind: usize| {
            let stats = world.balance().enemies.get(kind);
            stats.is_some_and(|stats| matches!(stats.attack, Attack::Throw { .. }))
        };
        let speaker = world
            .enemies()
            .iter()
            .find(|enemy| throws(enemy.kind) && enemy.position.distance(here) < FIGHT_DISTANCE);
        if let Some(speaker) = speaker {
            self.sounds
                .play(Sound::ScammerVoice, ground(speaker.position, 1.6));
            self.chatter = random(2.5, 6.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Scale;

    #[test]
    fn coins_sound_higher_until_there_is_a_break() {
        let mut scale = Scale::default();
        let first = scale.climb();
        let second = scale.climb();
        assert!(second > first);
        for _ in 0..200 {
            assert!(scale.climb() < 2.2);
        }
        scale.update(5.0);
        assert!((scale.climb() - first).abs() < 1.0e-6);
    }
}
