use std::collections::BTreeSet;
use std::path::Path;

use super::catalog::{LoopSound, Sound};
use super::mixing::{crossfade, decibels, follow, linear, motor, nearness};
use super::voices::{Request, Voices, variant};

const FRAME: f32 = 1.0 / 60.0;

const fn request(sound: Sound, loudness: f32) -> Request {
    Request {
        sound,
        loudness,
        length: 1.0,
    }
}

#[test]
fn the_catalog_and_the_folder_match() -> Result<(), std::io::Error> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../godot/assets/sounds");
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let kind = path.extension().and_then(|kind| kind.to_str());
        if let (Some("wav" | "ogg"), Some(name)) = (kind, path.file_stem()) {
            found.insert(name.to_string_lossy().into_owned());
        }
    }
    let used: BTreeSet<String> = Sound::ALL
        .into_iter()
        .flat_map(Sound::files)
        .chain(LoopSound::ALL.map(|sound| sound.file().to_owned()))
        .chain(["minigun_spin", "music_calm", "music_fight"].map(str::to_owned))
        .collect();
    assert_eq!(used, found);
    Ok(())
}

#[test]
fn sounds_are_found_by_their_number() {
    for (index, sound) in Sound::ALL.into_iter().enumerate() {
        assert_eq!(sound as usize, index);
    }
    for (index, sound) in LoopSound::ALL.into_iter().enumerate() {
        assert_eq!(sound as usize, index);
    }
}

#[test]
fn two_hundred_dying_scooters_stay_within_their_limit() {
    let mut voices = Voices::new(32);
    let mut used = BTreeSet::new();
    for _ in 0..200 {
        used.extend(voices.claim(request(Sound::Wreck, 0.5)));
        voices.advance(0.004);
    }
    assert!(used.len() > 1);
    assert!(used.len() <= Sound::Wreck.recipe().limit);
}

#[test]
fn of_two_sounds_at_once_the_louder_one_plays() {
    let mut voices = Voices::new(8);
    let first = voices.claim(request(Sound::Explosion, 0.5));
    assert!(first.is_some());
    assert_eq!(voices.claim(request(Sound::Explosion, 0.2)), None);
    assert_eq!(voices.claim(request(Sound::Explosion, 0.9)), first);
}

#[test]
fn shots_of_several_players_play_together() {
    let mut voices = Voices::new(8);
    let used: BTreeSet<_> = (0..6)
        .filter_map(|_| voices.claim(request(Sound::MinigunShot, 0.5)))
        .collect();
    assert_eq!(used.len(), 6);
}

#[test]
fn when_all_voices_are_busy_the_quietest_gives_way() {
    let mut voices = Voices::new(3);
    voices.claim(request(Sound::Hurt, 0.8));
    let quiet = voices.claim(request(Sound::HitMetal, 0.1));
    voices.claim(request(Sound::Dash, 0.6));
    assert_eq!(voices.claim(request(Sound::Wreck, 0.05)), None);
    assert_eq!(voices.claim(request(Sound::Wreck, 0.5)), quiet);
}

#[test]
fn among_equals_the_oldest_gives_way() {
    let mut voices = Voices::new(2);
    let oldest = voices.claim(request(Sound::Hurt, 0.5));
    voices.advance(0.3);
    voices.claim(request(Sound::Dash, 0.5));
    assert_eq!(voices.claim(request(Sound::Wreck, 0.5)), oldest);
}

#[test]
fn a_finished_sound_frees_its_voice() {
    let mut voices = Voices::new(1);
    assert!(voices.claim(request(Sound::Hurt, 1.0)).is_some());
    assert_eq!(voices.claim(request(Sound::Dash, 0.1)), None);
    voices.advance(1.1);
    assert!(voices.claim(request(Sound::Dash, 0.1)).is_some());
}

#[test]
fn what_nobody_hears_does_not_play() {
    let mut voices = Voices::new(4);
    let far = nearness(500.0, Sound::Wreck.recipe().reach);
    assert_eq!(voices.claim(request(Sound::Wreck, far)), None);
}

#[test]
fn variants_never_repeat() {
    for count in 2..5 {
        for last in 0..count {
            let next: BTreeSet<_> = (0..20).map(|roll| variant(last, count, roll)).collect();
            assert_eq!(next.len(), count - 1);
            assert!(!next.contains(&last));
            assert!(next.iter().all(|index| *index < count));
        }
    }
    assert_eq!(variant(0, 1, 7), 0);
    assert_eq!(variant(0, 0, 7), 0);
}

#[test]
fn fights_nearby_are_loud_and_far_ones_much_quieter() {
    let reach = Sound::Wreck.recipe().reach;
    // The camera is 17 m from the player, so 40 m down the street is about 43 m away from it.
    assert!(nearness(17.0, reach) > 0.99);
    assert!(decibels(nearness(43.0, reach)) < -9.0);
    let huge = Sound::Explosion.recipe().reach;
    assert!(nearness(43.0, huge) > nearness(43.0, reach));
}

#[test]
fn the_crossfade_keeps_its_power() {
    for step in 0..=10_u8 {
        let (calm, fight) = crossfade(f32::from(step) / 10.0);
        assert!((calm.hypot(fight) - 1.0).abs() < 1.0e-5);
    }
    assert!(crossfade(0.0).1 < 1.0e-5);
    assert!(crossfade(1.0).0 < 1.0e-5);
}

#[test]
fn the_music_rises_quickly_and_calms_down_slowly() {
    let after_a_second =
        |start: f32, tension: f32| (0..60).fold(start, |mood, _| follow(mood, tension, FRAME));
    assert!(after_a_second(0.0, 1.0) > 0.85);
    let calmer = after_a_second(1.0, 0.0);
    assert!(calmer > 0.5 && calmer < 0.95);
    assert!(follow(1.0, 9.0, FRAME) <= 1.0);
}

#[test]
fn the_motor_gets_louder_and_higher() {
    let (slow, fast) = (motor(0.2), motor(1.0));
    assert!(slow.0 < fast.0 && slow.1 < fast.1);
    assert!(motor(0.0).0 <= 0.0);
    assert!((fast.0 - 1.0).abs() < 1.0e-5 && (fast.1 - 1.0).abs() < 1.0e-5);
}

#[test]
fn decibels_and_back() {
    for volume in [0.01, 0.5, 1.0, 2.0] {
        assert!((linear(decibels(volume)) - volume).abs() < 1.0e-4);
    }
    assert!(decibels(0.0) <= -80.0);
}
