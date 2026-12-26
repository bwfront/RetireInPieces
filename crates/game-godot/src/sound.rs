//! Plays everything there is to hear, with a fixed number of voices.
//!
//! The sounds come from `tools/sounds/`. How loud they are in the game is decided in `catalog`.

mod arsenal;
mod catalog;
mod mixing;
mod voices;

use std::time::Duration;

use godot::classes::node::ProcessMode;
use godot::classes::{
    AudioEffectHardLimiter, AudioServer, AudioStream, AudioStreamOggVorbis, AudioStreamPlayer,
    AudioStreamPlayer3D, AudioStreamSynchronized, ResourceLoader,
};
use godot::global::randi;
use godot::prelude::*;

pub(crate) use self::catalog::{LoopSound, Sound};
use self::mixing::{FULL_VOLUME_DISTANCE, crossfade, decibels, follow, linear, motor, nearness};
use self::voices::{Request, Voices, variant};
use crate::space::{random, seconds as narrow};

const FOLDER: &str = "res://assets/sounds";
const EFFECTS: &str = "Effects";
const MUSIC: &str = "Music";
const WORLD_VOICES: usize = 32;
const FLAT_VOICES: usize = 8;
const MOST_PLAYERS: usize = 6;
/// Volume of the minigun motor at full speed, in dB, and how far it reaches, in meters.
const MOTOR_VOLUME: f32 = -7.0;
const MOTOR_REACH: f32 = 90.0;
/// The music sits below the fight, in dB.
const MUSIC_VOLUME: f32 = -8.0;
/// Both tunes have this tempo and length, see `tools/sounds/music.py`.
const BEATS_PER_MINUTE: f64 = 120.0;
const BEATS: i32 = 96;
const CEILING: f32 = -0.5;
/// Longer than the audio thread needs for one round. Without a sound card, as in the checks, Godot
/// mixes 4096 samples at once, which are 93 ms.
const LAST_ROUND: Duration = Duration::from_millis(120);

/// All variants of one sound, and which one came last.
struct Take {
    streams: Vec<(Gd<AudioStream>, f32)>,
    last: usize,
}

struct Motor {
    node: Gd<AudioStreamPlayer3D>,
    running: bool,
}

struct Ambience {
    node: Gd<AudioStreamPlayer>,
    running: bool,
}

pub(crate) struct Sounds {
    parent: Gd<Node3D>,
    takes: Vec<Take>,
    world: Vec<Gd<AudioStreamPlayer3D>>,
    world_voices: Voices,
    flat: Vec<Gd<AudioStreamPlayer>>,
    flat_voices: Voices,
    motors: Vec<Motor>,
    loops: Vec<Ambience>,
    music: Gd<AudioStreamSynchronized>,
    /// 0 is calm, 1 is a fight. Follows the tension.
    mood: f32,
    /// Where the camera is, once known.
    ears: Option<Vector3>,
}

/// Finds a sound by name. `build.py` picks the file type by length.
fn stream(name: &str) -> Option<Gd<AudioStream>> {
    let path = ["wav", "ogg"]
        .map(|kind| format!("{FOLDER}/{name}.{kind}"))
        .into_iter()
        .find(|path| ResourceLoader::singleton().exists(path))?;
    try_load::<AudioStream>(&path).ok()
}

fn song(name: &str) -> Option<Gd<AudioStream>> {
    let mut song = stream(name)?.try_cast::<AudioStreamOggVorbis>().ok()?;
    song.set_loop(true);
    song.set_bpm(BEATS_PER_MINUTE);
    song.set_beat_count(BEATS);
    Some(song.upcast())
}

fn ensure_bus(name: &str) {
    let mut server = AudioServer::singleton();
    if server.get_bus_index(name) < 0 {
        server.add_bus();
        let index = server.get_bus_count() - 1;
        server.set_bus_name(index, name);
        server.set_bus_send(index, "Master");
    }
}

