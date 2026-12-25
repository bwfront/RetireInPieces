//! Which device the player used last, so that texts name the right buttons.

use godot::classes::{
    Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey,
    InputEventMouseButton, InputEventMouseMotion, TranslationServer,
};
use godot::prelude::*;

/// Worn sticks drift, and a rumbling controller shakes the table with the mouse on it.
const DECISIVE_STICK: f32 = 0.5;
const DECISIVE_MOUSE_PIXELS: f32 = 3.0;

/// Texts write these in braces, and `button.<device>.<name>` holds what stands there.
const BUTTONS: [&str; 8] = [
    "move", "aim", "fire", "dash", "gadget", "use", "choose", "confirm",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Device {
    Controller,
    Keyboard,
}

fn is<T: Inherits<InputEvent>>(event: &Gd<InputEvent>) -> bool {
    event.clone().try_cast::<T>().is_ok()
}

fn insert(template: &str, name_of: impl Fn(&str) -> String) -> String {
    let mut text = template.to_owned();
    for button in BUTTONS {
        let placeholder = format!("{{{button}}}");
        if text.contains(&placeholder) {
            text = text.replace(&placeholder, &name_of(button));
        }
    }
    text
}

impl Device {
    /// The best guess before the first input.
    pub(crate) fn connected() -> Self {
        if Input::singleton().get_connected_joypads().is_empty() {
            Self::Keyboard
        } else {
            Self::Controller
        }
    }

    /// The device behind an input, unless it may have moved by accident.
    pub(crate) fn behind(event: &Gd<InputEvent>) -> Option<Self> {
        if is::<InputEventJoypadButton>(event) {
            return Some(Self::Controller);
        }
        if is::<InputEventKey>(event) || is::<InputEventMouseButton>(event) {
            return Some(Self::Keyboard);
        }
        if let Ok(stick) = event.clone().try_cast::<InputEventJoypadMotion>() {
            return (stick.get_axis_value().abs() > DECISIVE_STICK).then_some(Self::Controller);
        }
        let mouse = event.clone().try_cast::<InputEventMouseMotion>().ok()?;
        (mouse.get_relative().length() > DECISIVE_MOUSE_PIXELS).then_some(Self::Keyboard)
    }

    fn key(self, button: &str) -> String {
        let device = match self {
            Self::Controller => "controller",
            Self::Keyboard => "keyboard",
        };
        format!("button.{device}.{button}")
    }

    /// Fills in the buttons of a translated text: "Hold {use}" becomes "Hold X" or "Hold E".
    pub(crate) fn name_buttons(self, text: &GString) -> GString {
        let translations = TranslationServer::singleton();
        let text = insert(&text.to_string(), |button| {
            translations.translate(&self.key(button)).to_string()
        });
        GString::from(text.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::{BUTTONS, Device, insert};

    #[test]
    fn only_buttons_are_filled_in() {
        let text = insert("Hold {use}, {n} s left. {use}!", str::to_uppercase);
        assert_eq!(text, "Hold USE, {n} s left. USE!");
    }

    /// These keys are put together from parts, so the guard cannot see them.
    #[test]
    fn every_button_has_a_name_on_every_device() {
        for texts in [
            include_str!("../../../godot/translations/en.po"),
            include_str!("../../../godot/translations/de.po"),
        ] {
            for device in [Device::Controller, Device::Keyboard] {
                for button in BUTTONS {
                    let key = device.key(button);
                    assert!(texts.contains(&format!("\"{key}\"")), "{key}");
                }
            }
        }
    }
}
