//! Damage numbers: they pop up where something was hit. Hundreds of them are drawn at once.

use game_sim::{Event, Vec2, World};
use godot::classes::canvas_item::TextureFilter;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    Camera3D, CanvasLayer, MultiMesh, MultiMeshInstance2D, QuadMesh, Shader, ShaderMaterial,
};
use godot::prelude::*;

use crate::space::ground;
use crate::ui::theme;

const CHEST: f32 = 1.0;
/// No number comes this close to the local player, in pixels.
const PERSONAL_SPACE: f32 = 85.0;
/// The digits in the picture from `tools/ui/build.py`, and the letter for thousands.
const SIGNS: &str = "0123456789k";
/// How wide a digit is, and how far it is to the next one, as shares of the height.
const WIDTH: f32 = 0.8;
const ADVANCE: f32 = 0.56;
const MOST: usize = 220;
const MOST_SIGNS: usize = 1000;
/// Position (8 numbers), color, and which sign it is.
const STRIDE: usize = 16;

const SECONDS: f32 = 0.7;
const CRITICAL_SECONDS: f32 = 1.0;
/// Hits in this distance and time count as one.
const MERGE_REACH: f32 = 1.3;
const MERGE_SECONDS: f32 = 0.22;
/// But at some point, a new number has to start.
const MERGE_MOST: f32 = 0.9;
const POP_SECONDS: f32 = 0.13;
/// How high above the ground they start, in meters, and how far they rise, in pixels.
const START: f32 = 1.6;
const RISE: f32 = 62.0;
const SMALLEST: f32 = 25.0;
const LARGEST: f32 = 62.0;

const LOOK: &str = "
shader_type canvas_item;
render_mode unshaded;
void vertex() {
    UV = vec2((UV.x + INSTANCE_CUSTOM.x) / 11.0, 1.0 - UV.y);
}
";

/// Which damage numbers the player wants to see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    All,
    Critical,
    Nothing,
}

impl Wanted {
    /// From the options.
    pub(crate) fn from_choice(choice: &str) -> Self {
        match choice {
            "critical" => Self::Critical,
            "off" => Self::Nothing,
            _ => Self::All,
        }
    }

