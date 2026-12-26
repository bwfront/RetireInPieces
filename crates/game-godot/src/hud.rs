//! Everything on top of the running game. Each part sticks to its own corner of the window, so that
//! nothing overlaps on wide screens.
//!
//! [`top`] is the level bar with the time and the team, [`belt`] what the player carries,
//! [`vitals`] how the player is doing, [`combo`] the kill streak, and [`notices`] what somebody has to say.

mod belt;
mod combo;
mod gadget_slot;
mod notices;
mod top;
mod vitals;

use game_sim::{Player, Vec2, World};
use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{Camera3D, CanvasLayer, Control};
use godot::prelude::*;

use self::belt::Belt;
use self::combo::Combo;
use self::notices::Notices;
use self::top::Top;
use self::vitals::Vitals;
use crate::device::Device;
use crate::names::heir;
use crate::ui::gallery::Gallery;

/// What the parts need for a new picture.
pub(crate) struct Scene<'a> {
    pub(crate) world: &'a World,
    /// The player at this computer.
    pub(crate) local: usize,
    /// Where this player stands in the picture.
    pub(crate) feet: Vec2,
    pub(crate) camera: &'a Gd<Camera3D>,
    pub(crate) gallery: &'a Gallery,
    pub(crate) seconds: f32,
}

impl Scene<'_> {
    fn player(&self) -> Option<&Player> {
        self.world.players().get(self.local)
    }

    const fn is_running(&self) -> bool {
        self.world.mission().outcome.is_none()
    }
}

pub(crate) struct Hud {
    layer: Gd<CanvasLayer>,
    vitals: Vitals,
    top: Top,
    belt: Belt,
    combo: Combo,
    notices: Notices,
    device: Device,
}

/// The full name of the pensioner somebody plays right now.
fn name(world: &World, player: usize) -> String {
    let player = world.players().get(player);
    let character = player.and_then(|own| world.balance().characters.get(own.character));
    let character = character.map_or("", |character| character.id.as_str());
    heir(character, player.map_or(0, |player| player.generation))
}

/// Nothing to look at, but a place in the window that others can stick to. 0 is left and top, 1 is
/// right and bottom.
fn anchor(page: &mut Gd<Control>, x: f32, y: f32) -> Gd<Control> {
    let mut anchor = Control::new_alloc();
    anchor.set_mouse_filter(MouseFilter::IGNORE);
    page.add_child(&anchor);
    for (side, share) in [
        (Side::LEFT, x),
        (Side::RIGHT, x),
        (Side::TOP, y),
        (Side::BOTTOM, y),
    ] {
        anchor.set_anchor(side, share);
        anchor.set_offset(side, 0.0);
    }
    anchor
}

impl Hud {
    pub(crate) fn new(root: &Gd<Node3D>, device: Device) -> Option<Self> {
        let mut layer = root.try_get_node_as::<CanvasLayer>("Hud")?;
        layer.set_visible(false);
        let mut page = Control::new_alloc();
        page.set_mouse_filter(MouseFilter::IGNORE);
        layer.add_child(&page);
        page.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        Some(Self {
            layer,
            vitals: Vitals::new(&mut page),
            top: Top::new(&mut page),
            belt: Belt::new(&mut page),
            combo: Combo::new(&mut page),
            notices: Notices::new(&mut page),
            device,
        })
    }

    /// Writes the texts again after the language has changed.
    pub(crate) const fn translate(&mut self) {
        self.notices.forget();
    }

    /// Shows the buttons of the device that the player uses now.
    pub(crate) fn show_device(&mut self, device: Device) {
        if device != self.device {
            self.device = device;
            self.notices.explain();
        }
    }

    /// What the player wants to have on their graves.
    pub(crate) fn set_epitaph(&mut self, id: Option<&str>) {
        self.notices.set_epitaph(id);
    }

    /// Gets ready for a run.
    pub(crate) fn start(&mut self) {
        self.notices.start();
        self.top.start();
        self.combo.start();
    }

    pub(crate) fn hide(&mut self) {
        self.layer.set_visible(false);
    }

    /// Whether everybody has seen how the run has ended.
    pub(crate) const fn is_over(&self, is_impatient: bool) -> bool {
        self.notices.is_over(is_impatient)
    }

    /// Returns the number of the title when the kill streak has reached a new one.
    pub(crate) fn react(&mut self, world: &World, local: usize) -> Option<usize> {
        self.notices.react(world, local, self.device);
        self.vitals.react(world, local);
        self.top.react(world);
        self.combo.react(world)
    }

    pub(crate) fn draw(&mut self, scene: &Scene<'_>) {
        self.layer.set_visible(true);
        self.top.draw(scene);
        self.belt.draw(scene);
        self.combo.draw(scene);
        self.vitals.draw(scene, self.device);
        self.notices.draw(scene, self.device);
    }
}
