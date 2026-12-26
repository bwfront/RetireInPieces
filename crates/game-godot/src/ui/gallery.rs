//! Photos of models, taken once. A 3D model in every card would cost a frame, a picture does not.

use std::collections::{BTreeMap, VecDeque};

use godot::classes::{CanvasLayer, Control, DisplayServer, ImageTexture, Texture2D};
use godot::prelude::*;

use super::preview::Preview;
use super::theme;

/// A photo is ready after this many frames.
const DEVELOPING: u8 = 3;
/// Slow graphics cards may need longer. After this many frames, there is really nothing to see.
const PATIENCE: u8 = 120;
/// Half the size of the pictures in pixels.
const SIZE: f32 = 224.0;

struct Shot {
    name: String,
    frame: Gd<Control>,
    preview: Preview,
    age: u8,
}

pub(crate) struct Gallery {
    /// Nobody sees it.
    studio: Gd<CanvasLayer>,
    waiting: VecDeque<String>,
    now: Option<Shot>,
    prints: BTreeMap<String, Gd<Texture2D>>,
}

impl Gallery {
    /// Takes pictures of these models, one after the other.
    pub(crate) fn new(root: &Gd<Node3D>, names: impl IntoIterator<Item = String>) -> Self {
        let mut studio = CanvasLayer::new_alloc();
        studio.set_visible(false);
        root.clone().add_child(&studio);
        // Without a graphics card, there is nothing to take a picture of.
        let is_blind = DisplayServer::singleton().get_name() == "headless";
        let names = names.into_iter().filter(|_| !is_blind);
        Self {
            studio,
            waiting: names.collect(),
            now: None,
            prints: BTreeMap::new(),
        }
    }

    /// Call once per frame.
    pub(crate) fn update(&mut self) {
        if let Some(mut shot) = self.now.take() {
            shot.age += 1;
            if shot.age < DEVELOPING {
                self.now = Some(shot);
                return;
            }
            let print = shot.preview.photo();
            let is_empty = print.as_ref().is_none_or(|image| image.is_invisible());
            if is_empty && shot.age < PATIENCE {
                self.now = Some(shot);
                return;
            }
            let print = print.and_then(|image| ImageTexture::create_from_image(&image));
            if let Some(print) = print {
                self.prints.insert(shot.name, print.upcast());
            }
            shot.frame.queue_free();
        }
        let Some(name) = self.waiting.pop_front() else {
            return;
        };
        let mut frame = Control::new_alloc();
        self.studio.add_child(&frame);
        let mut preview = Preview::new(&mut frame, theme::rect(0.0, 0.0, SIZE, SIZE));
        preview.keep_going();
        preview.show(Some(&name));
        self.now = Some(Shot {
            name,
            frame,
            preview,
            age: 0,
        });
    }

    /// The photo of a model, or the drawn picture with this name.
    pub(crate) fn picture(&self, name: &str) -> Option<Gd<Texture2D>> {
        let print = self.prints.get(name).cloned();
        print.or_else(|| theme::picture(name))
    }
}
