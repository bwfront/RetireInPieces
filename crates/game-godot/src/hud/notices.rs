//! What somebody has to say: announcements, what a button does here, the controls, and the end.

use game_data::SpotKind;
use game_sim::{Event, Mission, Outcome, World};
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{ColorRect, Control, ProgressBar};
use godot::global::HorizontalAlignment;
use godot::prelude::*;

use super::top::clock;
use super::{Scene, anchor, name};
use crate::device::Device;
use crate::texts::fill;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font, rect};
use crate::ui::words::Words;

const BANNER_SECONDS: f32 = 3.0;
const CONTROLS_SECONDS: f32 = 22.0;
/// The controls come back for this long when the player changes the device.
const CONTROLS_AGAIN_SECONDS: f32 = 8.0;
/// First the picture, then the verdict, then the report.
const VERDICT_SECONDS: f32 = 0.9;
const END_SECONDS: f32 = 3.8;
/// Whoever still dashes when the result appears must not skip it.
const READ_SECONDS: f32 = 1.9;

struct Verdict {
    shade: Gd<ColorRect>,
    view: Gd<Control>,
    title: Words,
    text: Words,
    /// Seconds since the end.
    age: f32,
}

pub(super) struct Notices {
    banner: IconText,
    controls: IconText,
    prompt: IconText,
    progress: Gd<ProgressBar>,
    verdict: Verdict,
    /// What stands on the graves of the player at this computer.
    epitaph: GString,
    banner_left: f32,
    controls_left: f32,
    /// Later in a run, it is bingo all the time.
    knows_bingo: bool,
}

/// The key for a place, or for the site of the current objective.
fn spot_key(prefix: &str, kind: SpotKind, mission: &Mission) -> Option<String> {
    let id = match kind {
        SpotKind::Target => mission.objective.id.as_str(),
        SpotKind::Gear => "gear",
        SpotKind::Medicine => "medicine",
        SpotKind::Recruit => "recruit",
        SpotKind::BusStop => return None,
    };
    Some(format!("{prefix}.{id}"))
}

/// Text with buttons on top of the town.
fn rich(parent: &mut Gd<Control>, font: Font, size: i32, area: Rect2) -> IconText {
    let mut text = IconText::new(parent, size, theme::PAPER, area);
    let label = text.label();
    theme::outline_rich(label, size / 4);
    if let Some(font) = theme::font(font) {
        label.add_theme_font_override("normal_font", &font);
    }
    text
}

fn progress(parent: &mut Gd<Control>) -> Gd<ProgressBar> {
    let mut bar = ProgressBar::new_alloc();
    bar.set_show_percentage(false);
    let mut back = theme::surface(theme::INK, 12);
    back.set_border_width_all(5);
    bar.add_theme_stylebox_override("background", &back);
    let mut fill = theme::surface(theme::GOLD, 12);
    fill.set_border_width_all(5);
    bar.add_theme_stylebox_override("fill", &fill);
    theme::place(parent, &bar, rect(-210.0, -132.0, 420.0, 30.0));
    bar
}

fn verdict(page: &mut Gd<Control>) -> Verdict {
    let mut shade = ColorRect::new_alloc();
    shade.set_color(theme::DUSK);
    shade.set_mouse_filter(MouseFilter::IGNORE);
    page.add_child(&shade);
    shade.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    let mut middle = anchor(page, 0.5, 0.42);
    let view = Control::new_alloc();
    theme::place(&mut middle, &view, rect(-800.0, -120.0, 1600.0, 240.0));
    let mut inside = view.clone();
    let title = (Font::Slab, 100, theme::GOLD);
    let text = (Font::Text, 36, theme::PAPER);
    Verdict {
        shade,
        view,
        title: Words::line(&mut inside, title, rect(0.0, 0.0, 1600.0, 140.0))
            .centered()
            .outlined(24),
        text: Words::new(&mut inside, text, rect(200.0, 150.0, 1200.0, 90.0))
            .centered()
            .outlined(10),
        age: 0.0,
    }
}

impl Verdict {
    fn draw(&mut self, world: &World, seconds: f32) {
        let outcome = world.mission().outcome;
        let before = self.age;
        self.age = if outcome.is_some() {
            self.age + seconds
        } else {
            0.0
        };
        let shown = self.age > VERDICT_SECONDS;
        self.view.set_visible(shown);
        let dark = ((self.age - VERDICT_SECONDS) * 1.6).clamp(0.0, 0.62);
        self.shade
            .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, dark));
        let Some(outcome) = outcome.filter(|_| shown && before <= VERDICT_SECONDS) else {
            return;
        };
        let left = world.time_left();
        let (title, text) = match outcome {
            Outcome::Escaped { .. } => ("end.won", "end.won_text"),
            Outcome::Lost if left > 0.0 => ("end.lost", "end.lost_text"),
            Outcome::Lost => ("end.lost", "end.lost_to_boss_text"),
        };
        let title = self.view.tr(title);
        self.title.set(&title);
        let text = self.view.tr(text);
        self.text.set(&fill(&text, "time", &clock(left.ceil())));
        theme::slam(&mut self.view);
    }
}

