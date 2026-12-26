//! Cards to choose from, with a controller, the keyboard, or the mouse.

use godot::builtin::Side;
use godot::classes::control::LayoutPreset;
use godot::classes::{CanvasLayer, ColorRect, Control, Input, Label, Panel, StyleBoxFlat};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use crate::device::Device;

const CARD: Vector2 = Vector2::new(440.0, 520.0);
const GAP: f32 = 36.0;
/// Titles with longer words are smaller, so that no word breaks.
const LONG_WORD: usize = 16;
/// The room for all cards next to each other.
const WIDEST: f32 = 1840.0;
/// One care level in the row above the cards.
const PIP: Vector2 = Vector2::new(74.0, 24.0);
const PIP_GAP: f32 = 12.0;
const PIP_TOP: f32 = 140.0;
/// Cards make room for that row.
const LOWERED: f32 = 58.0;
const INK: Color = Color::from_rgb(0.16, 0.11, 0.09);
const PAPER: Color = Color::from_rgb(0.96, 0.94, 0.89);
const GOLD: Color = Color::from_rgb(1.0, 0.78, 0.1);

/// What stands on a card, already translated.
pub(crate) struct Card {
    pub(crate) title: GString,
    pub(crate) text: GString,
    /// Can be read, but not chosen.
    pub(crate) locked: bool,
}

struct Shown {
    panel: Gd<Panel>,
    text: Gd<Label>,
    frame: Gd<StyleBoxFlat>,
    place: Vector2,
    locked: bool,
}

/// A row of care levels above the cards.
struct Dial {
    pips: Vec<(Gd<Panel>, Gd<StyleBoxFlat>)>,
    title: Gd<Label>,
    text: Gd<Label>,
    open: usize,
    level: usize,
}

pub(crate) struct Cards {
    canvas: Gd<CanvasLayer>,
    layer: Gd<Control>,
    heading: Gd<Label>,
    hint: Gd<Label>,
    shown: Vec<Shown>,
    selected: usize,
    age: f32,
    /// Many cards get smaller to fit on the screen.
    fit: f32,
    dial: Option<Dial>,
    /// Whether another card or level was selected in this frame.
    pub(crate) moved: bool,
}

fn label(size: i32, color: Color) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_horizontal_alignment(HorizontalAlignment::CENTER);
    label.set_vertical_alignment(VerticalAlignment::CENTER);
    label.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
    label.add_theme_font_size_override("font_size", size);
    label.add_theme_color_override("font_color", color);
    label
}

fn card(card: &Card, frame: &Gd<StyleBoxFlat>) -> (Gd<Panel>, Gd<Label>) {
    let mut panel = Panel::new_alloc();
    panel.set_size(CARD);
    panel.set_pivot_offset(CARD * 0.5);
    panel.add_theme_stylebox_override("panel", frame);
    let words = card.title.to_string();
    let longest = words
        .split([' ', '-'])
        .map(|word| word.chars().count())
        .max();
    let long = longest.unwrap_or(0) > LONG_WORD;
    let mut title = label(if long { 31 } else { 38 }, INK);
    title.set_position(Vector2::new(24.0, 20.0));
    title.set_size(Vector2::new(CARD.x - 48.0, 110.0));
    title.set_text(&card.title);
    let mut text = label(25, INK);
    text.set_position(Vector2::new(28.0, 140.0));
    text.set_size(Vector2::new(CARD.x - 56.0, CARD.y - 165.0));
    text.set_text(&card.text);
    panel.add_child(&title);
    panel.add_child(&text);
    (panel, text)
}

/// From harmless green to angry red.
fn heat(level: usize, count: usize) -> Color {
    let part = |number: usize| u8::try_from(number).map_or(0.0, f32::from);
    let share = part(level) / part(count.saturating_sub(1)).max(1.0);
    Color::from_hsv(f64::from((1.0 - share) * 0.31), 0.78, 0.92)
}

