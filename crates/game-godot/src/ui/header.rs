//! The title of a screen, and what is left in the coffee fund.

use godot::classes::{Control, Panel};
use godot::prelude::*;

use super::sheet::Sheet;
use super::theme::{self, Font};
use super::words::Words;
use crate::texts::number;

/// The wallet in the upper right corner, and the bottle in it.
const WALLET: Rect2 = Rect2::new(Vector2::new(1580.0, 34.0), Vector2::new(244.0, 84.0));
const BOTTLE: f32 = 68.0;
/// Seconds until the number has arrived at the new amount.
const COUNT_SECONDS: f32 = 0.7;

pub(crate) struct Header {
    wallet: Gd<Panel>,
    amount: Words,
    shown: f32,
    speed: f32,
    bottles: u32,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "nobody notices a missing bottle while the number runs"
)]
const fn exact(bottles: u32) -> f32 {
    bottles as f32
}

impl Header {
    pub(crate) fn new(sheet: &mut Sheet, title: &GString, text: &GString, bottles: u32) -> Self {
        let page = &mut sheet.page;
        let area = theme::rect(96.0, 24.0, 1440.0, 80.0);
        Words::line(page, (Font::Slab, 58, theme::GOLD), area)
            .outlined(14)
            .with(title);
        let area = theme::rect(96.0, 104.0, 1440.0, 46.0);
        Words::line(page, (Font::Text, 28, theme::PAPER), area)
            .outlined(8)
            .with(text);
        let mut wallet = theme::panel(&theme::paper());
        theme::place(page, &wallet, WALLET);
        wallet.set_pivot_offset(WALLET.size * 0.5);
        wallet.set_rotation_degrees(1.2);
        let mut inside = wallet.clone().upcast::<Control>();
        theme::image(
            &mut inside,
            "sign_bottle",
            theme::rect(6.0, 8.0, BOTTLE, BOTTLE),
        );
        let area = theme::rect(78.0, 0.0, WALLET.size.x - 96.0, WALLET.size.y);
        let amount = Words::line(&mut inside, (Font::Slab, 40, theme::INK), area).centered();
        let mut header = Self {
            wallet,
            amount,
            shown: exact(bottles),
            speed: 0.0,
            bottles,
        };
        header.write();
        header
    }

    /// Counts to a new amount.
    pub(crate) fn pay(&mut self, bottles: u32) {
        self.bottles = bottles;
        self.speed = (exact(bottles) - self.shown).abs() / COUNT_SECONDS;
    }

    fn write(&mut self) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "never negative, and only a number on its way"
        )]
        let shown = if (self.shown - exact(self.bottles)).abs() < 0.5 {
            self.bottles
        } else {
            self.shown as u32
        };
        let root = self.wallet.clone();
        self.amount.set(&number(&root, u64::from(shown)));
    }

    pub(crate) fn update(&mut self, seconds: f32) {
        let goal = exact(self.bottles);
        let moving = (self.shown - goal).abs() > 0.5;
        if moving {
            let step = self.speed * seconds;
            self.shown = if self.shown > goal {
                (self.shown - step).max(goal)
            } else {
                (self.shown + step).min(goal)
            };
            self.write();
        }
        self.wallet
            .set_scale(Vector2::splat(if moving { 1.06 } else { 1.0 }));
    }
}