impl Notices {
    pub(super) fn new(page: &mut Gd<Control>) -> Self {
        let verdict = verdict(page);
        let mut above = anchor(page, 0.5, 0.0);
        let mut below = anchor(page, 0.5, 1.0);
        let mut corner = anchor(page, 1.0, 1.0);
        let area = rect(-960.0, -140.0, 932.0, 112.0);
        let mut controls = rich(&mut corner, Font::Text, 24, area);
        controls
            .label()
            .set_horizontal_alignment(HorizontalAlignment::RIGHT);
        let area = rect(-600.0, 316.0, 1200.0, 110.0);
        Self {
            banner: rich(&mut above, Font::Slab, 38, area),
            controls,
            prompt: rich(
                &mut below,
                Font::Text,
                32,
                rect(-600.0, -200.0, 1200.0, 60.0),
            ),
            progress: progress(&mut below),
            verdict,
            epitaph: GString::new(),
            banner_left: 0.0,
            controls_left: CONTROLS_SECONDS,
            knows_bingo: false,
        }
    }

    /// The language has changed.
    pub(super) const fn forget(&mut self) {
        self.banner_left = 0.0;
    }

    /// Shows the controls once more.
    pub(super) const fn explain(&mut self) {
        self.controls_left = self.controls_left.max(CONTROLS_AGAIN_SECONDS);
    }

    pub(super) const fn start(&mut self) {
        self.banner_left = 0.0;
        self.verdict.age = 0.0;
        self.knows_bingo = false;
    }

    pub(super) fn set_epitaph(&mut self, id: Option<&str>) {
        let words = id.map(|id| self.progress.tr(&format!("epitaph.{id}")).to_string());
        let text = self.progress.tr("prize.epitaph");
        self.epitaph = fill(&text, "text", &words.unwrap_or_default());
    }

    pub(super) const fn is_over(&self, is_impatient: bool) -> bool {
        let wait = if is_impatient {
            READ_SECONDS
        } else {
            END_SECONDS
        };
        self.verdict.age > wait
    }

    /// The text for something that has happened.
    fn news(&self, world: &World, local: usize, event: &Event) -> Option<GString> {
        let tr = |key: &str| self.progress.tr(key);
        let mission = world.mission();
        Some(match event {
            Event::PlayerDied { player, .. } if *player == local => {
                let name = name(world, local);
                let text = fill(&tr("hud.banner_died"), "name", &name);
                GString::from(format!("{text}\n{}", self.epitaph).as_str())
            }
            Event::PlayerArrived { player } if *player == local => {
                fill(&tr("hud.banner_arrived"), "name", &name(world, local))
            }
            Event::PillsTaken { player } if *player == local => {
                let amount = format!("{:.0}", world.balance().mission.loot.pills_heal);
                fill(&tr("banner.pills"), "n", &amount)
            }
            Event::SpotUsed { kind, .. } => tr(&spot_key("banner", *kind, mission)?),
            Event::SiteExploded { .. } => tr(&format!("banner.{}.exploded", mission.objective.id)),
            Event::Frenzy { player } if *player == local && !self.knows_bingo => {
                let seconds = world.balance().upgrades.combo.frenzy_seconds;
                fill(&tr("banner.bingo"), "n", &format!("{seconds:.0}"))
            }
            Event::Refused { player } if *player == local => tr("banner.refused"),
            Event::LastStand { player } if *player == local => tr("banner.last_stand"),
            Event::QueueOver { .. } => tr("banner.queue_over"),
            Event::JobDone => tr("banner.job_done"),
            Event::PigeonCame => tr("banner.pigeon"),
            _ => return None,
        })
    }

    pub(super) fn react(&mut self, world: &World, local: usize, device: Device) {
        for event in world.events() {
            if let Some(text) = self.news(world, local, event) {
                self.knows_bingo |= matches!(event, Event::Frenzy { .. });
                self.banner.set(&text, device);
                self.banner_left = BANNER_SECONDS;
            }
        }
    }

    pub(super) fn draw(&mut self, scene: &Scene<'_>, device: Device) {
        let is_running = scene.is_running();
        self.banner_left -= scene.seconds;
        self.controls_left -= scene.seconds;
        if !is_running {
            self.banner_left = self.banner_left.min(0.2);
            self.controls_left = self.controls_left.min(0.2);
        }
        let fade = |left: f32| Color::from_rgba(1.0, 1.0, 1.0, (left * 3.0).clamp(0.0, 1.0));
        self.banner.label().set_modulate(fade(self.banner_left));
        let text = self.progress.tr("hud.controls");
        self.controls.set(&text, device);
        self.controls.label().set_modulate(fade(self.controls_left));
        self.draw_prompt(scene, device);
        self.verdict.draw(scene.world, scene.seconds);
    }

    /// What the button does here, and how far it is.
    fn draw_prompt(&mut self, scene: &Scene<'_>, device: Device) {
        let (world, mission) = (scene.world, scene.world.mission());
        let player = scene.player().filter(|player| player.is_alive());
        let player = player.filter(|_| scene.is_running());
        let reach = world.balance().mission.use_radius;
        let spot = player.and_then(|player| mission.spot_near(player.position, reach));
        // First aid only works on people who need it.
        let is_healthy = player.is_some_and(|player| {
            let pickup = world.balance().mission.pickup_radius;
            let mut pills = world.pills().iter();
            player.health >= player.loadout.health
                && pills.any(|pill| pill.distance(player.position) < pickup)
        });
        let key = spot.map_or_else(
            || is_healthy.then(|| "prompt.healthy".to_owned()),
            |spot| spot_key("prompt", spot.kind, mission),
        );
        self.prompt.label().set_visible(key.is_some());
        if let Some(key) = key {
            let text = self.progress.tr(&key);
            self.prompt.set(&text, device);
        }
        let share = spot.map_or(0.0, |spot| spot.progress);
        self.progress.set_visible(share > 0.0);
        self.progress.set_value(f64::from(share * 100.0));
    }
}
