//! The kill streak: as long as enough enemies fall, the number grows, and the titles get worse.

use game_sim::{Event, World};
use godot::classes::{ColorRect, Control};
use godot::prelude::*;

use super::{Scene, anchor};
use crate::texts::number;
use crate::ui::theme::{self, Font, rect};
use crate::ui::words::Words;

/// Kills for the next title. The titles are `combo.1`, `combo.2`, and so on.
const RANKS: [u32; 9] = [25, 50, 100, 250, 500, 1000, 2500, 5000, 10_000];
/// Fewer kills are nothing special.
const SHOWN_FROM: u32 = 10;
/// A streak ends after this many seconds without a kill. The longer it is, the harder.
const FIRST_SECONDS: f32 = 2.6;
const LAST_SECONDS: f32 = 1.3;
const FADE_SECONDS: f32 = 0.5;
const WIDTH: f32 = 420.0;
const COLORS: [Color; 4] = [
    theme::PAPER,
    theme::GOLD,
    Color::from_rgb(1.0, 0.55, 0.2),
    Color::from_rgb(1.0, 0.32, 0.36),
];

#[derive(Default)]
struct Streak {
    kills: u32,
    /// Seconds until it ends.
    left: f32,
}

/// Giants are enemies, too: their `GiantDied` comes on top of an `EnemyDied` and does not count.
fn dead(events: &[Event]) -> u32 {
    let is_dead = |event: &&Event| matches!(event, Event::EnemyDied { .. });
    u32::try_from(events.iter().filter(is_dead).count()).unwrap_or(u32::MAX)
}

/// How many titles this many kills are worth.
fn rank(kills: u32) -> usize {
    RANKS.iter().filter(|goal| kills >= **goal).count()
}

fn patience(kills: u32) -> f32 {
    let steps = u8::try_from(rank(kills)).map_or(0.0, f32::from);
    steps.mul_add(-0.15, FIRST_SECONDS).max(LAST_SECONDS)
}

impl Streak {
    /// Returns whether there is a new title.
    fn add(&mut self, kills: u32) -> bool {
        if kills == 0 {
            return false;
        }
        let before = rank(self.kills);
        self.kills += kills;
        self.left = patience(self.kills);
        rank(self.kills) > before
    }

    fn update(&mut self, seconds: f32) {
        self.left -= seconds;
        if self.left < -FADE_SECONDS {
            self.kills = 0;
        }
    }
}

pub(super) struct Combo {
    streak: Streak,
    view: Gd<Control>,
    count: Words,
    title: Words,
    bar: Gd<ColorRect>,
    shown: u32,
    rank: usize,
    /// The number jumps with every kill.
    jump: f32,
}

impl Combo {
    pub(super) fn new(page: &mut Gd<Control>) -> Self {
        let mut corner = anchor(page, 1.0, 0.0);
        let view = Control::new_alloc();
        theme::place(&mut corner, &view, rect(-WIDTH - 24.0, 262.0, WIDTH, 150.0));
        let mut inside = view.clone();
        inside.set_pivot_offset(Vector2::new(WIDTH, 60.0));
        let look = (Font::Slab, 66, theme::PAPER);
        let count = Words::line(&mut inside, look, rect(0.0, 0.0, WIDTH, 84.0));
        let look = (Font::Slab, 27, theme::PAPER);
        let title = Words::line(&mut inside, look, rect(0.0, 84.0, WIDTH, 38.0));
        let mut bar = ColorRect::new_alloc();
        theme::place(&mut inside, &bar, rect(0.0, 126.0, WIDTH, 8.0));
        bar.set_color(theme::GOLD);
        Self {
            streak: Streak::default(),
            view,
            count: count.right().outlined(16),
            title: title.right().outlined(9),
            bar,
            shown: 0,
            rank: 0,
            jump: 0.0,
        }
    }

    pub(super) fn start(&mut self) {
        self.streak = Streak::default();
    }

    /// Returns the number of the title when there is a new one.
    pub(super) fn react(&mut self, world: &World) -> Option<usize> {
        let kills = dead(world.events());
        if kills > 0 {
            self.jump = 1.0;
        }
        let is_new = self.streak.add(kills);
        is_new.then(|| rank(self.streak.kills))
    }

    pub(super) fn draw(&mut self, scene: &Scene<'_>) {
        // Nobody loses a streak while choosing a card.
        if scene.world.draft().is_none() {
            self.streak.update(scene.seconds);
        }
        self.jump = scene.seconds.mul_add(-7.0, self.jump).max(0.0);
        let Streak { kills, left } = self.streak;
        self.view
            .set_visible(kills >= SHOWN_FROM && scene.is_running());
        if kills != self.shown {
            self.shown = kills;
            let count = number(&self.view, kills.into());
            self.count.set(&GString::from(format!("×{count}").as_str()));
        }
        let rank = rank(kills);
        if rank != self.rank {
            self.rank = rank;
            let title = if rank == 0 {
                GString::new()
            } else {
                self.view.tr(&format!("combo.{rank}"))
            };
            self.title.set(&title);
            let color = COLORS.get(rank.div_ceil(3)).copied();
            let color = color.unwrap_or(theme::RED);
            for words in [&mut self.count, &mut self.title] {
                words.label().add_theme_color_override("font_color", color);
            }
            if rank > 0 {
                let mut title = self.title.label().clone().upcast::<Control>();
                title.set_pivot_offset(Vector2::new(WIDTH, 19.0));
                theme::slam(&mut title);
            }
        }
        let share = (left / patience(kills)).clamp(0.0, 1.0);
        self.bar.set_size(Vector2::new(WIDTH * share, 8.0));
        self.bar
            .set_position(Vector2::new(WIDTH * (1.0 - share), 126.0));
        let shown = (left / FADE_SECONDS + 1.0).clamp(0.0, 1.0);
        self.view
            .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, shown));
        self.view
            .set_scale(Vector2::splat(self.jump.mul_add(0.08, 1.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::{FADE_SECONDS, RANKS, Streak, dead, patience, rank};
    use game_sim::{Event, Vec2};

    #[test]
    fn a_giant_counts_once() {
        let position = Vec2::ZERO;
        let died = Event::EnemyDied {
            id: 1,
            kind: 0,
            elite: None,
            position,
            velocity: position,
        };
        assert_eq!(dead(&[died, Event::GiantDied { position }]), 1);
    }

    #[test]
    fn streaks_end_without_kills() {
        let mut streak = Streak::default();
        assert!(!streak.add(24));
        assert!(streak.add(1) && !streak.add(1), "one title at a time");
        streak.update(patience(26) - 0.1);
        assert_eq!(streak.kills, 26);
        streak.update(0.2 + FADE_SECONDS);
        assert_eq!(streak.kills, 0);
    }

    #[test]
    fn long_streaks_need_quick_kills_and_every_title_has_a_text() {
        assert!(patience(10_000) < patience(10));
        for texts in [
            include_str!("../../../../godot/translations/en.po"),
            include_str!("../../../../godot/translations/de.po"),
        ] {
            for goal in RANKS {
                assert!(texts.contains(&format!("\"combo.{}\"", rank(goal))));
            }
        }
    }
}
