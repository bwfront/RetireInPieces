//! Announces what happens next, and shows how a giant or the boss is doing.

use game_sim::{Rank, World};
use godot::classes::text_server::AutowrapMode;
use godot::classes::{ColorRect, Control, Label, Panel, StyleBoxFlat};
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;

use crate::space::ease;
use crate::texts::fill;

const SIGN: Vector2 = Vector2::new(760.0, 128.0);
const SIGN_TOP: f32 = 178.0;
const SHOWN_SECONDS: f32 = 4.2;
const SLIDE_SECONDS: f32 = 0.22;
/// It arrives this much larger.
const POP: f32 = 0.55;
const BAR: Vector2 = Vector2::new(620.0, 20.0);
const BAR_TOP: f32 = 138.0;
const NAME_HEIGHT: f32 = 36.0;
/// What has just been lost stays bright for a moment.
const LOSS_SPEED: f32 = 2.5;

const DARK: Color = Color::from_rgb(0.12, 0.07, 0.08);
const RED: Color = Color::from_rgb(1.0, 0.36, 0.26);
const GOLD: Color = Color::from_rgb(1.0, 0.77, 0.2);
const CREAM: Color = Color::from_rgb(1.0, 0.94, 0.8);

/// What was announced last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum News {
    Nothing,
    /// How to win.
    Goal,
    Episode(usize),
    Finale,
}

pub(crate) struct Tidings {
    layer: Gd<Control>,
    panel: Gd<Panel>,
    title: Gd<Label>,
    text: Gd<Label>,
    last: News,
    age: f32,
    chief: Gd<Label>,
    frame: Gd<ColorRect>,
    lost: Gd<ColorRect>,
    bar: Gd<ColorRect>,
    /// The share of health that the bright part shows.
    recent: f32,
}

fn label(size: i32, color: Color, place: Rect2) -> Gd<Label> {
    let mut label = Label::new_alloc();
    label.set_position(place.position);
    label.set_size(place.size);
    label.set_horizontal_alignment(HorizontalAlignment::CENTER);
    label.set_vertical_alignment(VerticalAlignment::CENTER);
    label.set_autowrap_mode(AutowrapMode::WORD_SMART);
    label.add_theme_font_size_override("font_size", size);
    label.add_theme_color_override("font_color", color);
    label.add_theme_constant_override("outline_size", 8);
    label.add_theme_color_override("font_outline_color", DARK);
    label
}

fn rect(color: Color, place: Rect2) -> Gd<ColorRect> {
    let mut rect = ColorRect::new_alloc();
    rect.set_color(color);
    rect.set_position(place.position);
    rect.set_size(place.size);
    rect
}

/// What there is to announce right now.
fn news(world: &World) -> News {
    let chief = world.chief().map(|enemy| enemy.rank);
    if chief == Some(Rank::Boss) {
        return News::Finale;
    }
    let calm = if world.elapsed() < SHOWN_SECONDS {
        News::Goal
    } else {
        News::Nothing
    };
    world.episode().map_or(calm, News::Episode)
}

/// How large and how visible the sign is at this age.
fn appearance(age: f32) -> (f32, f32) {
    let arrived = (age / SLIDE_SECONDS).clamp(0.0, 1.0);
    let gone = ((SHOWN_SECONDS - age) / SLIDE_SECONDS).clamp(0.0, 1.0);
    ((1.0 - arrived).mul_add(POP, 1.0), arrived.min(gone))
}

