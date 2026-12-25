//! Controller first, with keyboard and mouse as an alternative.

use game_sim::{Input as Wish, Vec2};
use godot::classes::{
    Camera3D, Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey,
    InputEventMouseButton, InputMap,
};
use godot::global::{JoyAxis, JoyButton, Key, MouseButton};
use godot::prelude::*;

use crate::device::Device;
use crate::draft::KEYS;
use crate::space::ground;

const STICK_DEADZONE: f32 = 0.2;
const TRIGGER_DEADZONE: f32 = 0.3;
/// Godot's number for "every controller".
const ANY_DEVICE: i32 = -1;

fn axis(axis: JoyAxis, direction: f32) -> Gd<InputEvent> {
    let mut event = InputEventJoypadMotion::new_gd();
    event.set_device(ANY_DEVICE);
    event.set_axis(axis);
    event.set_axis_value(direction);
    event.upcast()
}

fn button(button: JoyButton) -> Gd<InputEvent> {
    let mut event = InputEventJoypadButton::new_gd();
    event.set_device(ANY_DEVICE);
    event.set_button_index(button);
    event.upcast()
}

fn key(key: Key) -> Gd<InputEvent> {
    let mut event = InputEventKey::new_gd();
    // Physical keys stay in place on every keyboard layout.
    event.set_physical_keycode(key);
    event.upcast()
}

fn mouse(button: MouseButton) -> Gd<InputEvent> {
    let mut event = InputEventMouseButton::new_gd();
    event.set_button_index(button);
    event.upcast()
}

/// Creates an action, unless the scene has started for the second time.
fn add(name: &str, deadzone: f32, events: Vec<Gd<InputEvent>>) {
    let mut map = InputMap::singleton();
    if map.has_action(name) {
        return;
    }
    map.add_action_ex(name).deadzone(deadzone).done();
    for event in events {
        map.action_add_event(name, &event);
    }
}

/// The buttons in menus. A direction is a stick, the directional pad, or a key.
fn register_menus() {
    for (name, stick_axis, side, pad, keys) in [
        (
            "menu_left",
            JoyAxis::LEFT_X,
            -1.0,
            JoyButton::DPAD_LEFT,
            [Key::LEFT, Key::A],
        ),
        (
            "menu_right",
            JoyAxis::LEFT_X,
            1.0,
            JoyButton::DPAD_RIGHT,
            [Key::RIGHT, Key::D],
        ),
        (
            "menu_up",
            JoyAxis::LEFT_Y,
            -1.0,
            JoyButton::DPAD_UP,
            [Key::UP, Key::W],
        ),
        (
            "menu_down",
            JoyAxis::LEFT_Y,
            1.0,
            JoyButton::DPAD_DOWN,
            [Key::DOWN, Key::S],
        ),
    ] {
        let [arrow, letter] = keys;
        let events = vec![axis(stick_axis, side), button(pad), key(arrow), key(letter)];
        add(name, STICK_DEADZONE, events);
    }
    for (name, pad, keys) in [
        (
            "confirm",
            JoyButton::A,
            vec![Key::ENTER, Key::KP_ENTER, Key::SPACE],
        ),
        ("back", JoyButton::B, vec![Key::ESCAPE, Key::BACKSPACE]),
        ("extra", JoyButton::X, vec![Key::F]),
        ("pause", JoyButton::START, vec![Key::ESCAPE]),
        ("tab_left", JoyButton::LEFT_SHOULDER, vec![Key::Q]),
        ("tab_right", JoyButton::RIGHT_SHOULDER, vec![Key::E]),
    ] {
        let events = std::iter::once(button(pad)).chain(keys.into_iter().map(key));
        add(name, TRIGGER_DEADZONE, events.collect());
    }
    let cards = [
        (Key::KEY_1, Key::KP_1),
        (Key::KEY_2, Key::KP_2),
        (Key::KEY_3, Key::KP_3),
        (Key::KEY_4, Key::KP_4),
    ];
    for (name, (number, pad)) in KEYS.into_iter().zip(cards) {
        add(name, TRIGGER_DEADZONE, vec![key(number), key(pad)]);
    }
    for (name, wheel) in [
        ("wheel_up", MouseButton::WHEEL_UP),
        ("wheel_down", MouseButton::WHEEL_DOWN),
    ] {
        add(name, TRIGGER_DEADZONE, vec![mouse(wheel)]);
    }
}

/// Reads what the local player wants to do.
pub(crate) struct Controls {
    /// The one used last.
    device: Device,
    /// Remembered until a simulation step has seen it.
    dash: bool,
    gadget: bool,
    /// The controller in use, as long as it is connected.
    joypad: Option<i64>,
}

/// The controllers that are connected right now.
fn joypads() -> Vec<i64> {
    let joypads = Input::singleton().get_connected_joypads();
    joypads.iter_shared().collect()
}

/// Forgets a controller that is not connected anymore. Returns whether that has just happened.
fn has_left(joypad: &mut Option<i64>, connected: &[i64]) -> bool {
    joypad.take_if(|id| !connected.contains(id)).is_some()
}

