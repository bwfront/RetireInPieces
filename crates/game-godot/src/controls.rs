//! Controller first, with keyboard and mouse as an alternative.

use game_sim::{Input as Wish, Vec2};
use godot::classes::{
    Camera3D, Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey,
    InputEventMouseButton, InputMap,
};
use godot::global::{JoyAxis, JoyButton, Key, MouseButton};
use godot::prelude::*;

use crate::device::Device;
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

/// Reads what the local player wants to do.
pub(crate) struct Controls {
    /// The one used last.
    device: Device,
    /// Remembered until a simulation step has seen it.
    dash: bool,
    gadget: bool,
}

impl Controls {
    pub(crate) fn new() -> Self {
        Self {
            device: Device::connected(),
            dash: false,
            gadget: false,
        }
    }

    /// Call for every input, to notice when the player changes the device.
    pub(crate) fn notice(&mut self, event: &Gd<InputEvent>) {
        self.device = Device::behind(event).unwrap_or(self.device);
    }

    pub(crate) const fn device(&self) -> Device {
        self.device
    }

    pub(crate) fn register() {
        let mut map = InputMap::singleton();
        let mut add = |name: &str, deadzone: f32, events: Vec<Gd<InputEvent>>| {
            if map.has_action(name) {
                return;
            }
            map.add_action_ex(name).deadzone(deadzone).done();
            for event in events {
                map.action_add_event(name, &event);
            }
        };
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
        add(
            "confirm",
            TRIGGER_DEADZONE,
            vec![button(JoyButton::A), key(Key::ENTER), key(Key::SPACE)],
        );
        add("quit", TRIGGER_DEADZONE, vec![key(Key::ESCAPE)]);
    }

    /// Reads the devices once per frame. `from` is where the player stands.
    pub(crate) fn read(&mut self, camera: &Gd<Camera3D>, from: Vec2) -> Wish {
        let input = Input::singleton();
        let walk = input.get_vector("move_left", "move_right", "move_down", "move_up");
        let stick = input.get_vector("aim_left", "aim_right", "aim_down", "aim_up");
        self.dash |= input.is_action_just_pressed("dash");
        self.gadget |= input.is_action_just_pressed("gadget");
        let aim = if stick == Vector2::ZERO && self.device == Device::Keyboard {
            mouse_target(camera).map_or(Vec2::ZERO, |target| target - from)
        } else {
            Vec2::new(stick.x, stick.y)
        };
        Wish {
            movement: Vec2::new(walk.x, walk.y),
            aim,
            fire: input.is_action_pressed("fire"),
            dash: self.dash,
            interact: input.is_action_pressed("interact"),
            gadget: self.gadget,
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