/// Keeps many explosions at once from clipping.
fn ensure_limiter() {
    let mut server = AudioServer::singleton();
    let exists = (0..server.get_bus_effect_count(0))
        .filter_map(|index| server.get_bus_effect(0, index))
        .any(|effect| effect.try_cast::<AudioEffectHardLimiter>().is_ok());
    if !exists {
        let mut limiter = AudioEffectHardLimiter::new_gd();
        limiter.set_ceiling_db(CEILING);
        server.add_bus_effect(0, &limiter);
    }
}

fn world_player(parent: &mut Gd<Node3D>, reach: f32) -> Gd<AudioStreamPlayer3D> {
    let mut node = AudioStreamPlayer3D::new_alloc();
    node.set_bus(EFFECTS);
    node.set_unit_size(FULL_VOLUME_DISTANCE);
    node.set_max_distance(reach);
    // No areas change the sound, so do not search for them.
    node.set_area_mask(0);
    parent.add_child(&node);
    node
}

/// A player that also works while the game is paused.
fn flat_player(parent: &mut Gd<Node3D>, bus: &str) -> Gd<AudioStreamPlayer> {
    let mut node = AudioStreamPlayer::new_alloc();
    node.set_bus(bus);
    node.set_process_mode(ProcessMode::ALWAYS);
    parent.add_child(&node);
    node
}

impl Take {
    fn new(sound: Sound) -> Option<Self> {
        let streams = sound
            .files()
            .map(|name| {
                let stream = stream(&name)?;
                let length = narrow(stream.get_length());
                Some((stream, length))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self { streams, last: 0 })
    }

    fn next(&mut self) -> Option<&(Gd<AudioStream>, f32)> {
        let roll = usize::try_from(randi()).unwrap_or_default();
        self.last = variant(self.last, self.streams.len(), roll);
        self.streams.get(self.last)
    }
}

impl Sounds {
    /// Loads everything and starts the music, or returns `None` when a file is missing. The nodes
    /// become children of `parent` and disappear with it.
    pub(crate) fn new(parent: &mut Gd<Node3D>) -> Option<Self> {
        ensure_bus(MUSIC);
        ensure_bus(EFFECTS);
        ensure_limiter();
        let takes = Sound::ALL
            .into_iter()
            .map(Take::new)
            .collect::<Option<Vec<_>>>()?;
        let spin = stream("minigun_spin")?;
        let calm = song("music_calm")?;
        let fight = song("music_fight")?;
        let loop_streams = LoopSound::ALL
            .into_iter()
            .map(|sound| stream(sound.file()))
            .collect::<Option<Vec<_>>>()?;

        // Everything is there, so the nodes can follow.
        let motors = (0..MOST_PLAYERS)
            .map(|_| {
                let mut node = world_player(parent, MOTOR_REACH);
                node.set_stream(&spin);
                Motor {
                    node,
                    running: false,
                }
            })
            .collect();
        let loops = loop_streams
            .iter()
            .map(|stream| {
                let mut node = flat_player(parent, EFFECTS);
                node.set_process_mode(ProcessMode::INHERIT);
                node.set_stream(stream);
                Ambience {
                    node,
                    running: false,
                }
            })
            .collect();
        let mut music = AudioStreamSynchronized::new_gd();
        music.set_stream_count(2);
        music.set_sync_stream(0, &calm);
        music.set_sync_stream(1, &fight);
        let mut sounds = Self {
            takes,
            world: (0..WORLD_VOICES)
                .map(|_| world_player(parent, MOTOR_REACH))
                .collect(),
            world_voices: Voices::new(WORLD_VOICES),
            flat: (0..FLAT_VOICES)
                .map(|_| flat_player(parent, EFFECTS))
                .collect(),
            flat_voices: Voices::new(FLAT_VOICES),
            motors,
            loops,
            music,
            mood: 0.0,
            ears: None,
            parent: parent.clone(),
        };
        sounds.mix_music();
        let mut band = flat_player(parent, MUSIC);
        band.set_volume_db(MUSIC_VOLUME);
        band.set_stream(&sounds.music);
        band.play();
        Some(sounds)
    }

