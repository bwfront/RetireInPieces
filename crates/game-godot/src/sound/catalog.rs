//! All sounds and how they behave in the game.

use super::arsenal;

/// How far most sounds reach, in meters from the camera, and how far the huge ones do.
const NEAR: f32 = 90.0;
const FAR: f32 = 170.0;

/// Sounds that play once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sound {
    MinigunShot,
    ShotgunShot,
    FireworksLaunch,
    BowlingShot,
    BowlingStrike,
    QueueGong,
    BottlesClink,
    Travel,
    HitMetal,
    Wreck,
    Explosion,
    Dash,
    Hurt,
    Death,
    Arrive,
    /// Takes as long as a dropping needs to come down.
    DroppingFall,
    DroppingLand,
    PigeonCoo,
    ScammerVoice,
    PhoneRing,
    PhoneThrow,
    Pickup,
    Upgrade,
    CrateOpen,
    BusHorn,
    ObjectiveDone,
    RunLost,
    RunWon,
    UiMove,
    UiAccept,
    ArmorClang,
    DogBark,
    DogWhimper,
    TireSqueal,
    CarCrash,
    ParcelLand,
    ParcelBeep,
    Feathers,
    Topple,
    WaveHorn,
    StickSwing,
    StickHit,
    TeethShot,
    TeethBite,
    SoupShot,
    SoupSplat,
    SlipperThrow,
    SlipperSlap,
    SlipperCatch,
    TabletDrop,
    NeedleShot,
    NeedlePin,
    BudgieShot,
    RemoteZap,
    FeedbackShot,
    StairliftShot,
    GadgetThrow,
    GadgetReady,
    ChairsUnfold,
    CorkPop,
    PillAlarm,
    Cuckoo,
    Siren,
    Bingo,
    Refusal,
    BatBack,
    UiBack,
    UiRefuse,
    Point,
    Magnet,
    LevelUp,
    CardPick,
    Evolve,
    Combo,
}

/// Sounds that last until somebody turns them off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopSound {
    LeafBlower,
    BombTick,
    BusEngine,
    Washer,
    Boombox,
    Drone,
    Flame,
    Charge,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Recipe {
    pub(super) file: &'static str,
    /// Number of files that end in `_1`, `_2`, and so on, or 0 for a single file without a number.
    pub(super) variants: u8,
    /// In dB.
    pub(super) volume: f32,
    /// Largest random change of the pitch: 0.05 is 5 % up or down.
    pub(super) detune: f32,
    /// How many may play at once.
    pub(super) limit: usize,
    /// Seconds before the next one may start.
    pub(super) gap: f32,
    pub(super) reach: f32,
}

impl Recipe {
    pub(super) const fn new(file: &'static str, variants: u8, volume: f32) -> Self {
        Self {
            file,
            variants,
            volume,
            detune: 0.0,
            limit: 2,
            gap: 0.05,
            reach: NEAR,
        }
    }

    pub(super) const fn detune(self, detune: f32) -> Self {
        Self { detune, ..self }
    }

    pub(super) const fn crowd(self, limit: usize, gap: f32) -> Self {
        Self { limit, gap, ..self }
    }

    pub(super) const fn huge(self) -> Self {
        Self { reach: FAR, ..self }
    }
}

