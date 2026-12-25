//! How loud the arsenal is.

use super::catalog::{Recipe, Sound};

/// The recipes of everything that weapons, gadgets, and upgrades sound like.
pub(super) const fn recipe(sound: Sound) -> Recipe {
    match sound {
        Sound::StickSwing => shot("stick_swing", 3, -7.0),
        Sound::StickHit => hit("stick_hit", 3, -4.0),
        Sound::TeethShot => shot("teeth_shot", 3, -8.0),
        Sound::TeethBite => hit("teeth_bite", 3, -7.0),
        Sound::SoupShot => shot("soup_shot", 2, -5.0),
        Sound::SoupSplat => hit("soup_splat", 2, -4.0),
        Sound::SlipperThrow => shot("slipper_throw", 2, -7.0),
        Sound::SlipperSlap => hit("slipper_slap", 2, -3.0),
        Sound::SlipperCatch => Recipe::new("slipper_catch", 0, -5.0).detune(0.05),
        Sound::TabletDrop => shot("tablet_drop", 2, -8.0),
        Sound::NeedleShot => shot("needle_shot", 3, -5.0),
        Sound::NeedlePin => hit("needle_pin", 0, -5.0),
        Sound::BudgieShot => shot("budgie_shot", 3, -7.0),
        Sound::RemoteZap => shot("remote_zap", 3, -9.0),
        Sound::FeedbackShot => shot("feedback_shot", 2, -4.0),
        Sound::StairliftShot => shot("stairlift_shot", 2, -1.0).huge(),
        Sound::GadgetThrow => Recipe::new("gadget_throw", 0, -5.0).detune(0.06),
        Sound::GadgetReady => Recipe::new("gadget_ready", 0, -5.0).crowd(1, 0.1),
        Sound::ChairsUnfold => Recipe::new("chairs_unfold", 0, -3.0).detune(0.05),
        Sound::CorkPop => Recipe::new("cork_pop", 0, -2.0).detune(0.05),
        Sound::PillAlarm => Recipe::new("pill_alarm", 0, -8.0),
        Sound::Cuckoo => Recipe::new("cuckoo", 0, -2.0),
        Sound::Siren => Recipe::new("siren", 0, -2.0).huge(),
        Sound::Bingo => Recipe::new("bingo", 0, 0.0).huge(),
        Sound::Refusal => Recipe::new("refusal", 0, 0.0).huge(),
        // The last one, `BatBack`.
        _ => Recipe::new("bat_back", 0, -1.0).detune(0.06),
    }
}

/// Several players fire in the same moment, so shots have no gap.
const fn shot(file: &'static str, variants: u8, volume: f32) -> Recipe {
    Recipe::new(file, variants, volume)
        .detune(0.06)
        .crowd(6, 0.0)
}

/// Many enemies are hit in the same moment, so only a few of them are heard.
const fn hit(file: &'static str, variants: u8, volume: f32) -> Recipe {
    Recipe::new(file, variants, volume)
        .detune(0.1)
        .crowd(4, 0.045)
}