impl Tidings {
    pub(crate) fn new(root: &Gd<Node3D>) -> Option<Self> {
        let mut layer = root.try_get_node_as::<Control>("Hud/Markers")?;
        let mut style = StyleBoxFlat::new_gd();
        style.set_bg_color(DARK.with_alpha(0.82));
        style.set_corner_radius_all(14);
        style.set_border_color(GOLD);
        style.set_border_width_all(4);
        let mut panel = Panel::new_alloc();
        panel.add_theme_stylebox_override("panel", &style);
        panel.set_size(SIGN);
        panel.set_pivot_offset(SIGN * 0.5);
        panel.set_visible(false);
        let line = |top: f32, height: f32| {
            Rect2::new(Vector2::new(18.0, top), Vector2::new(SIGN.x - 36.0, height))
        };
        let title = label(44, GOLD, line(6.0, 60.0));
        let text = label(23, CREAM, line(66.0, SIGN.y - 72.0));
        panel.add_child(&title);
        panel.add_child(&text);
        layer.add_child(&panel);

        let name = Rect2::new(
            Vector2::new(0.0, -NAME_HEIGHT),
            Vector2::new(BAR.x, NAME_HEIGHT),
        );
        let chief = label(26, CREAM, name);
        let mut frame = rect(
            DARK.with_alpha(0.9),
            Rect2::new(Vector2::ZERO, BAR + Vector2::new(8.0, 8.0)),
        );
        let inside = Rect2::new(Vector2::new(4.0, 4.0), BAR);
        let (lost, bar) = (rect(CREAM, inside), rect(RED, inside));
        frame.add_child(&lost);
        frame.add_child(&bar);
        frame.add_child(&chief);
        frame.set_visible(false);
        layer.add_child(&frame);
        Some(Self {
            layer,
            panel,
            title,
            text,
            last: News::Nothing,
            age: SHOWN_SECONDS,
            chief,
            frame,
            lost,
            bar,
            recent: 1.0,
        })
    }

    fn announce(&mut self, world: &World, news: News) {
        let episodes = &world.balance().horde.episodes;
        let (title, text) = match news {
            News::Nothing => return,
            News::Goal => ("goal.title".to_owned(), "goal.text".to_owned()),
            News::Finale => ("finale.title".to_owned(), "finale.text".to_owned()),
            News::Episode(index) => {
                let Some(episode) = episodes.get(index) else {
                    return;
                };
                let title = format!("episode.{}", episode.id);
                let text = format!("{title}.text");
                (title, text)
            }
        };
        let title = self.title.tr(&title);
        let minutes = format!("{:.0}", world.balance().horde.minutes);
        self.title.set_text(&fill(&title, "n", &minutes));
        let text = self.text.tr(&text);
        self.text.set_text(&text);
        self.age = 0.0;
    }

    /// Returns whether there is something to read.
    pub(crate) fn draw(&mut self, world: &World, passed: f32) -> bool {
        let running = world.mission().outcome.is_none();
        let news = news(world);
        if news != self.last {
            self.last = news;
            self.announce(world, news);
        }
        self.age += passed;
        let shown = running && self.age < SHOWN_SECONDS;
        self.panel.set_visible(shown);
        let width = self.layer.get_viewport_rect().size.x;
        // A health bar of a giant takes the place above.
        let top = if world.chief().is_some() {
            SIGN_TOP
        } else {
            SIGN_TOP - NAME_HEIGHT
        };
        if shown {
            let (scale, alpha) = appearance(self.age);
            self.panel
                .set_position(Vector2::new((width - SIGN.x) * 0.5, top));
            self.panel.set_scale(Vector2::new(scale, scale));
            self.panel
                .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, alpha));
        }
        self.show_chief(world, running, width, passed);
        shown
    }

    fn show_chief(&mut self, world: &World, running: bool, width: f32, passed: f32) {
        let chief = world.chief().filter(|_| running);
        self.frame.set_visible(chief.is_some());
        let Some(chief) = chief else {
            self.recent = 1.0;
            return;
        };
        let place = Vector2::new((width - BAR.x).mul_add(0.5, -4.0), BAR_TOP);
        self.frame.set_position(place);
        let kind = world.balance().enemies.get(chief.kind);
        let name = kind.map_or_else(GString::new, |kind| {
            self.chief.tr(&format!("chief.{}", kind.id))
        });
        self.chief.set_text(&name);
        let share = (chief.health / chief.full_health).clamp(0.0, 1.0);
        self.recent =
            ((share - self.recent).mul_add(ease(LOSS_SPEED, passed), self.recent)).max(share);
        self.bar.set_size(Vector2::new(BAR.x * share, BAR.y));
        self.lost.set_size(Vector2::new(BAR.x * self.recent, BAR.y));
    }
}

#[cfg(test)]
mod tests {
    use super::{SHOWN_SECONDS, appearance};

    #[test]
    fn a_sign_pops_in_stays_readable_and_leaves() {
        let (scale, alpha) = appearance(0.0);
        assert!(scale > 1.3 && alpha <= 0.0);
        assert_eq!(appearance(SHOWN_SECONDS * 0.5), (1.0, 1.0));
        let (_, alpha) = appearance(SHOWN_SECONDS);
        assert!(alpha <= 0.0);
    }
}
