//! Colors, fonts, panels, labels, and stamps.

use godot::builtin::Side;
use godot::classes::canvas_item::TextureFilter;
use godot::classes::text_server::AutowrapMode;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::{
    CanvasItem, Control, FontFile, Label, Panel, RichTextLabel, Shader, ShaderMaterial,
    StyleBoxFlat, Texture2D, TextureRect, ThemeDb,
};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

pub(crate) const INK: Color = Color::from_rgb(0.165, 0.114, 0.094);
pub(crate) const FADED_INK: Color = Color::from_rgb(0.42, 0.35, 0.31);
pub(crate) const PAPER: Color = Color::from_rgb(0.965, 0.945, 0.894);
pub(crate) const OLD_PAPER: Color = Color::from_rgb(0.87, 0.82, 0.73);
pub(crate) const GOLD: Color = Color::from_rgb(1.0, 0.776, 0.102);
pub(crate) const ORANGE: Color = Color::from_rgb(0.95, 0.44, 0.165);
pub(crate) const RED: Color = Color::from_rgb(0.784, 0.212, 0.173);
pub(crate) const GREEN: Color = Color::from_rgb(0.29, 0.5, 0.2);
/// The sky after sunset, for everything behind the paper.
pub(crate) const DUSK: Color = Color::from_rgb(0.13, 0.066, 0.115);

/// Ink never covers rubber stamps completely.
const STAMP_INK: &str = "
shader_type canvas_item;
float grain(vec2 at) { return fract(sin(dot(floor(at), vec2(12.9898, 78.233))) * 43758.5453); }
float cloud(vec2 at) {
    vec2 cell = floor(at), part = smoothstep(0.0, 1.0, fract(at));
    return mix(mix(grain(cell), grain(cell + vec2(1.0, 0.0)), part.x),
        mix(grain(cell + vec2(0.0, 1.0)), grain(cell + vec2(1.0, 1.0)), part.x), part.y);
}
varying vec2 place;
void vertex() { place = VERTEX; }
void fragment() {
    float worn = cloud(place * 0.09) * 0.55 + cloud(place * 0.45) * 0.45;
    COLOR.a *= mix(0.25, 0.95, smoothstep(0.16, 0.36, worn));
}
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Font {
    /// Headlines.
    Slab,
    /// Everything that has to be read quickly.
    Text,
    /// What an official has typed into a form.
    Typewriter,
}

pub(crate) fn font(font: Font) -> Option<Gd<FontFile>> {
    let name = match font {
        Font::Slab => "AlfaSlabOne-Regular",
        Font::Text => "BarlowSemiCondensed-SemiBold",
        Font::Typewriter => "CourierPrime-Bold",
    };
    try_load(&format!("res://assets/fonts/{name}.ttf")).ok()
}

/// Makes the text font the one that everything uses without asking. The project settings cannot do
/// that: Godot reads them before it has imported the font for the first time.
pub(crate) fn install() {
    let theme = ThemeDb::singleton().get_default_theme();
    if let (Some(mut theme), Some(font)) = (theme, font(Font::Text)) {
        theme.set_default_font(&font);
    }
}

/// A picture from `tools/ui/build.py`.
pub(crate) fn picture(name: &str) -> Option<Gd<Texture2D>> {
    try_load(&format!("res://assets/ui/{name}.png")).ok()
}

/// Places a picture as large as it fits into the area. Nothing is visible when it does not exist.
pub(crate) fn image(parent: &mut Gd<Control>, name: &str, area: Rect2) -> Gd<TextureRect> {
    let mut image = TextureRect::new_alloc();
    image.set_expand_mode(ExpandMode::IGNORE_SIZE);
    image.set_stretch_mode(StretchMode::KEEP_ASPECT_CENTERED);
    image.set_texture_filter(TextureFilter::LINEAR_WITH_MIPMAPS);
    if let Some(picture) = picture(name) {
        image.set_texture(&picture);
    }
    place(parent, &image, area);
    image
}

/// Marks something with news. It is centered at a place.
pub(crate) fn badge(parent: &mut Gd<Control>, at: Vector2, size: f32) -> Gd<TextureRect> {
    let area = Rect2::new(at - Vector2::splat(size * 0.5), Vector2::splat(size));
    image(parent, "sign_news", area)
}

/// Gives an existing label another font.
pub(crate) fn write_in(label: &mut Gd<Label>, kind: Font) {
    if let Some(font) = font(kind) {
        label.add_theme_font_override("font", &font);
    }
}

/// A label that wraps its lines and starts at the upper left corner.
pub(crate) fn label(kind: Font, size: i32, color: Color) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_autowrap_mode(AutowrapMode::WORD_SMART);
    label.add_theme_font_size_override("font_size", size);
    label.add_theme_color_override("font_color", color);
    label.add_theme_constant_override("line_spacing", 0);
    write_in(&mut label, kind);
    label
}

pub(crate) fn center(label: &mut Gd<Label>) {
    label.set_horizontal_alignment(HorizontalAlignment::CENTER);
    label.set_vertical_alignment(VerticalAlignment::CENTER);
}

/// Dark edges, for text directly on top of the town.
pub(crate) fn outline(label: &mut Gd<Label>, width: i32) {
    label.add_theme_constant_override("outline_size", width);
    label.add_theme_color_override("font_outline_color", INK);
}

/// The same for text with icons.
pub(crate) fn outline_rich(label: &mut Gd<RichTextLabel>, width: i32) {
    label.add_theme_constant_override("outline_size", width);
    label.add_theme_color_override("font_outline_color", INK);
}

