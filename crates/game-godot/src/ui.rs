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
//! - [`catalog`]: a grid of items with tabs, prices, a detail panel, and a turning 3D model.
//! - [`preview`]: the 3D model on its own.
//! - [`curtain`]: hides the screen while a new town is built.
//!
//! How to add a screen is explained in [`crate::menus`].

pub(crate) mod catalog;
pub(crate) mod curtain;
pub(crate) mod icons;
pub(crate) mod list;
pub(crate) mod nav;
pub(crate) mod preview;
pub(crate) mod sheet;
pub(crate) mod text;
pub(crate) mod theme;

/// A small number of things as a measure.
pub(crate) fn many(count: usize) -> f32 {
    u16::try_from(count).map_or(0.0, f32::from)
}