impl Sound {
    /// In the order of the enum.
    pub(super) const ALL: [Self; 74] = [
        Self::MinigunShot,
        Self::ShotgunShot,
        Self::FireworksLaunch,
        Self::BowlingShot,
        Self::BowlingStrike,
        Self::QueueGong,
        Self::BottlesClink,
        Self::Travel,
        Self::HitMetal,
        Self::Wreck,
        Self::Explosion,
        Self::Dash,
        Self::Hurt,
        Self::Death,
        Self::Arrive,
        Self::DroppingFall,
        Self::DroppingLand,
        Self::PigeonCoo,
        Self::ScammerVoice,
        Self::PhoneRing,
        Self::PhoneThrow,
        Self::Pickup,
        Self::Upgrade,
        Self::CrateOpen,
        Self::BusHorn,
        Self::ObjectiveDone,
        Self::RunLost,
        Self::RunWon,
        Self::UiMove,
        Self::UiAccept,
        Self::ArmorClang,
        Self::DogBark,
        Self::DogWhimper,
        Self::TireSqueal,
        Self::CarCrash,
        Self::ParcelLand,
        Self::ParcelBeep,
        Self::Feathers,
        Self::Topple,
        Self::WaveHorn,
        Self::StickSwing,
        Self::StickHit,
        Self::TeethShot,
        Self::TeethBite,
        Self::SoupShot,
        Self::SoupSplat,
        Self::SlipperThrow,
        Self::SlipperSlap,
        Self::SlipperCatch,
        Self::TabletDrop,
        Self::NeedleShot,
        Self::NeedlePin,
        Self::BudgieShot,
        Self::RemoteZap,
        Self::FeedbackShot,
        Self::StairliftShot,
        Self::GadgetThrow,
        Self::GadgetReady,
        Self::ChairsUnfold,
        Self::CorkPop,
        Self::PillAlarm,
        Self::Cuckoo,
        Self::Siren,
        Self::Bingo,
        Self::Refusal,
        Self::BatBack,
        Self::UiBack,
        Self::UiRefuse,
        Self::Point,
        Self::Magnet,
        Self::LevelUp,
        Self::CardPick,
        Self::Evolve,
        Self::Combo,
    ];

    pub(super) const fn recipe(self) -> Recipe {
        match self {
            // Several players fire in the same moment, so shots have no gap.
            Self::MinigunShot => Recipe::new("minigun_shot", 3, -8.0)
                .detune(0.04)
                .crowd(9, 0.0),
            Self::ShotgunShot => Recipe::new("shotgun_shot", 3, -4.0)
                .detune(0.05)
                .crowd(6, 0.0),
            Self::FireworksLaunch => Recipe::new("fireworks_launch", 3, -6.0)
                .detune(0.08)
                .crowd(6, 0.0),
            Self::BowlingShot => Recipe::new("bowling_shot", 3, -4.0)
                .detune(0.05)
                .crowd(6, 0.0),
            Self::BowlingStrike => Recipe::new("bowling_strike", 3, -6.0)
                .detune(0.08)
                .crowd(4, 0.07),
            Self::QueueGong => Recipe::new("queue_gong", 0, -2.0).crowd(1, 1.0).huge(),
            Self::BottlesClink => Recipe::new("bottles_clink", 3, -3.0).detune(0.05),
            Self::Travel => Recipe::new("travel", 0, -2.0).crowd(1, 1.0),
            Self::HitMetal => Recipe::new("hit_metal", 3, -9.0)
                .detune(0.12)
                .crowd(4, 0.035),
            Self::Wreck => Recipe::new("wreck", 3, -5.0).detune(0.1).crowd(4, 0.06),
            Self::Explosion => Recipe::new("explosion", 2, -2.0)
                .detune(0.08)
                .crowd(4, 0.08)
                .huge(),
            Self::Dash => Recipe::new("dash", 0, -7.0).detune(0.05).crowd(4, 0.03),
            Self::Hurt => Recipe::new("hurt", 3, -3.0).detune(0.06).crowd(3, 0.25),
            Self::Death => Recipe::new("death", 0, -1.0).crowd(2, 0.2),
            Self::Arrive => Recipe::new("arrive", 0, -4.0).crowd(3, 0.1),
            Self::DroppingFall => Recipe::new("dropping_fall", 0, -7.0)
                .detune(0.03)
                .crowd(4, 0.08)
                .huge(),
            Self::DroppingLand => Recipe::new("dropping_land", 0, -2.0)
                .detune(0.08)
                .crowd(4, 0.06)
                .huge(),
            Self::PigeonCoo => Recipe::new("pigeon_coo", 0, 0.0)
                .detune(0.05)
                .crowd(1, 1.0)
                .huge(),
            Self::ScammerVoice => Recipe::new("scammer_voice", 3, -6.0)
                .detune(0.1)
                .crowd(3, 0.3),
            Self::PhoneRing => Recipe::new("phone_ring", 0, -7.0)
                .detune(0.04)
                .crowd(2, 0.3),
            Self::PhoneThrow => Recipe::new("phone_throw", 0, -6.0)
                .detune(0.1)
                .crowd(3, 0.06),
            Self::Pickup => Recipe::new("pickup", 0, -4.0).detune(0.02).crowd(3, 0.05),
            Self::Upgrade => Recipe::new("upgrade", 0, -2.0),
            Self::CrateOpen => Recipe::new("crate_open", 0, -3.0).detune(0.05),
            Self::BusHorn => Recipe::new("bus_horn", 0, -1.0).crowd(1, 0.3).huge(),
            Self::ObjectiveDone => Recipe::new("objective_done", 0, -1.0).crowd(1, 0.3),
            Self::RunLost => Recipe::new("run_lost", 0, 0.0).crowd(1, 1.0),
            Self::RunWon => Recipe::new("run_won", 0, 0.0).crowd(1, 1.0),
            Self::UiMove => Recipe::new("ui_move", 0, 0.0).detune(0.02).crowd(3, 0.02),
            Self::UiAccept => Recipe::new("ui_accept", 0, -2.0).crowd(2, 0.03),
            Self::ArmorClang => Recipe::new("armor_clang", 3, -7.0)
                .detune(0.08)
                .crowd(3, 0.06),
            Self::DogBark => Recipe::new("dog_bark", 2, -3.0).detune(0.12).crowd(3, 0.15),
            Self::DogWhimper => Recipe::new("dog_whimper", 0, -5.0)
                .detune(0.1)
                .crowd(2, 0.2),
            Self::TireSqueal => Recipe::new("tire_squeal", 0, -1.0)
                .detune(0.04)
                .crowd(2, 0.3)
                .huge(),
            Self::CarCrash => Recipe::new("car_crash", 0, 0.0)
                .detune(0.05)
                .crowd(2, 0.2)
                .huge(),
            Self::ParcelLand => Recipe::new("parcel_land", 0, -6.0)
                .detune(0.1)
                .crowd(3, 0.06),
            Self::ParcelBeep => Recipe::new("parcel_beep", 0, -2.0).crowd(3, 0.08),
            Self::Feathers => Recipe::new("feathers", 2, -7.0).detune(0.15).crowd(4, 0.05),
            Self::Topple => Recipe::new("topple", 4, -6.0).detune(0.12).crowd(4, 0.08),
            Self::WaveHorn => Recipe::new("wave_horn", 0, -3.0).crowd(1, 2.0).huge(),
            Self::UiBack => Recipe::new("ui_back", 0, -2.0).crowd(2, 0.03),
            Self::UiRefuse => Recipe::new("ui_refuse", 0, -3.0).crowd(1, 0.1),
            Self::Point => Recipe::new("point", 0, -6.0).crowd(6, 0.02),
            Self::Magnet => Recipe::new("magnet", 0, -2.0).crowd(1, 0.5),
            Self::LevelUp => Recipe::new("level_up", 0, 0.0).crowd(1, 0.2),
            Self::CardPick => Recipe::new("card_pick", 0, -1.0).crowd(1, 0.1),
            Self::Evolve => Recipe::new("evolve", 0, 1.0).crowd(1, 0.5),
            Self::Combo => Recipe::new("combo", 0, -4.0).crowd(2, 0.1),
            _ => arsenal::recipe(self),
        }
    }

