//! Which device the player used last, so that texts show the right buttons.

use godot::classes::{
    Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey,
    InputEventMouseButton, InputEventMouseMotion,
};
use godot::prelude::*;

/// Worn sticks drift, and a rumbling controller shakes the table with the mouse on it.
const DECISIVE_STICK: f32 = 0.5;
const DECISIVE_MOUSE_PIXELS: f32 = 3.0;

/// Parts of the names of controllers from Sony, in lower case.
const SONY: [&str; 8] = [
    "playstation",
    "dualsense",
    "dualshock",
    "sony",
    "ps3",
    "ps4",
    "ps5",
    // The name of the PS4 controller without a special driver.
    "wireless controller",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Device {
    /// Every controller that is not from Sony.
    Xbox,
    PlayStation,
    Keyboard,
}

fn is<T: Inherits<InputEvent>>(event: &Gd<InputEvent>) -> bool {
    event.clone().try_cast::<T>().is_ok()
}

/// The icons that fit to a controller with this name.
fn family(name: &str) -> Device {
    let name = name.to_lowercase();
    if name.contains("xbox") || name.contains("x-box") {
        return Device::Xbox;
    }
    if SONY.iter().any(|part| name.contains(part)) {
        Device::PlayStation
    } else {
        Device::Xbox
    }
}

impl Device {
    fn controller(id: i32) -> Self {
        family(&Input::singleton().get_joy_name(id).to_string())
    }

    /// The best guess before the first input.
    pub(crate) fn connected() -> Self {
        let joypads = Input::singleton().get_connected_joypads();
        let first = joypads.iter_shared().next();
        first.map_or(Self::Keyboard, |id| {
            Self::controller(i32::try_from(id).unwrap_or_default())
        })
    }

    pub(crate) fn is_controller(self) -> bool {
        self != Self::Keyboard
    }

    /// The device behind an input, unless it may have moved by accident.
    pub(crate) fn behind(event: &Gd<InputEvent>) -> Option<Self> {
        if is::<InputEventJoypadButton>(event) {
            return Some(Self::controller(event.get_device()));
        }
        if is::<InputEventKey>(event) || is::<InputEventMouseButton>(event) {
            return Some(Self::Keyboard);
        }
        if let Ok(stick) = event.clone().try_cast::<InputEventJoypadMotion>() {
            let decisive = stick.get_axis_value().abs() > DECISIVE_STICK;
            return decisive.then(|| Self::controller(event.get_device()));
        }
        let mouse = event.clone().try_cast::<InputEventMouseMotion>().ok()?;
        (mouse.get_relative().length() > DECISIVE_MOUSE_PIXELS).then_some(Self::Keyboard)
    }
}

#[cfg(test)]
mod tests {
    use super::{Device, family};

    #[test]
    fn controllers_get_their_own_icons() {
        for name in [
            "PS5 Controller",
            "Sony DualSense",
            "Wireless Controller",
            "Sony Interactive Entertainment DualSense Wireless Controller",
        ] {
            assert_eq!(family(name), Device::PlayStation, "{name}");
        }
        for name in [
            "Xbox Series X Controller",
            "Xbox Wireless Controller",
            "8BitDo Ultimate",
            "",
        ] {
            assert_eq!(family(name), Device::Xbox, "{name}");
        }
    }
}