    /// Plays a sound at a place in the world. Too many of the same kind, or too far away ones, are
    /// left out.
    pub(crate) fn play(&mut self, sound: Sound, position: Vector3) {
        let recipe = sound.recipe();
        let distance = self.ears.map_or(0.0, |ears| ears.distance_to(position));
        let loudness = linear(recipe.volume) * nearness(distance, recipe.reach);
        let Some((stream, length)) = self.takes.get_mut(sound as usize).and_then(Take::next) else {
            return;
        };
        let pitch = random(1.0 - recipe.detune, 1.0 + recipe.detune);
        let request = Request {
            sound,
            loudness,
            length: length / pitch,
        };
        let voice = self.world_voices.claim(request);
        let Some(node) = voice.and_then(|index| self.world.get_mut(index)) else {
            return;
        };
        node.set_stream(stream);
        node.set_volume_db(recipe.volume);
        node.set_pitch_scale(pitch);
        node.set_max_distance(recipe.reach);
        node.set_position(position);
        node.play();
    }

    /// Plays a sound without a place, for menus and jingles.
    pub(crate) fn play_flat(&mut self, sound: Sound) {
        self.play_pitched(sound, 1.0);
    }

    /// The same, higher or lower than usual.
    pub(crate) fn play_pitched(&mut self, sound: Sound, tune: f32) {
        let recipe = sound.recipe();
        let Some((stream, length)) = self.takes.get_mut(sound as usize).and_then(Take::next) else {
            return;
        };
        let pitch = tune * random(1.0 - recipe.detune, 1.0 + recipe.detune);
        let request = Request {
            sound,
            loudness: linear(recipe.volume),
            length: length / pitch,
        };
        let voice = self.flat_voices.claim(request);
        let Some(node) = voice.and_then(|index| self.flat.get_mut(index)) else {
            return;
        };
        node.set_stream(stream);
        node.set_volume_db(recipe.volume);
        node.set_pitch_scale(pitch);
        node.play();
    }

    /// The motor of a player's minigun. `spin` goes from 0 (stands still, silent) to 1 (full speed).
    pub(crate) fn set_firing(&mut self, player: usize, spin: f32, position: Vector3) {
        let Some(entry) = self.motors.get_mut(player) else {
            return;
        };
        let running = spin > 0.01;
        if running {
            let (volume, pitch) = motor(spin);
            entry.node.set_position(position);
            entry.node.set_volume_db(MOTOR_VOLUME + decibels(volume));
            entry.node.set_pitch_scale(pitch);
        }
        if running && !entry.running {
            entry.node.play();
        } else if entry.running && !running {
            entry.node.stop();
        }
        entry.running = running;
    }

    /// A lasting sound without a place. `volume` goes from 0 (off) to 1.
    pub(crate) fn set_loop(&mut self, id: LoopSound, volume: f32) {
        let Some(entry) = self.loops.get_mut(id as usize) else {
            return;
        };
        let running = volume > 0.001;
        if running {
            let volume = id.volume() + decibels(volume.min(1.0));
            entry.node.set_volume_db(volume);
        }
        if running && !entry.running {
            entry.node.play();
        } else if entry.running && !running {
            entry.node.stop();
        }
        entry.running = running;
    }

    /// Call this once per frame. `tension` goes from 0 (calm music) to 1 (fight music).
    pub(crate) fn update(&mut self, seconds: f32, tension: f32) {
        self.world_voices.advance(seconds);
        self.flat_voices.advance(seconds);
        self.ears = self
            .parent
            .get_viewport()
            .and_then(|viewport| viewport.get_camera_3d())
            .map(|camera| camera.get_global_position());
        self.mood = follow(self.mood, tension, seconds);
        self.mix_music();
    }

    fn mix_music(&mut self) {
        let (calm, fight) = crossfade(self.mood);
        self.music.set_sync_stream_volume(0, decibels(calm));
        self.music.set_sync_stream_volume(1, decibels(fight));
    }
}

impl Drop for Sounds {
    /// Godot lets go of a sound only when the audio thread has faded it out. Without this moment,
    /// quitting with music on reports resources that are still in use.
    fn drop(&mut self) {
        std::thread::sleep(LAST_ROUND);
    }
}

#[cfg(test)]
mod tests;
