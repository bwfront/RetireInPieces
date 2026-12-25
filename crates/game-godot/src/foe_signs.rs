//! Introduces every kind of enemy once, and puts the names of elites above their heads.

use std::collections::BTreeSet;

use game_sim::{Enemy, Vec2, World};
use godot::classes::text_server::AutowrapMode;
use godot::classes::{Camera3D, ColorRect, Control, Label, Panel, Polygon2D, StyleBoxFlat};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use crate::horde::shine;
use crate::space::{ease, ground};

/// Enemies in this distance are on the screen.
const NEAR: f32 = 15.0;
const CARD: Vector2 = Vector2::new(390.0, 112.0);
/// From the enemy up to its card.
const RISE: f32 = 58.0;
const SHOWN_SECONDS: f32 = 4.8;
const FADE_SECONDS: f32 = 0.25;
/// Between two cards, so there is time to look at the enemies too.
const PAUSE_SECONDS: f32 = 1.4;
/// The parts of the screen that belong to other things: left and right, top, and bottom.
const EDGE: Vector2 = Vector2::new(24.0, 250.0);
/// Between the texts in the upper corners, there is more room.
const TOP: f32 = 180.0;
const CORNERS: f32 = 480.0;
const BOTTOM: f32 = 230.0;
const MOST_NAMES: usize = 8;
const NAME: Vector2 = Vector2::new(300.0, 34.0);
const BAR: Vector2 = Vector2::new(96.0, 7.0);

const DARK: Color = Color::from_rgb(0.12, 0.07, 0.08);
const RED: Color = Color::from_rgb(1.0, 0.36, 0.26);

/// The card of a kind of enemy that nobody has met before.
struct Card {
    panel: Gd<Panel>,
    pointer: Gd<Polygon2D>,
    name: Gd<Label>,
    hint: Gd<Label>,
    /// Who is introduced, and where it was last.
    who: Option<(u32, Vec2)>,
    left: f32,
    pause: f32,
}

struct Name {
    label: Gd<Label>,
    frame: Gd<ColorRect>,
    bar: Gd<ColorRect>,
}

pub(crate) struct FoeSigns {
    /// IDs of the kinds that had their card.
    known: BTreeSet<String>,
    card: Card,
    names: Vec<Name>,
}

fn label(size: i32, place: Rect2) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_position(place.position);
    label.set_size(place.size);
    label.set_horizontal_alignment(HorizontalAlignment::CENTER);
    label.set_vertical_alignment(VerticalAlignment::CENTER);
    label.set_autowrap_mode(AutowrapMode::WORD_SMART);
    label.add_theme_font_size_override("font_size", size);
    label
}

impl Card {
    fn new(layer: &mut Gd<Control>) -> Self {
        let mut frame = StyleBoxFlat::new_gd();
        frame.set_bg_color(DARK.with_alpha(0.88));
        frame.set_corner_radius_all(12);
        frame.set_border_color(RED);
        frame.set_border_width_all(3);
        let mut panel = Panel::new_alloc();
        panel.add_theme_stylebox_override("panel", &frame);
        panel.set_size(CARD);
        panel.set_visible(false);
        let line = |top: f32, height: f32| {
            Rect2::new(Vector2::new(14.0, top), Vector2::new(CARD.x - 28.0, height))
        };
        let mut name = label(27, line(6.0, 38.0));
        name.set_modulate(RED);
        let hint = label(20, line(44.0, CARD.y - 52.0));
        let mut pointer = Polygon2D::new_alloc();
        pointer.set_color(RED);
        pointer.set_polygon(&PackedVector2Array::from([
            Vector2::new(-13.0, 0.0),
            Vector2::new(13.0, 0.0),
            Vector2::new(0.0, 22.0),
        ]));
        panel.add_child(&name);
        panel.add_child(&hint);
        panel.add_child(&pointer);
        layer.add_child(&panel);
        Self {
            panel,
            pointer,
            name,
            hint,
            who: None,
            left: 0.0,
            pause: 0.0,
        }
    }