    const fn has(self, is_critical: bool) -> bool {
        match self {
            Self::All => true,
            Self::Critical => is_critical,
            Self::Nothing => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Number {
    place: Vec2,
    amount: f32,
    is_critical: bool,
    /// Seconds since the last hit, and since the first one.
    age: f32,
    since: f32,
    /// To the side, so that numbers do not cover each other.
    drift: f32,
}

impl Number {
    const fn life(&self) -> f32 {
        if self.is_critical {
            CRITICAL_SECONDS
        } else {
            SECONDS
        }
    }

    /// The more damage, the larger.
    fn size(&self) -> f32 {
        let size = self.amount.max(1.0).log10().mul_add(8.0, SMALLEST);
        let size = if self.is_critical { size * 1.45 } else { size };
        let pop = (1.0 - self.age / POP_SECONDS).max(0.0);
        size.min(LARGEST) * pop.mul_add(0.7, 1.0)
    }

    fn color(&self) -> Color {
        let color = if self.is_critical {
            Color::from_rgb(1.0, 0.78, 0.1)
        } else if self.amount >= 100.0 {
            Color::from_rgb(1.0, 0.62, 0.3)
        } else {
            Color::from_rgb(1.0, 0.97, 0.9)
        };
        let left = 1.0 - self.age / self.life();
        color.with_alpha((left * 3.5).clamp(0.0, 1.0))
    }
}

/// Short enough to be read in a fight.
fn text(amount: f32) -> String {
    if amount >= 10_000.0 {
        format!("{:.0}k", (amount / 1000.0).floor())
    } else {
        format!("{amount:.0}")
    }
}

#[derive(Default)]
struct Heap {
    numbers: Vec<Number>,
}

impl Heap {
    /// A hit. Quick hits on the same spot grow one number instead of a cloud of ones.
    fn add(&mut self, place: Vec2, amount: f32, is_critical: bool) {
        let close = self.numbers.iter_mut().find(|own| {
            own.is_critical == is_critical
                && own.age < MERGE_SECONDS
                && own.since < MERGE_MOST
                && own.place.distance(place) < MERGE_REACH
        });
        if let Some(own) = close {
            own.amount += amount;
            own.place = place;
            // Only a small jump, or it would never come to rest.
            own.age = own.age.min(POP_SECONDS * 0.6);
            return;
        }
        if self.numbers.len() >= MOST {
            // The oldest one makes room, but critical hits stay.
            let usual = self.numbers.iter().position(|own| !own.is_critical);
            self.numbers.remove(usual.unwrap_or(0));
        }
        self.numbers.push(Number {
            place,
            amount,
            is_critical,
            age: 0.0,
            since: 0.0,
            drift: place.x.mul_add(7.3, place.y * 3.1).sin() * 26.0,
        });
    }

    fn update(&mut self, seconds: f32) {
        self.numbers.retain_mut(|own| {
            own.age += seconds;
            own.since += seconds;
            own.age < own.life()
        });
    }
}

pub(crate) struct Numbers {
    copies: Gd<MultiMesh>,
    heap: Heap,
    buffer: Vec<f32>,
}

impl Numbers {
    pub(crate) fn new(root: &Gd<Node3D>) -> Option<Self> {
        let mut layer = root.try_get_node_as::<CanvasLayer>("Hud")?;
        let mut quad = QuadMesh::new_gd();
        quad.set_size(Vector2::ONE);
        let mut copies = MultiMesh::new_gd();
        copies.set_transform_format(TransformFormat::TRANSFORM_2D);
        copies.set_use_colors(true);
        copies.set_use_custom_data(true);
        copies.set_mesh(&quad);
        copies.set_instance_count(i32::try_from(MOST_SIGNS).ok()?);
        copies.set_visible_instance_count(0);
        let mut shader = Shader::new_gd();
        shader.set_code(LOOK);
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&shader);
        let mut node = MultiMeshInstance2D::new_alloc();
        node.set_multimesh(&copies);
        node.set_texture(&theme::picture("digits")?);
        node.set_texture_filter(TextureFilter::LINEAR_WITH_MIPMAPS);
        node.set_material(&material);
        layer.add_child(&node);
        // Everything else in the HUD is more important.
        layer.move_child(&node, 0);
        Some(Self {
            copies,
            heap: Heap::default(),
            buffer: Vec::new(),
        })
    }

    pub(crate) fn clear(&mut self) {
        self.heap.numbers.clear();
    }

    pub(crate) fn react(&mut self, world: &World, wanted: Wanted) {
        for event in world.events() {
            if let Event::Wounded {
                position,
                amount,
                critical,
            } = event
                && wanted.has(*critical)
                && *amount >= 0.5
            {
                self.heap.add(*position, *amount, *critical);
            }
        }
    }

    /// `feet` is where the local player stands.
    pub(crate) fn draw(&mut self, camera: &Gd<Camera3D>, feet: Vec2, seconds: f32) {
        self.heap.update(seconds);
        self.buffer.clear();
        let width = camera
            .get_viewport()
            .map_or(0.0, |view| view.get_visible_rect().size.x);
        let person = camera.unproject_position(ground(feet, CHEST));
        // Critical hits come last, so that they lie on top.
        for is_critical in [false, true] {
            let numbers = self.heap.numbers.iter();
            for number in numbers.filter(|own| own.is_critical == is_critical) {
                let share = number.since / number.life();
                let risen = (1.0 - share.min(1.0)).mul_add(-(1.0 - share.min(1.0)), 1.0);
                let place = camera.unproject_position(ground(number.place, START));
                let place = place + Vector2::new(number.drift, RISE * -risen);
                if is_needed(place, width, person) {
                    continue;
                }
                write(&mut self.buffer, number, place);
            }
        }
        let used = (self.buffer.len() / STRIDE).min(MOST_SIGNS);
        if used > 0 {
            self.buffer.resize(MOST_SIGNS * STRIDE, 0.0);
            self.copies
                .set_buffer(&PackedFloat32Array::from(self.buffer.as_slice()));
        }
        self.copies
            .set_visible_instance_count(i32::try_from(used).unwrap_or(0));
    }
}

/// Whether something else needs this place: the belt on the left, the team on the right, and the
/// local player.
fn is_needed(place: Vector2, width: f32, person: Vector2) -> bool {
    let left = place.x < 500.0 && place.y < 260.0;
    let right = place.x > width - 460.0 && place.y < 410.0;
    let near = place.distance_to(person) < PERSONAL_SPACE;
    left || right || near || place.y < 40.0
}

/// Adds the signs of a number to the buffer for the graphics card.
fn write(buffer: &mut Vec<f32>, number: &Number, place: Vector2) {
    let (size, color) = (number.size(), number.color());
    let text = text(number.amount);
    let count = u8::try_from(text.len()).map_or(1.0, f32::from);
    let mut x = (count - 1.0).mul_add(-0.5 * ADVANCE * size, place.x);
    for sign in text.chars() {
        let cell = SIGNS.chars().position(|own| own == sign).unwrap_or(0);
        let cell = u8::try_from(cell).map_or(0.0, f32::from);
        buffer.extend([size * WIDTH, 0.0, 0.0, x, 0.0, size, 0.0, place.y]);
        buffer.extend([color.r, color.g, color.b, color.a, cell, 0.0, 0.0, 0.0]);
        x = ADVANCE.mul_add(size, x);
    }
}

#[cfg(test)]
mod tests {
    use super::{Heap, MOST, STRIDE, Vec2, Vector2, Wanted, is_needed, text, write};

    #[test]
    fn numbers_stay_away_from_the_player_and_the_corners() {
        let person = Vector2::new(960.0, 540.0);
        let needed = |x: f32, y: f32| is_needed(Vector2::new(x, y), 1920.0, person);
        assert!(needed(970.0, 520.0) && needed(100.0, 100.0) && needed(1800.0, 100.0));
        assert!(!needed(1200.0, 540.0) && !needed(960.0, 300.0));
    }

    #[test]
    fn quick_hits_become_one_number() {
        let mut heap = Heap::default();
        for _ in 0..5 {
            heap.add(Vec2::ZERO, 10.0, false);
            heap.update(0.05);
        }
        heap.add(Vec2::ZERO, 10.0, true);
        heap.add(Vec2::new(9.0, 0.0), 10.0, false);
        let amounts: Vec<f32> = heap.numbers.iter().map(|own| own.amount).collect();
        assert_eq!(amounts, [50.0, 10.0, 10.0]);
    }

    #[test]
    fn endless_fire_starts_new_numbers_and_all_of_them_disappear() {
        let mut heap = Heap::default();
        for _ in 0..60 {
            heap.add(Vec2::ZERO, 1.0, false);
            heap.update(0.05);
        }
        assert!(heap.numbers.len() > 1);
        heap.update(2.0);
        assert!(heap.numbers.is_empty());
    }

    #[test]
    fn critical_hits_stay_when_there_are_too_many() {
        let mut heap = Heap::default();
        heap.add(Vec2::ZERO, 99.0, true);
        for step in 0..=u8::MAX {
            heap.add(Vec2::new(f32::from(step) * 5.0, 0.0), 1.0, false);
        }
        assert_eq!(heap.numbers.len(), MOST);
        assert!(heap.numbers.iter().any(|own| own.is_critical));
    }

    #[test]
    fn every_sign_takes_its_place_in_the_buffer() {
        assert_eq!(
            [text(7.4), text(1234.0), text(25_900.0)],
            ["7", "1234", "25k"]
        );
        let mut heap = Heap::default();
        heap.add(Vec2::ZERO, 25_900.0, false);
        let mut buffer = Vec::new();
        for number in &heap.numbers {
            write(&mut buffer, number, Vector2::ZERO);
        }
        assert_eq!(buffer.len(), 3 * STRIDE);
        assert_eq!(buffer.get(2 * STRIDE + 12), Some(&10.0));
    }

    #[test]
    fn the_options_decide_what_is_shown() {
        let shown = |choice: &str| {
            let wanted = Wanted::from_choice(choice);
            (wanted.has(false), wanted.has(true))
        };
        assert_eq!(shown("all"), (true, true));
        assert_eq!(shown("critical"), (false, true));
        assert_eq!(shown("off"), (false, false));
    }
}
