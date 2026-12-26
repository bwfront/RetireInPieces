//! The look of all menus, and the parts they are made of. Paper forms, stamps, and a sunset.
//!
//! - [`theme`]: colors, fonts, panels, labels, and stamps. Nothing else decides how things look.
//! - [`text`]: a label that shows buttons as pictures. `{use}` in a translation becomes the icon of
//!   the device in the player's hands; [`icons`] lists all of them. Pictures come from
//!   `tools/ui/build.py`.
//! - [`sheet`]: an empty screen that slides in and out. Everything else is placed on its page,
//!   which always measures 1920 × 1080 and stays in the middle of wider windows.
//! - [`nav`]: what the player does in a menu, no matter with which device.
//! - [`list`]: entries below each other, with or without a value to change.
//! - [`grid`]: cells next to and below each other that scroll. The screen paints them.
//! - [`header`]: the title of a screen, and how many deposit bottles are left.
//! - [`tabs`]: the index cards of a screen with several pages.
//! - [`dossier`]: the paper about the selected thing, and [`action`]: what a button does with it.
//! - [`meter`]: how far something is.
//! - [`words`]: text that gets smaller instead of running over the edge.
//! - [`preview`] and [`podium`]: a 3D model, and a pensioner who poses.
//! - [`goods`]: the picture of everything that can be bought or earned.
//! - [`gallery`]: photos of models that are needed again and again.
//! - [`curtain`]: hides the screen while a new town is built.
//!
//! How to add a screen is explained in [`crate::menus`].

pub(crate) mod action;
pub(crate) mod curtain;
pub(crate) mod dossier;
pub(crate) mod gallery;
pub(crate) mod goods;
pub(crate) mod grid;
pub(crate) mod header;
pub(crate) mod icons;
pub(crate) mod list;
pub(crate) mod meter;
pub(crate) mod nav;
pub(crate) mod podium;
pub(crate) mod preview;
pub(crate) mod sheet;
pub(crate) mod tabs;
pub(crate) mod text;
pub(crate) mod theme;
pub(crate) mod words;

/// A small number of things as a measure.
pub(crate) fn many(count: usize) -> f32 {
    u16::try_from(count).map_or(0.0, f32::from)
}
