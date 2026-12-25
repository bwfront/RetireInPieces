//! Text that always fits into its place: it gets smaller instead of running over the edge.

use godot::classes::text_server::AutowrapMode;
use godot::classes::{Control, Label};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use super::theme::{self, Font};

/// Letters never become smaller than this share of what was planned.
const SMALLEST: f32 = 0.55;

/// A label that knows how much room it has.
pub(crate) struct Words {
    label: Gd<Label>,
    font: Font,
    size: i32,
    room: Vector2,
    wraps: bool,
    shown: GString,
}

/// How large the text may be. `None` for the width of a single line that does not wrap.
pub(crate) fn fitting(font: Font, text: &GString, size: i32, room: Vector2, wraps: bool) -> i32 {
    let Some(font) = theme::font(font) else {
        return size;
    };
    let planned = u8::try_from(size).map_or(1.0, f32::from);
    let fits = |size: i32| {
        if wraps {
            let whole = font.get_multiline_string_size_ex(text);
            let whole = whole.width(room.x).font_size(size).done();
            let longest = text.to_string();
            let words = longest.split_whitespace();
            // Lines may also end after a hyphen.
            let words = words.flat_map(|word| word.split_inclusive('-'));
            let longest = words.map(|word| {
                let word = GString::from(word);
                font.get_string_size_ex(&word).font_size(size).done().x
            });
            whole.y <= room.y + 2.0 && longest.fold(0.0, f32::max) <= room.x
        } else {
            font.get_string_size_ex(text).font_size(size).done().x <= room.x
        }
    };
    let mut best = size;
    while !fits(best) && u8::try_from(best).map_or(0.0, f32::from) > planned * SMALLEST {
        best -= 1;
    }
    best
}

impl Words {
    /// Several lines that begin at the upper left corner of the area.
    pub(crate) fn new(
        parent: &mut Gd<Control>,
        (font, size, color): (Font, i32, Color),
        area: Rect2,
    ) -> Self {
        let label = theme::label(font, size, color);
        theme::place(parent, &label, area);
        Self {
            label,
            font,
            size,
            room: area.size,
            wraps: true,
            shown: GString::new(),
        }
    }

    /// A single line in the vertical middle of the area.
    pub(crate) fn line(parent: &mut Gd<Control>, look: (Font, i32, Color), area: Rect2) -> Self {
        let mut words = Self::new(parent, look, area);
        words.wraps = false;
        words.label.set_autowrap_mode(AutowrapMode::OFF);
        words
            .label
            .set_vertical_alignment(VerticalAlignment::CENTER);
        words
    }

    /// Text in the middle of the area, in both directions.
    pub(crate) fn centered(mut self) -> Self {
        theme::center(&mut self.label);
        self
    }

    /// Text in the vertical middle.
    pub(crate) fn level(mut self) -> Self {
        self.label.set_vertical_alignment(VerticalAlignment::CENTER);
        self
    }

    pub(crate) fn right(mut self) -> Self {
        self.label
            .set_horizontal_alignment(HorizontalAlignment::RIGHT);
        self
    }

    /// With dark edges, for text on top of the town.
    pub(crate) fn outlined(mut self, width: i32) -> Self {
        theme::outline(&mut self.label, width);
        self
    }

    pub(crate) fn with(mut self, text: &GString) -> Self {
        self.set(text);
        self
    }

    pub(crate) fn set(&mut self, text: &GString) {
        if self.shown == *text {
            return;
        }
        self.shown = text.clone();
        let size = fitting(self.font, text, self.size, self.room, self.wraps);
        self.label.add_theme_font_size_override("font_size", size);
        self.label.set_text(text);
    }

    pub(crate) const fn label(&mut self) -> &mut Gd<Label> {
        &mut self.label
    }
}