impl Dial {
    fn new(layer: &mut Gd<Control>, count: usize, open: usize, level: usize) -> Self {
        let mut line = |size, color, top: f32, height: f32| {
            let mut label = label(size, color);
            label.set_anchors_and_offsets_preset(LayoutPreset::TOP_WIDE);
            label.set_anchor_and_offset(Side::BOTTOM, 0.0, top + height);
            label.set_anchor_and_offset(Side::TOP, 0.0, top);
            layer.add_child(&label);
            label
        };
        let title = line(38, PAPER, 172.0, 50.0);
        let text = line(25, PAPER, 220.0, 72.0);
        let pips = (0..count).map(|_| {
            let mut frame = StyleBoxFlat::new_gd();
            frame.set_corner_radius_all(7);
            frame.set_border_color(PAPER);
            let mut panel = Panel::new_alloc();
            panel.add_theme_stylebox_override("panel", &frame);
            panel.set_size(PIP);
            layer.add_child(&panel);
            (panel, frame)
        });
        Self {
            pips: pips.collect(),
            title,
            text,
            open,
            level: level.min(open.saturating_sub(1)),
        }
    }

    fn update(&mut self, width: f32, mouse: Vector2, clicked: bool) {
        let input = Input::singleton();
        if input.is_action_just_pressed("ui_up") {
            self.level = (self.level + 1).min(self.open.saturating_sub(1));
        } else if input.is_action_just_pressed("ui_down") {
            self.level = self.level.saturating_sub(1);
        }
        let count = self.pips.len();
        let all = u8::try_from(count).map_or(1.0, f32::from);
        let mut left = (width - all.mul_add(PIP.x + PIP_GAP, -PIP_GAP)) * 0.5;
        for (index, (panel, frame)) in self.pips.iter_mut().enumerate() {
            let place = Vector2::new(left, PIP_TOP);
            left += PIP.x + PIP_GAP;
            panel.set_position(place);
            let open = index < self.open;
            if clicked && open && Rect2::new(place, PIP).grow(6.0).contains_point(mouse) {
                self.level = index;
            }
            let color = heat(index, count);
            frame.set_bg_color(if index <= self.level {
                color
            } else if open {
                color.darkened(0.5)
            } else {
                Color::from_rgb(0.36, 0.33, 0.36)
            });
            frame.set_border_width_all(if index == self.level { 4 } else { 0 });
        }
        self.title.set_modulate(heat(self.level, count));
    }
}

impl Cards {
    /// Shows cards over everything else.
    pub(crate) fn new(
        parent: &mut Gd<Node3D>,
        title: &GString,
        cards: &[Card],
        selected: usize,
    ) -> Self {
        let mut layer = Control::new_alloc();
        let mut canvas = CanvasLayer::new_alloc();
        canvas.add_child(&layer);
        parent.add_child(&canvas);
        layer.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut shade = ColorRect::new_alloc();
        shade.set_color(Color::from_rgba(0.09, 0.05, 0.08, 0.72));
        shade.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        layer.add_child(&shade);
        let lines = [(66, GOLD, 0.05, 0.22), (26, PAPER, 0.86, 0.96)];
        let [mut heading, hint] = lines.map(|(size, color, top, bottom)| {
            let mut label = label(size, color);
            label.set_anchor_and_offset(Side::RIGHT, 0.94, 0.0);
            label.set_anchor_and_offset(Side::LEFT, 0.06, 0.0);
            // An anchor cannot pass the opposite one, so the lower one goes first.
            label.set_anchor_and_offset(Side::BOTTOM, bottom, 0.0);
            label.set_anchor_and_offset(Side::TOP, top, 0.0);
            layer.add_child(&label);
            label
        });
        heading.set_text(title);
        let count = u8::try_from(cards.len()).map_or(1.0, f32::from);
        let width = count.mul_add(CARD.x + GAP, -GAP);
        let fit = (WIDEST / width).min(1.0);
        let mut left = width * -0.5 * fit;
        let shown = cards
            .iter()
            .map(|content| {
                let mut frame = StyleBoxFlat::new_gd();
                frame.set_bg_color(PAPER);
                frame.set_corner_radius_all(18);
                frame.set_border_color(GOLD);
                let (panel, text) = card(content, &frame);
                layer.add_child(&panel);
                // Panels grow from their middle, so they keep their full size here.
                let place = Vector2::new((CARD.x * 0.5).mul_add(fit - 1.0, left), CARD.y * -0.5);
                left = (CARD.x + GAP).mul_add(fit, left);
                Shown {
                    panel,
                    text,
                    frame,
                    place,
                    locked: content.locked,
                }
            })
            .collect();
        Self {
            canvas,
            layer,
            heading,
            hint,
            shown,
            selected,
            age: 0.0,
            fit,
            dial: None,
            moved: false,
        }
    }