impl Controls {
    pub(crate) fn new() -> Self {
        Self {
            device: Device::connected(),
            dash: false,
            gadget: false,
            joypad: joypads().first().copied(),
        }
    }

    /// Call for every input, to notice when the player changes the device.
    pub(crate) fn notice(&mut self, event: &Gd<InputEvent>) {
        let Some(device) = Device::behind(event) else {
            return;
        };
        self.device = device;
        let id = i64::from(event.get_device());
        self.joypad = (device.is_controller() && joypads().contains(&id)).then_some(id);
    }

    /// Whether the controller the player holds has just run out of battery.
    pub(crate) fn lost_controller(&mut self) -> bool {
        has_left(&mut self.joypad, &joypads())
    }

    pub(crate) const fn device(&self) -> Device {
        self.device
    }

    pub(crate) fn register() {
        register_menus();
        let stick = STICK_DEADZONE;
        add(
            "move_left",
            stick,
            vec![axis(JoyAxis::LEFT_X, -1.0), key(Key::A)],
        );
        add(
            "move_right",
            stick,
            vec![axis(JoyAxis::LEFT_X, 1.0), key(Key::D)],
        );
        add(
            "move_up",
            stick,
            vec![axis(JoyAxis::LEFT_Y, -1.0), key(Key::W)],
        );
        add(
            "move_down",
            stick,
            vec![axis(JoyAxis::LEFT_Y, 1.0), key(Key::S)],
        );
        add("aim_left", stick, vec![axis(JoyAxis::RIGHT_X, -1.0)]);
        add("aim_right", stick, vec![axis(JoyAxis::RIGHT_X, 1.0)]);
        add("aim_up", stick, vec![axis(JoyAxis::RIGHT_Y, -1.0)]);
        add("aim_down", stick, vec![axis(JoyAxis::RIGHT_Y, 1.0)]);
        add(
            "fire",
            TRIGGER_DEADZONE,
            vec![
                axis(JoyAxis::TRIGGER_RIGHT, 1.0),
                button(JoyButton::RIGHT_SHOULDER),
                mouse(MouseButton::LEFT),
            ],
        );
        add(
            "dash",
            TRIGGER_DEADZONE,
            vec![button(JoyButton::A), key(Key::SPACE)],
        );
        add(
            "gadget",
            TRIGGER_DEADZONE,
            vec![button(JoyButton::LEFT_SHOULDER), key(Key::Q)],
        );
        add(
            "interact",
            TRIGGER_DEADZONE,
            vec![button(JoyButton::X), key(Key::E)],
        );
    }

    /// Reads the devices once per frame. `from` is where the player stands.
    pub(crate) fn read(&mut self, camera: &Gd<Camera3D>, from: Vec2) -> Wish {
        let input = Input::singleton();
        let walk = input.get_vector("move_left", "move_right", "move_down", "move_up");
        let stick = input.get_vector("aim_left", "aim_right", "aim_down", "aim_up");
        self.dash |= input.is_action_just_pressed("dash");
        self.gadget |= input.is_action_just_pressed("gadget");
        // Everything fires on its own. Holding the button points the first weapon at the mouse.
        let by_mouse = stick == Vector2::ZERO && self.device == Device::Keyboard;
        let aim = if by_mouse && input.is_action_pressed("fire") {
            mouse_target(camera).map_or(Vec2::ZERO, |target| target - from)
        } else {
            Vec2::new(stick.x, stick.y)
        };
        Wish {
            movement: Vec2::new(walk.x, walk.y),
            aim,
            dash: self.dash,
            interact: input.is_action_pressed("interact"),
            gadget: self.gadget,
            pick: None,
            reroll: false,
        }
    }

    /// Call after a simulation step has used the input.
    pub(crate) const fn used(&mut self) {
        self.dash = false;
        self.gadget = false;
    }
}

/// Where the mouse points on the ground, at the height of the barrels.
fn mouse_target(camera: &Gd<Camera3D>) -> Option<Vec2> {
    let mouse = camera.get_viewport()?.get_mouse_position();
    let origin = camera.project_ray_origin(mouse);
    let direction = camera.project_ray_normal(mouse);
    let height = ground(Vec2::ZERO, 0.95).y;
    let distance = (height - origin.y) / direction.y;
    let point = origin + direction * distance;
    (distance.is_finite() && distance > 0.0).then(|| Vec2::new(point.x, -point.z))
}

/// Shakes the controller of the local player.
pub(crate) fn rumble(weak: f32, strong: f32, seconds: f32) {
    Input::singleton()
        .start_joy_vibration_ex(0, weak, strong)
        .duration(seconds)
        .done();
}

#[cfg(test)]
mod tests {
    use super::has_left;

    #[test]
    fn an_empty_battery_is_noticed_once() {
        let mut joypad = Some(1);
        assert!(!has_left(&mut joypad, &[0, 1]));
        assert!(has_left(&mut joypad, &[0]));
        assert!(!has_left(&mut joypad, &[0]));
        assert!(!has_left(&mut None, &[]));
    }
}
