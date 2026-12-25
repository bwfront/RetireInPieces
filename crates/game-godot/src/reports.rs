//! What the arsenal sounds like: shots, hits, and gadgets.

use game_sim::{Event, Player, Vec2, World};

use crate::sound::{LoopSound, Sound};

/// The sound of a single shot. Some weapons have a lasting sound instead.
fn shot(weapon: &str) -> Option<Sound> {
    match weapon {
        "washer" | "flame" => None,
        "shotgun" => Some(Sound::ShotgunShot),
        "fireworks" => Some(Sound::FireworksLaunch),
        "bowling" => Some(Sound::BowlingShot),
        "walking_stick" => Some(Sound::StickSwing),
        "teeth" => Some(Sound::TeethShot),
        "soup" => Some(Sound::SoupShot),
        "slipper" => Some(Sound::SlipperThrow),
        "mines" => Some(Sound::TabletDrop),
        "needles" => Some(Sound::NeedleShot),
        "budgies" => Some(Sound::BudgieShot),
        "remote" => Some(Sound::RemoteZap),
        "feedback" => Some(Sound::FeedbackShot),
        "stairlift" => Some(Sound::StairliftShot),
        _ => Some(Sound::MinigunShot),
    }
}

/// What it sounds like when somebody is hit. Water and fire are loud enough already.
fn strike(weapon: &str) -> Option<Sound> {
    match weapon {
        "washer" | "flame" => None,
        "bowling" | "stairlift" => Some(Sound::BowlingStrike),
        "walking_stick" => Some(Sound::StickHit),
        "teeth" | "budgies" => Some(Sound::TeethBite),
        "slipper" => Some(Sound::SlipperSlap),
        _ => Some(Sound::HitMetal),
    }
}

/// The sound of an event of the arsenal, and where it comes from.
pub(crate) fn report(world: &World, event: &Event) -> Option<(Sound, Vec2)> {
    let place = |player: usize| {
        let player = world.players().get(player);
        player.map_or(Vec2::ZERO, |player| player.position)
    };
    let id = |weapon: usize| {
        let weapon = world.balance().weapons.get(weapon);
        weapon.map_or("", |weapon| weapon.id.as_str())
    };
    match event {
        Event::Shot { player, weapon, .. } => Some((shot(id(*weapon))?, place(*player))),
        Event::Struck {
            weapon, position, ..
        } => Some((strike(id(*weapon))?, *position)),
        Event::Splash {
            weapon, position, ..
        } => {
            let wet = matches!(id(*weapon), "soup" | "mines");
            let sound = if wet {
                Sound::SoupSplat
            } else {
                Sound::Explosion
            };
            Some((sound, *position))
        }
        Event::Zapped { to, .. } => Some((Sound::RemoteZap, *to)),
        Event::Stuck { position, .. } => Some((Sound::NeedlePin, *position)),
        Event::Caught { player } => Some((Sound::SlipperCatch, place(*player))),
        Event::Batted { position } => Some((Sound::BatBack, *position)),
        Event::GadgetUsed { player, gadget } => {
            let stats = world.balance().gadgets.get(*gadget)?;
            let sound = if stats.wall_length > 0.0 {
                Sound::ChairsUnfold
            } else if stats.lure_radius > 0.0 {
                Sound::PillAlarm
            } else if stats.drive.is_some() {
                Sound::Siren
            } else {
                Sound::GadgetThrow
            };
            Some((sound, place(*player)))
        }
        Event::GadgetBurst {
            gadget, position, ..
        } => {
            let stats = world.balance().gadgets.get(*gadget)?;
            // Whatever explodes is heard anyway.
            if stats.heal > 0.0 {
                Some((Sound::CorkPop, *position))
            } else if stats.stun_seconds > 0.0 {
                Some((Sound::Cuckoo, *position))
            } else {
                None
            }
        }
        Event::Frenzy { player } => Some((Sound::Bingo, place(*player))),
        Event::Refused { player } => Some((Sound::Refusal, place(*player))),
        _ => None,
    }
}

/// How loud the lasting sounds are. `volume` depends on the distance.
pub(crate) fn lasting(
    world: &World,
    volume: impl Fn(Vec2) -> f32,
) -> impl Iterator<Item = (LoopSound, f32)> {
    let running = world.mission().outcome.is_none();
    let loudest = |share: fn(&Player) -> f32| {
        let players = world
            .players()
            .iter()
            .filter(|player| running && player.is_alive());
        players
            .map(|player| share(player) * volume(player.position))
            .fold(0.0, f32::max)
    };
    let washing = loudest(|player| on(player.firing && player.loadout.weapon.id == "washer"));
    let burning = loudest(|player| on(player.firing && player.loadout.weapon.id == "flame"));
    let charging = loudest(|player| charge(player));
    [
        (LoopSound::Washer, washing),
        (LoopSound::Flame, burning),
        (LoopSound::Charge, charging),
    ]
    .into_iter()
}

/// How far the first weapon is charged that needs it.
pub(crate) fn charge(player: &Player) -> f32 {
    player.guns.iter().map(|gun| gun.charge).fold(0.0, f32::max)
}

const fn on(value: bool) -> f32 {
    if value { 1.0 } else { 0.0 }
}
