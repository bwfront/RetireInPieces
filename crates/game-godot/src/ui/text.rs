//! Text with pictures of buttons in it.

use godot::classes::canvas_item::TextureFilter;
use godot::classes::text_server::AutowrapMode;
use godot::classes::{Control, RichTextLabel};
use godot::global::{HorizontalAlignment, InlineAlignment, VerticalAlignment};
use godot::prelude::*;

use super::icons::{Piece, pieces};
use super::theme::{self, picture};
use crate::device::Device;

/// How much higher than the letters the icons are.
const ICON_SIZE: f32 = 1.42;

/// Shows a translated text such as "Hold {use}: call the bus" with an icon instead of the braces.
/// Call [`IconText::set`] in every frame: it only works when the text or the device has changed.
pub(crate) struct IconText {
    label: Gd<RichTextLabel>,
    /// The height of the letters.
    size: i32,
    shown: Option<(GString, Device)>,
}

impl IconText {
    /// Centered text for a menu.
    pub(crate) fn new(parent: &mut Gd<Control>, size: i32, color: Color, area: Rect2) -> Self {
        let mut label = RichTextLabel::new_alloc();
        label.set_autowrap_mode(AutowrapMode::WORD_SMART);
        label.set_horizontal_alignment(HorizontalAlignment::CENTER);
        label.set_vertical_alignment(VerticalAlignment::CENTER);
        label.add_theme_font_size_override("normal_font_size", size);
        label.add_theme_color_override("default_color", color);
        theme::place(parent, &label, area);
        Self::over(label, size)
    }

    /// Takes over a label from a scene.
    pub(crate) fn over(mut label: Gd<RichTextLabel>, size: i32) -> Self {
        label.set_scroll_active(false);
        label.set_texture_filter(TextureFilter::LINEAR_WITH_MIPMAPS);
        Self {
            label,
            size,
            shown: None,
        }
    }

    pub(crate) const fn label(&mut self) -> &mut Gd<RichTextLabel> {
        &mut self.label
    }

    pub(crate) fn set(&mut self, text: &GString, device: Device) {
        let same = |(old, used): &(GString, Device)| old == text && *used == device;
        if self.shown.as_ref().is_some_and(same) {
            return;
        }
        self.shown = Some((text.clone(), device));
        self.label.clear();
        // Godot measures text in whole pixels.
        let letters = u8::try_from(self.size).map_or(32.0, f32::from);
        let height = (letters * ICON_SIZE).round();
        for piece in pieces(&text.to_string(), device) {
            match piece {
                Piece::Text(text) => self.label.add_text(text),
                Piece::Icon(name) => {
                    let Some(icon) = picture(name) else {
                        continue;
                    };
                    let size = icon.get_size();
                    self.label
                        .add_image_ex(&icon)
                        .width((height * size.x / size.y).round())
                        .height(height)
                        .inline_align(InlineAlignment::CENTER)
                        .done();
                }
            }
        }
    }
}