pub(crate) const fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect2 {
    Rect2::new(Vector2::new(x, y), Vector2::new(width, height))
}

/// Puts something on a page, or into another control.
pub(crate) fn place<T: Inherits<Control>>(parent: &mut Gd<Control>, child: &Gd<T>, area: Rect2) {
    let mut child = child.clone().upcast::<Control>();
    parent.add_child(&child);
    // `set_size` would remember how high a text was before it knew its width.
    let end = area.end();
    child.set_offset(Side::LEFT, area.position.x);
    child.set_offset(Side::TOP, area.position.y);
    child.set_offset(Side::RIGHT, end.x);
    child.set_offset(Side::BOTTOM, end.y);
}

/// A flat surface with round corners.
pub(crate) fn surface(color: Color, radius: i32) -> Gd<StyleBoxFlat> {
    let mut style = StyleBoxFlat::new_gd();
    style.set_bg_color(color);
    style.set_corner_radius_all(radius);
    style.set_border_color(INK);
    style
}

/// A sheet of paper that lies on something.
pub(crate) fn paper() -> Gd<StyleBoxFlat> {
    let mut style = surface(PAPER, 6);
    style.set_shadow_color(Color::from_rgba(0.05, 0.02, 0.04, 0.55));
    style.set_shadow_size(16);
    style.set_shadow_offset(Vector2::new(5.0, 9.0));
    style
}

pub(crate) fn panel(style: &Gd<StyleBoxFlat>) -> Gd<Panel> {
    let mut panel = Panel::new_alloc();
    panel.add_theme_stylebox_override("panel", style);
    panel
}

/// A thin line, as on every form.
pub(crate) fn rule(parent: &mut Gd<Control>, x: f32, y: f32, width: f32) {
    let line = panel(&surface(FADED_INK, 0));
    place(parent, &line, rect(x, y, width, 2.0));
}

/// The ink of a stamp, for a node and everything below it.
fn wet<T: Inherits<CanvasItem>>(node: &Gd<T>) {
    let mut shader = Shader::new_gd();
    shader.set_code(STAMP_INK);
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(&shader);
    node.clone().upcast::<CanvasItem>().set_material(&material);
}

/// How large one line may be so that it fits into the room.
fn fitting(kind: Font, text: &GString, size: i32, room: f32) -> i32 {
    let Some(font) = font(kind) else { return size };
    let width = font.get_string_size_ex(text).font_size(size).done().x;
    if width <= room {
        return size;
    }
    // Rounded down, so that it surely fits.
    #[expect(clippy::cast_possible_truncation, reason = "font sizes are small")]
    let smaller = (f64::from(size) * f64::from(room / width)) as i32;
    smaller.max(1)
}

/// Somebody at the ministry has decided something. The stamp is centered in the area, always on one
/// line: rubber does not wrap.
pub(crate) fn stamp(
    parent: &mut Gd<Control>,
    text: &GString,
    size: i32,
    color: Color,
    area: Rect2,
) -> Gd<Control> {
    let mut frame = surface(Color::TRANSPARENT_BLACK, 10);
    frame.set_draw_center(false);
    frame.set_border_color(color);
    frame.set_border_width_all((size / 8).max(3));
    let mut stamp = panel(&frame).upcast::<Control>();
    wet(&stamp);
    let fitting = fitting(Font::Slab, text, size, area.size.x - 32.0);
    let mut words = label(Font::Slab, fitting, color);
    words.set_autowrap_mode(AutowrapMode::OFF);
    center(&mut words);
    words.set_text(text);
    wet(&words);
    place(&mut stamp, &words, Rect2::new(Vector2::ZERO, area.size));
    place(parent, &stamp, area);
    stamp.set_pivot_offset(area.size * 0.5);
    stamp.set_rotation_degrees(-6.0);
    stamp
}

/// Lets a stamp hit the paper.
pub(crate) fn slam(stamp: &mut Gd<Control>) {
    use godot::classes::tween::{EaseType, TransitionType};
    if !stamp.is_inside_tree() {
        return;
    }
    stamp.set_scale(Vector2::splat(2.6));
    stamp.set_modulate(Color::TRANSPARENT_WHITE);
    let mut tween = stamp.create_tween();
    tween.set_parallel();
    tween.set_trans(TransitionType::BACK);
    tween.set_ease(EaseType::OUT);
    let (scale, shown) = (Vector2::ONE.to_variant(), Color::WHITE.to_variant());
    tween.tween_property(&*stamp, "scale", &scale, 0.22);
    tween.tween_property(&*stamp, "modulate", &shown, 0.1);
}

/// A little jump, for something that has just changed.
pub(crate) fn bounce(node: &mut Gd<Control>) {
    if !node.is_inside_tree() {
        return;
    }
    let middle = node.get_size() * 0.5;
    node.set_pivot_offset(middle);
    let mut tween = node.create_tween();
    for (size, seconds) in [(1.05, 0.06), (1.0, 0.12)] {
        let size = Vector2::splat(size).to_variant();
        tween.tween_property(&*node, "scale", &size, seconds);
    }
}

/// Says no without words.
pub(crate) fn shake(node: &mut Gd<Control>) {
    if !node.is_inside_tree() {
        return;
    }
    let mut tween = node.create_tween();
    let rest = node.get_position();
    for shift in [14.0, -12.0, 8.0, -5.0, 0.0] {
        let place = (rest + Vector2::new(shift, 0.0)).to_variant();
        tween.tween_property(&*node, "position", &place, 0.05);
    }
}
