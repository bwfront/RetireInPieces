//! What the player has set up: sound, picture, and controls. Progress is in `settings.rs`.

mod apply;

use godot::classes::ConfigFile;
use godot::global::Error;
use godot::prelude::*;

use crate::device::Device;

const FILE: &str = "user://options.cfg";
const SECTION: &str = "options";
/// Volumes and strengths change in steps of this many percent.
const STEP: u8 = 10;
/// The picture gets blurry below this many percent.
const LEAST_SCALE: u8 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Setting {
    Master,
    Music,
    Effects,
    Window,
    Vsync,
    Quality,
    Scale,
    Language,
    Shake,
    Rumble,
    Icons,
    Numbers,
    Amount,
}

impl Setting {
    /// In the order of the menu.
    pub(crate) const ALL: [Self; 13] = [
        Self::Master,
        Self::Music,
        Self::Effects,
        Self::Window,
        Self::Quality,
        Self::Scale,
        Self::Vsync,
        Self::Amount,
        Self::Numbers,
        Self::Language,
        Self::Icons,
        Self::Shake,
        Self::Rumble,
    ];

    /// The name in the file and in the texts.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Master => "master",
            Self::Music => "music",
            Self::Effects => "effects",
            Self::Window => "window",
            Self::Vsync => "vsync",
            Self::Quality => "quality",
            Self::Scale => "scale",
            Self::Language => "language",
            Self::Shake => "shake",
            Self::Rumble => "rumble",
            Self::Icons => "icons",
            Self::Numbers => "numbers",
            Self::Amount => "amount",
        }
    }

    /// The names of the choices, or nothing for a percentage. The first one is the default.
    pub(crate) const fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Window => &["window", "borderless", "fullscreen"],
            Self::Vsync => &["on", "off"],
            Self::Numbers => &["all", "critical", "off"],
            Self::Quality => &["high", "medium", "low"],
            Self::Language => &["auto", "en", "de"],
            Self::Icons => &["auto", "xbox", "playstation"],
            Self::Master
            | Self::Music
            | Self::Effects
            | Self::Scale
            | Self::Amount
            | Self::Shake
            | Self::Rumble => &[],
        }
    }

    const fn least(self) -> u8 {
        match self {
            Self::Scale => LEAST_SCALE,
            _ => 0,
        }
    }

    const fn usual(self) -> u8 {
        if self.choices().is_empty() { 100 } else { 0 }
    }
}

/// The value of every setting: a percentage, or the index of a choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Options {
    values: Vec<(Setting, u8)>,
}

impl Default for Options {
    fn default() -> Self {
        let values = Setting::ALL.map(|setting| (setting, setting.usual()));
        Self {
            values: values.to_vec(),
        }
    }
}

impl Options {
    pub(crate) fn get(&self, setting: Setting) -> u8 {
        let found = self.values.iter().find(|(own, _)| *own == setting);
        found.map_or_else(|| setting.usual(), |(_, value)| *value)
    }

    /// The name of the current choice.
    pub(crate) fn choice(&self, setting: Setting) -> &'static str {
        let choices = setting.choices();
        let chosen = choices.get(usize::from(self.get(setting)));
        chosen.or_else(|| choices.first()).copied().unwrap_or("")
    }

    /// A percentage as a share.
    pub(crate) fn share(&self, setting: Setting) -> f32 {
        f32::from(self.get(setting)) / 100.0
    }

    fn set(&mut self, setting: Setting, value: u8) {
        if let Some((_, own)) = self.values.iter_mut().find(|(own, _)| *own == setting) {
            *own = value;
        }
    }

    /// One step to the left (-1) or right (1). Choices start over, percentages end.
    pub(crate) fn change(&mut self, setting: Setting, steps: i8) {
        let value = self.get(setting);
        let choices = setting.choices().len();
        let next = if choices > 0 {
            let next = crate::ui::nav::cycle(usize::from(value), steps, choices);
            u8::try_from(next).unwrap_or(0)
        } else if steps < 0 {
            value.saturating_sub(STEP).max(setting.least())
        } else {
            value.saturating_add(STEP).min(100)
        };
        self.set(setting, next);
    }

    /// Sets a percentage to the step closest to a share.
    pub(crate) fn set_share(&mut self, setting: Setting, share: f32) {
        let closest = (0..=100 / STEP).map(|step| step * STEP).min_by(|a, b| {
            let gap = |value: u8| share.mul_add(-100.0, f32::from(value)).abs();
            gap(*a).total_cmp(&gap(*b))
        });
        if setting.choices().is_empty() {
            self.set(setting, closest.unwrap_or(100).max(setting.least()));
        }
    }

    /// The device whose buttons are shown, when the player holds this one.
    pub(crate) fn icons(&self, device: Device) -> Device {
        match self.choice(Setting::Icons) {
            "xbox" if device.is_controller() => Device::Xbox,
            "playstation" if device.is_controller() => Device::PlayStation,
            _ => device,
        }
    }

    /// Writes a value as it stands in the file.
    fn write(&self, setting: Setting) -> String {
        if setting.choices().is_empty() {
            self.get(setting).to_string()
        } else {
            self.choice(setting).to_owned()
        }
    }

    /// Takes over a value from the file. Anything unknown keeps the default.
    fn read(&mut self, setting: Setting, text: &str) {
        let choices = setting.choices();
        let value = if choices.is_empty() {
            let value = text.parse().ok();
            value.map(|value: u8| value.clamp(setting.least(), 100))
        } else {
            let index = choices.iter().position(|choice| *choice == text);
            index.and_then(|index| u8::try_from(index).ok())
        };
        if let Some(value) = value {
            self.set(setting, value);
        }
    }

    pub(crate) fn load() -> Self {
        let mut options = Self::default();
        let mut file = ConfigFile::new_gd();
        // The first start has no file yet.
        if file.load(FILE) != Error::OK {
            return options;
        }
        for setting in Setting::ALL {
            if file.has_section_key(SECTION, setting.id()) {
                let value = file.get_value(SECTION, setting.id());
                options.read(setting, &value.to_string());
            }
        }
        options
    }

    pub(crate) fn store(&self) {
        let mut file = ConfigFile::new_gd();
        for setting in Setting::ALL {
            let value = self.write(setting);
            file.set_value(SECTION, setting.id(), &value.to_variant());
        }
        if file.save(FILE) != Error::OK {
            godot_warn!("The options cannot be saved.");
        }
    }
}

#[cfg(test)]
mod tests;
