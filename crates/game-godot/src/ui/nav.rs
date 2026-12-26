//! What the player does in a menu, no matter with which device.

use godot::classes::{Input, Node3D};
use godot::global::MouseButton;
use godot::prelude::*;

/// The stick has to go this far, and back below the second value before it counts again.
const PUSHED: f32 = 0.55;
const RELEASED: f32 = 0.35;
/// Seconds until a held direction repeats, and between the repetitions.
const FIRST_REPEAT: f32 = 0.38;
const NEXT_REPEAT: f32 = 0.11;

/// Everything that happened in a frame.
#[derive(Clone, Copy, Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent buttons, any of which can be pressed"
)]
pub(crate) struct Nav {
    /// -1 is left, 1 is right. Repeats while held.
    pub(crate) x: i8,
    /// -1 is up, 1 is down. Repeats while held.
    pub(crate) y: i8,
    /// The next or previous tab.
    pub(crate) tab: i8,
    pub(crate) confirm: bool,
    pub(crate) back: bool,
    /// The second thing to do with what is selected.
    pub(crate) extra: bool,
    /// The button that also opens the pause menu.
    pub(crate) pause: bool,
    pub(crate) mouse: Vector2,
    /// Only a mouse that moves may select something, or it would fight with the stick.
    pub(crate) mouse_moved: bool,
    pub(crate) click: bool,
    /// How far the mouse went with its button held, in pixels.
    pub(crate) drag: Vector2,
    /// The right stick to the side, from -1 to 1.
    pub(crate) spin: f32,
    /// -1 when the mouse wheel goes up, 1 when it goes down.
    pub(crate) wheel: i8,
    pub(crate) seconds: f32,
}

/// Turns a held direction into single steps.
#[derive(Clone, Copy, Debug, Default)]
struct Repeat {
    held: (i8, i8),
    wait: f32,
}

/// The direction of a stick. Only one axis counts, the stronger one.
fn direction(stick: Vector2, held: (i8, i8)) -> (i8, i8) {
    let limit = if held == (0, 0) { PUSHED } else { RELEASED };
    if stick.x.abs().max(stick.y.abs()) < limit {
        return (0, 0);
    }
    let side = |value: f32| if value < 0.0 { -1 } else { 1 };
    // Going around a corner needs a clear decision.
    let (sides, heights) = match held {
        (0, 0) => (stick.x.abs(), stick.y.abs()),
        (0, _) => (stick.x.abs() * 0.7, stick.y.abs()),
        _ => (stick.x.abs(), stick.y.abs() * 0.7),
    };
    if sides > heights {
        (side(stick.x), 0)
    } else {
        (0, side(stick.y))
    }
}

impl Repeat {
    /// Returns the steps of this frame.
    fn step(&mut self, stick: Vector2, seconds: f32) -> (i8, i8) {
        let now = direction(stick, self.held);
        if now != self.held {
            self.held = now;
            self.wait = FIRST_REPEAT;
            return now;
        }
        self.wait -= seconds;
        if now == (0, 0) || self.wait > 0.0 {
            return (0, 0);
        }
        self.wait = NEXT_REPEAT;
        now
    }
}

#[derive(Default)]
pub(crate) struct Navigator {
    repeat: Repeat,
    mouse: Vector2,
    pressed: bool,
}

impl Navigator {
    /// Call once per frame, also while nobody looks at a menu.
    pub(crate) fn read(&mut self, root: &Gd<Node3D>, seconds: f32) -> Nav {
        let input = Input::singleton();
        let just = |action: &str| input.is_action_just_pressed(action);
        let stick = input
            .get_vector_ex("menu_left", "menu_right", "menu_up", "menu_down")
            .deadzone(0.1)
            .done();
        let (x, y) = self.repeat.step(stick, seconds);
        let mouse = root
            .get_viewport()
            .map_or(self.mouse, |view| view.get_mouse_position());
        let pressed = input.is_mouse_button_pressed(MouseButton::LEFT);
        let nav = Nav {
            x,
            y,
            tab: i8::from(just("tab_right")) - i8::from(just("tab_left")),
            confirm: just("confirm"),
            back: just("back"),
            extra: just("extra"),
            pause: just("pause"),
            mouse,
            mouse_moved: mouse != self.mouse,
            click: pressed && !self.pressed,
            drag: if pressed && self.pressed {
                mouse - self.mouse
            } else {
                Vector2::ZERO
            },
            spin: input.get_axis("aim_left", "aim_right"),
            wheel: i8::from(just("wheel_down")) - i8::from(just("wheel_up")),
            seconds,
        };
        self.mouse = mouse;
        self.pressed = pressed;
        nav
    }
}

/// Moves a selection by some steps and starts over at the other end.
pub(crate) fn cycle(selected: usize, steps: i8, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    match steps {
        0 => selected.min(count - 1),
        1.. => (selected + 1) % count,
        _ => selected.checked_sub(1).unwrap_or(count - 1).min(count - 1),
    }
}

#[cfg(test)]
mod tests {
    use super::{FIRST_REPEAT, NEXT_REPEAT, Repeat, Vector2, cycle, direction};

    #[test]
    fn a_held_stick_repeats() {
        let mut repeat = Repeat::default();
        let right = Vector2::new(1.0, 0.1);
        assert_eq!(repeat.step(right, 0.01), (1, 0));
        assert_eq!(repeat.step(right, FIRST_REPEAT * 0.5), (0, 0));
        assert_eq!(repeat.step(right, FIRST_REPEAT * 0.6), (1, 0));
        assert_eq!(repeat.step(right, NEXT_REPEAT * 0.5), (0, 0));
        assert_eq!(repeat.step(right, NEXT_REPEAT * 0.6), (1, 0));
        assert_eq!(repeat.step(Vector2::ZERO, 0.01), (0, 0));
        assert_eq!(repeat.step(right, 0.01), (1, 0));
    }

    #[test]
    fn a_trembling_stick_moves_once() {
        let mut repeat = Repeat::default();
        let mut moves = 0;
        for tilt in [0.5, 0.56, 0.5, 0.57, 0.45, 0.6, 0.4] {
            let (_, y) = repeat.step(Vector2::new(0.0, tilt), 0.001);
            moves += i32::from(y);
        }
        assert_eq!(moves, 1);
    }

    #[test]
    fn diagonals_keep_their_direction() {
        assert_eq!(direction(Vector2::new(0.6, 0.7), (0, 0)), (0, 1));
        assert_eq!(direction(Vector2::new(0.7, 0.6), (0, 1)), (0, 1));
        assert_eq!(direction(Vector2::new(0.9, 0.3), (0, 1)), (1, 0));
    }

    #[test]
    fn selections_start_over() {
        assert_eq!(cycle(2, 1, 3), 0);
        assert_eq!(cycle(0, -1, 3), 2);
        assert_eq!(cycle(1, 1, 3), 2);
        assert_eq!(cycle(7, 0, 3), 2);
        assert_eq!(cycle(0, 1, 0), 0);
    }
}