    /// File names without the ending.
    pub(super) fn files(self) -> impl Iterator<Item = String> {
        let Recipe { file, variants, .. } = self.recipe();
        let first = u8::from(variants > 0);
        (first..=variants).map(move |number| {
            if number == 0 {
                file.to_owned()
            } else {
                format!("{file}_{number}")
            }
        })
    }
}

impl LoopSound {
    /// In the order of the enum.
    pub(crate) const ALL: [Self; 8] = [
        Self::LeafBlower,
        Self::BombTick,
        Self::BusEngine,
        Self::Washer,
        Self::Boombox,
        Self::Drone,
        Self::Flame,
        Self::Charge,
    ];

    pub(super) const fn file(self) -> &'static str {
        match self {
            Self::LeafBlower => "leaf_blower",
            Self::BombTick => "bomb_tick",
            Self::BusEngine => "bus_engine",
            Self::Washer => "washer_loop",
            Self::Boombox => "boombox_loop",
            Self::Drone => "drone_loop",
            Self::Flame => "flame_loop",
            Self::Charge => "charge_loop",
        }
    }

    /// At full volume, in dB.
    pub(super) const fn volume(self) -> f32 {
        match self {
            Self::LeafBlower | Self::Washer => -7.0,
            Self::BombTick => -1.0,
            Self::BusEngine | Self::Boombox | Self::Flame => -4.0,
            Self::Charge => -9.0,
            Self::Drone => -10.0,
        }
    }
}