    /// Adds a row of care levels, of which the first `open` ones can be picked.
    pub(crate) fn add_dial(&mut self, count: usize, open: usize, level: usize) {
        self.dial = Some(Dial::new(&mut self.layer, count, open, level));
        for card in &mut self.shown {
            card.place.y += LOWERED;
        }
        self.heading.set_anchor_and_offset(Side::TOP, 0.02, 0.0);
        self.heading.set_anchor_and_offset(Side::BOTTOM, 0.12, 0.0);
    }

    /// The care level, counted from 0.
    pub(crate) fn level(&self) -> usize {
        self.dial.as_ref().map_or(0, |dial| dial.level)
    }

    pub(crate) fn describe_level(&mut self, title: &GString, text: &GString) {
        if let Some(dial) = &mut self.dial {
            dial.title.set_text(title);
            dial.text.set_text(text);
        }
    }

    pub(crate) fn set_text(&mut self, card: usize, text: &GString) {
        if let Some(card) = self.shown.get_mut(card) {
            card.text.set_text(text);
        }
    }

    /// Explains the buttons of the device that the player uses now.
    pub(crate) fn show_device(&mut self, device: Device) {
        let key = if self.dial.is_some() {
            "menu.controls_trip"
        } else {
            "menu.controls"
        };
        let text = device.name_buttons(&self.hint.tr(key));
        self.hint.set_text(&text);
    }

    /// Returns the chosen card.
    pub(crate) fn update(&mut self, seconds: f32) -> Option<usize> {
        self.age += seconds;
        let before = (self.selected, self.level());
        let input = Input::singleton();
        let last = self.shown.len().saturating_sub(1);
        if input.is_action_just_pressed("ui_left") {
            self.selected = self.selected.saturating_sub(1);
        } else if input.is_action_just_pressed("ui_right") {
            self.selected = (self.selected + 1).min(last);
        }
        let mouse = self.layer.get_local_mouse_position();
        let moved = input.get_last_mouse_velocity() != Vector2::ZERO;
        let middle = self.layer.get_size() * 0.5;
        let mut pointed = None;
        for (index, card) in self.shown.iter_mut().enumerate() {
            let place = middle + card.place;
            let rest = CARD * (0.5 * (1.0 - self.fit));
            if Rect2::new(place + rest, CARD * self.fit).contains_point(mouse) {
                pointed = Some(index);
            }
            let chosen = index == self.selected;
            let pulse = (self.age * 4.0).sin().mul_add(0.008, 1.05);
            let size = self.fit * if chosen { pulse } else { 0.94 };
            card.panel.set_scale(Vector2::splat(size));
            card.panel.set_position(place);
            card.panel.set_modulate(if card.locked {
                Color::from_rgb(0.42, 0.4, 0.42)
            } else if chosen {
                Color::WHITE
            } else {
                Color::from_rgb(0.68, 0.64, 0.62)
            });
            card.frame.set_border_width_all(if chosen { 9 } else { 0 });
        }
        if let Some(index) = pointed.filter(|_| moved) {
            self.selected = index;
        }
        let click = input.is_action_just_pressed("fire");
        let width = self.layer.get_size().x;
        if let Some(dial) = &mut self.dial {
            dial.update(width, mouse, click);
        }
        self.moved = before != (self.selected, self.level());
        let open = self
            .shown
            .get(self.selected)
            .is_some_and(|card| !card.locked);
        let clicked = pointed == Some(self.selected) && click;
        // Whoever still holds the button from the game must not choose by accident.
        let ready = self.age > 0.3;
        (ready && open && (clicked || input.is_action_just_pressed("confirm")))
            .then_some(self.selected)
    }

    pub(crate) fn close(mut self) {
        self.canvas.queue_free();
    }
}