    fn open(&mut self, id: &str, enemy: &Enemy, place: Vector2) {
        let name = self.name.tr(&format!("enemy.{id}"));
        self.name.set_text(&name);
        let hint = self.hint.tr(&format!("enemy.{id}.hint"));
        self.hint.set_text(&hint);
        self.panel.set_position(place);
        self.who = Some((enemy.id, enemy.position));
        self.left = SHOWN_SECONDS;
        self.pause = PAUSE_SECONDS;
    }

    /// Stays with the enemy, or where it died.
    fn follow(&mut self, world: &World, camera: &Gd<Camera3D>, screen: Vector2, passed: f32) {
        self.left -= passed;
        let Some((id, place)) = &mut self.who else {
            return;
        };
        let enemy = world.enemies().iter().find(|enemy| enemy.id == *id);
        self.pointer.set_visible(enemy.is_some());
        if let Some(enemy) = enemy {
            *place = enemy.position;
        }
        let head = above(camera, *place);
        let wanted = corner(head, screen);
        let now = self.panel.get_position();
        let now = now + (wanted - now) * ease(9.0, passed);
        self.panel.set_position(now);
        let side = (head.x - now.x).clamp(24.0, CARD.x - 24.0);
        self.pointer.set_position(Vector2::new(side, CARD.y));
        let shown = (SHOWN_SECONDS - self.left).min(self.left) / FADE_SECONDS;
        let shown = Color::from_rgba(1.0, 1.0, 1.0, shown.clamp(0.0, 1.0));
        self.panel.set_modulate(shown);
        if self.left <= 0.0 {
            self.who = None;
        }
    }
}

fn above(camera: &Gd<Camera3D>, place: Vec2) -> Vector2 {
    camera.unproject_position(ground(place, 2.0))
}

/// Where the upper left corner of the card goes, so all of it stays on the screen.
fn corner(head: Vector2, screen: Vector2) -> Vector2 {
    let wanted = head - Vector2::new(CARD.x * 0.5, CARD.y + RISE);
    let most = screen - CARD - Vector2::new(EDGE.x, BOTTOM);
    let between = CORNERS..=screen.x - CORNERS - CARD.x;
    let top = if between.contains(&wanted.x) {
        TOP
    } else {
        EDGE.y
    };
    wanted.coord_min(most).coord_max(Vector2::new(EDGE.x, top))
}

/// The closest enemy of a kind without a card so far, and the ID of the kind.
fn newcomer<'a>(
    world: &'a World,
    known: &BTreeSet<String>,
    here: Vec2,
) -> Option<(&'a Enemy, &'a str)> {
    let kinds = &world.balance().enemies;
    let close = world.enemies().iter().filter(|enemy| {
        // The special ones have names of their own.
        enemy.elite.is_none() && enemy.position.distance(here) < NEAR
    });
    close
        .filter_map(|enemy| Some((enemy, kinds.get(enemy.kind)?.id.as_str())))
        .filter(|(_, id)| !known.contains(*id))
        .min_by(|(a, _), (b, _)| {
            let distance = |enemy: &Enemy| enemy.position.distance(here);
            distance(a).total_cmp(&distance(b))
        })
}

impl Name {
    fn new(layer: &mut Gd<Control>) -> Self {
        let mut label = label(20, Rect2::new(Vector2::ZERO, NAME));
        label.add_theme_constant_override("outline_size", 7);
        label.add_theme_color_override("font_outline_color", DARK);
        let mut frame = ColorRect::new_alloc();
        frame.set_color(DARK.with_alpha(0.85));
        frame.set_size(BAR + Vector2::new(4.0, 4.0));
        let mut bar = ColorRect::new_alloc();
        bar.set_position(Vector2::new(2.0, 2.0));
        frame.add_child(&bar);
        layer.add_child(&label);
        layer.add_child(&frame);
        Self { label, frame, bar }
    }

    fn show(&mut self, id: &str, enemy: &Enemy, head: Vector2) {
        let color = shine(id);
        let text = self.label.tr(&format!("elite.{id}"));
        self.label.set_text(&text);
        self.label.set_modulate(color.lightened(0.35));
        self.label
            .set_position(head - Vector2::new(NAME.x * 0.5, NAME.y + 12.0));
        self.frame
            .set_position(head - Vector2::new(BAR.x.mul_add(0.5, 2.0), 10.0));
        let share = (enemy.health / enemy.full_health).clamp(0.0, 1.0);
        self.bar.set_color(color);
        self.bar.set_size(Vector2::new(BAR.x * share, BAR.y));
    }

    fn set_visible(&mut self, visible: bool) {
        self.label.set_visible(visible);
        self.frame.set_visible(visible);
    }
}

impl FoeSigns {
    pub(crate) fn new(root: &Gd<Node3D>) -> Option<Self> {
        let mut layer = root.try_get_node_as::<Control>("Hud/Markers")?;
        Some(Self {
            known: BTreeSet::new(),
            names: (0..MOST_NAMES).map(|_| Name::new(&mut layer)).collect(),
            card: Card::new(&mut layer),
        })
    }

    /// Introduces somebody new only while there is nothing else to read.
    pub(crate) fn draw(
        &mut self,
        world: &World,
        local: usize,
        camera: &Gd<Camera3D>,
        (passed, may_open): (f32, bool),
    ) {
        let running = world.mission().outcome.is_none();
        let player = world.players().get(local).filter(|_| running);
        self.name_elites(world, player.map(|player| player.position), camera);
        let screen = self.card.panel.get_viewport_rect().size;
        if player.is_none() {
            self.card.who = None;
        }
        if self.card.who.is_some() {
            self.card.follow(world, camera, screen, passed);
        } else {
            self.card.pause -= passed;
        }
        let ready = may_open && self.card.who.is_none() && self.card.pause <= 0.0;
        let here = player.filter(|player| ready && player.is_alive());
        if let Some(player) = here
            && let Some((enemy, id)) = newcomer(world, &self.known, player.position)
        {
            self.known.insert(id.to_owned());
            let place = corner(above(camera, enemy.position), screen);
            self.card.open(id, enemy, place);
            self.card.follow(world, camera, screen, 0.0);
        }
        self.card.panel.set_visible(self.card.who.is_some());
    }

    fn name_elites(&mut self, world: &World, here: Option<Vec2>, camera: &Gd<Camera3D>) {
        let elites = &world.balance().elites.list;
        let mut near = world.enemies().iter().filter_map(|enemy| {
            let elite = elites.get(enemy.elite?)?;
            let close = enemy.position.distance(here?) < NEAR;
            close.then_some((elite.id.as_str(), enemy))
        });
        for name in &mut self.names {
            let shown = near.next();
            name.set_visible(shown.is_some());
            if let Some((id, enemy)) = shown {
                let height = 2.4 * enemy.size;
                let head = camera.unproject_position(ground(enemy.position, height));
                name.show(id, enemy, head);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BOTTOM, CARD, EDGE, TOP, Vector2, corner};

    #[test]
    fn cards_stay_on_the_screen() {
        let screen = Vector2::new(1920.0, 1080.0);
        for x in [-900.0, 0.0, 700.0, 1920.0, 4000.0] {
            for y in [-900.0, 0.0, 500.0, 1080.0, 4000.0] {
                let low = corner(Vector2::new(x, y), screen);
                let high = low + CARD;
                assert!(low.x >= EDGE.x && low.y >= TOP);
                assert!(high.x <= screen.x - EDGE.x && high.y <= screen.y - BOTTOM);
            }
        }
    }
}
