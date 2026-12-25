//! Texts and bars on top of the game.

use game_data::SpotKind;
use game_sim::{Bus, Event, Item, Mission, Outcome, Stage, World};
use godot::classes::{CanvasLayer, Control, Label, ProgressBar, RichTextLabel};
use godot::prelude::*;

use crate::device::Device;
use crate::gadget_slot::GadgetSlot;
use crate::names::heir;
use crate::texts::{fill, grouped};
use crate::things::{item_effect, item_key, offer_near};
use crate::ui::text::IconText;
use crate::ui::theme::Font;
use crate::ui::words::fitting;

const BANNER_SECONDS: f32 = 3.0;
const CONTROLS_SECONDS: f32 = 22.0;
/// The controls come back for this long when the player changes the device.
const CONTROLS_AGAIN_SECONDS: f32 = 8.0;
/// The height of an upgrade in the list, and where signposts may cover the list.
const STATUS_LINE: f32 = 32.0;
const STATUS_MOST: f32 = 640.0;
/// The name of the pensioner ends where the gadget begins.
const NAME_ROOM: Vector2 = Vector2::new(372.0, 46.0);
const NAME_SIZE: i32 = 30;
/// Whoever still dashes when the result appears must not skip it.
const READ_SECONDS: f32 = 1.2;
/// The bus drives off before the result appears.
const END_DELAY: f32 = 1.6;

pub(crate) struct Hud {
    layer: Gd<CanvasLayer>,
    saved: Gd<Label>,
    reserves: Gd<Label>,
    objective: Gd<Label>,
    bus: Gd<Label>,
    /// What is special about this trip.
    condition: Gd<Label>,
    upgrades: Gd<Label>,
    name: Gd<Label>,
    banner: IconText,
    controls: IconText,
    prompt: IconText,
    progress: Gd<ProgressBar>,
    health: Gd<ProgressBar>,
    end: Gd<Control>,
    end_title: Gd<Label>,
    end_text: Gd<Label>,
    again: IconText,
    gadget: GadgetSlot,
    device: Device,
    /// What stands on the graves of the player at this computer.
    epitaph: GString,
    banner_left: f32,
    age: f32,
    ended: f32,
    /// The displayed amount runs after the real one.
    counted: u64,
}

/// The full name of the pensioner somebody plays right now.
fn name(world: &World, player: usize) -> String {
    let player = world.players().get(player);
    let character = player.and_then(|own| world.balance().characters.get(own.character));
    let character = character.map_or("", |character| character.id.as_str());
    heir(character, player.map_or(0, |player| player.generation))
}

fn whole_seconds(left: f32) -> String {
    format!("{:.0}", left.ceil())
}

/// The key for a place, or for the site of the current objective.
fn spot_key(prefix: &str, kind: SpotKind, mission: &Mission) -> String {
    let id = match kind {
        SpotKind::Target => mission.objective.id.as_str(),
        SpotKind::Gear => "gear",
        SpotKind::Medicine => "medicine",
        SpotKind::Recruit => "recruit",
        SpotKind::BusStop => "bus_stop",
    };
    format!("{prefix}.{id}")
}

impl Hud {
    pub(crate) fn new(root: &Gd<Node3D>, device: Device) -> Option<Self> {
        let label = |path: &str| root.try_get_node_as::<Label>(path);
        let icons = |path: &str, size: i32| {
            let label = root.try_get_node_as::<RichTextLabel>(path)?;
            Some(IconText::over(label, size))
        };
        let mut layer = root.try_get_node_as::<CanvasLayer>("Hud")?;
        layer.set_visible(false);
        let mut hud = Self {
            layer,
            saved: label("Hud/Saved")?,
            reserves: label("Hud/Reserves")?,
            objective: label("Hud/Objective")?,
            bus: label("Hud/Bus")?,
            condition: label("Hud/Condition")?,
            upgrades: label("Hud/Upgrades")?,
            name: label("Hud/Name")?,
            banner: icons("Hud/Banner", 40)?,
            controls: icons("Hud/Controls", 24)?,
            prompt: icons("Hud/Prompt", 30)?,
            progress: root.try_get_node_as::<ProgressBar>("Hud/Progress")?,
            health: root.try_get_node_as::<ProgressBar>("Hud/Health")?,
            end: root.try_get_node_as::<Control>("Hud/End")?,
            end_title: label("Hud/End/Title")?,
            end_text: label("Hud/End/Text")?,
            again: icons("Hud/End/Again", 28)?,
            gadget: GadgetSlot::new(root)?,
            device,
            epitaph: GString::new(),
            banner_left: 0.0,
            age: 0.0,
            ended: 0.0,
            counted: 0,
        };
        hud.translate();
        Some(hud)
    }

    /// Writes the texts that never change, in the current language.
    pub(crate) fn translate(&mut self) {
        let controls = self.layer.tr("hud.controls");
        self.controls.set(&controls, self.device);
        let again = self.layer.tr("end.again");
        self.again.set(&again, self.device);
    }

    /// Shows the buttons of the device that the player uses now.
    pub(crate) fn show_device(&mut self, device: Device) {
        if device != self.device {
            self.device = device;
            self.age = self.age.min(CONTROLS_SECONDS - CONTROLS_AGAIN_SECONDS);
            self.translate();
        }
    }

    /// What the player wants to have on their graves.
    pub(crate) fn set_epitaph(&mut self, id: Option<&str>) {
        let words = id.map(|id| self.layer.tr(&format!("epitaph.{id}")).to_string());
        let text = self.layer.tr("prize.epitaph");
        self.epitaph = fill(&text, "text", &words.unwrap_or_default());
    }

    /// Gets ready for a trip.
    pub(crate) fn start(&mut self, level: &GString, condition: Option<&str>) {
        let mut text = level.to_string();
        if let Some(id) = condition {
            let condition = self.condition.tr(&format!("condition.{id}"));
            text = format!("{text}\n{condition}");
        }
        self.condition.set_text(&text);
        self.ended = 0.0;
        self.banner_left = 0.0;
        self.end.set_visible(false);
    }

    /// Where the texts in the upper left corner end.
    pub(crate) fn status_end(&self) -> f32 {
        let lines = u8::try_from(self.upgrades.get_line_count()).map_or(0.0, f32::from);
        let top = self.upgrades.get_position().y;
        lines
            .mul_add(STATUS_LINE, top + STATUS_LINE)
            .min(STATUS_MOST)
    }

    pub(crate) fn hide(&mut self) {
        self.layer.set_visible(false);
    }

    /// Whether the player had a moment to read the result of the trip.
    pub(crate) fn shows_end(&self) -> bool {
        self.ended > END_DELAY + READ_SECONDS
    }

    fn announce(&mut self, text: &GString) {
        self.banner.set(text, self.device);
        self.banner_left = BANNER_SECONDS;
    }

    fn announce_key(&mut self, key: &str) {
        let text = self.layer.tr(key);
        self.announce(&text);
    }

    pub(crate) fn react(&mut self, world: &World, local: usize) {
        let name = name(world, local);
        for event in world.events() {
            match event {
                Event::PlayerDied { player, .. } if *player == local => {
                    let lost = world.urns().iter().any(|urn| urn.owner == local);
                    let text = if lost {
                        self.layer.tr("hud.banner_died_rich")
                    } else {
                        self.layer.tr("hud.banner_died")
                    };
                    let text = fill(&text, "name", &name).to_string();
                    let text = format!("{text}\n{}", self.epitaph);
                    self.announce(&GString::from(text.as_str()));
                }
                Event::PlayerArrived { player } if *player == local => {
                    let text = self.layer.tr("hud.banner_arrived");
                    let weapon = world.players().get(local).map(|player| player.weapon());
                    let weapon = weapon.map(Item::Weapon);
                    let key = weapon.and_then(|item| item_key(world.balance(), item));
                    let weapon = key.map(|(key, _)| self.layer.tr(&key).to_string());
                    let text = fill(&text, "weapon", &weapon.unwrap_or_default());
                    self.announce(&fill(&text, "name", &name));
                }
                Event::UrnTaken { player } if *player == local => {
                    self.announce_key("banner.urn");
                }
                Event::OfferDropped { .. } => self.announce_key("banner.offer"),
                Event::PillsTaken { player } if *player == local => {
                    let amount = format!("{:.0}", world.balance().mission.loot.pills_heal);
                    let text = self.layer.tr("banner.pills");
                    self.announce(&fill(&text, "n", &amount));
                }
                Event::ItemTaken { player, item } if *player == local => {
                    if let Some((key, _)) = item_key(world.balance(), *item) {
                        let name = self.layer.tr(&key);
                        let effect = item_effect(
                            world.balance(),
                            &self.layer.tr(&format!("{key}.effect")),
                            *item,
                        );
                        self.announce(&GString::from(
                            format!(
                                "{name}
{effect}"
                            )
                            .as_str(),
                        ));
                    }
                }
                Event::SpotUsed { kind, .. } => {
                    self.announce_key(&spot_key("banner", *kind, world.mission()));
                }
                Event::SiteExploded { .. } => {
                    let id = &world.mission().objective.id;
                    self.announce_key(&format!("banner.{id}.exploded"));
                }
                Event::Frenzy { player } if *player == local => {
                    let seconds = world.balance().upgrades.combo.frenzy_seconds;
                    let text = self.layer.tr("banner.bingo");
                    self.announce(&fill(&text, "n", &whole_seconds(seconds)));
                }
                Event::Refused { player } if *player == local => {
                    self.announce_key("banner.refused");
                }
                Event::QueueOver { .. } => self.announce_key("banner.queue_over"),
                Event::LastStand { player } if *player == local => {
                    self.announce_key("banner.last_stand");
                }
                Event::JobDone => self.announce_key("banner.job_done"),
                Event::BusArrived => self.announce_key("banner.bus_arrived"),
                Event::BusLeft => self.announce_key("banner.bus_left"),
                Event::PigeonCame => self.announce_key("banner.pigeon"),
                _ => {}
            }
        }
    }

    pub(crate) fn draw(&mut self, world: &World, local: usize, seconds: f32) {
        self.layer.set_visible(true);
        self.age += seconds;
        self.banner_left -= seconds;
        let fade = |left: f32| Color::from_rgba(1.0, 1.0, 1.0, (left * 3.0).clamp(0.0, 1.0));
        self.banner.label().set_modulate(fade(self.banner_left));
        self.controls
            .label()
            .set_modulate(fade(CONTROLS_SECONDS - self.age));

        let missing = world.score().pension_saved.saturating_sub(self.counted);
        self.counted += (missing / 12).max(missing.min(1));
        let euros = self.euros(self.counted);
        self.saved.set_text(&euros);
        let left = self.reserves.tr("hud.reserves");
        let left = fill(&left, "n", &world.reserves().to_string());
        let bottles = world.score().bottles.to_string();
        let bottles = fill(&self.reserves.tr("menu.bottles"), "n", &bottles);
        let text = format!("{left}\n{bottles}");
        self.reserves.set_text(&text);
        self.draw_mission(world.mission());
        self.draw_player(world, local);
        self.draw_prompt(world, local);
        self.gadget.draw(world, local, self.device, seconds);
        self.draw_end(world, seconds);
    }

    fn euros(&self, amount: u64) -> GString {
        let separator = self.saved.tr("number.thousands_separator").to_string();
        fill(
            &self.saved.tr("hud.euros"),
            "amount",
            &grouped(amount, &separator),
        )
    }

    fn draw_mission(&mut self, mission: &Mission) {
        let label = &self.objective;
        let id = &mission.objective.id;
        let mut sites = mission.sites();
        let waiting = sites.find_map(|site| match site.stage {
            Stage::Staying(left) => Some(("task.stay", left)),
            Stage::Fuse(left) => Some(("task.fuse", left)),
            Stage::Open | Stage::Done => None,
        });
        let all = mission.sites().count();
        let done = mission.sites().filter(|site| site.stage == Stage::Done);
        let task = match waiting {
            Some((key, left)) => fill(&label.tr(key), "n", &whole_seconds(left)),
            None if mission.is_done() => label.tr("task.done"),
            None => label.tr(&format!("task.{id}")),
        };
        let task = if all > 1 && !mission.is_done() {
            let done = done.count();
            GString::from(format!("{task}  {done}/{all}").as_str())
        } else {
            task
        };
        self.objective.set_text(&task);
        let label = &self.bus;
        let bus = match mission.bus {
            Bus::Away if !mission.is_done() => label.tr("bus.optional"),
            Bus::Away => label.tr("bus.call"),
            Bus::Coming(left) => fill(&label.tr("bus.coming"), "n", &whole_seconds(left)),
            Bus::Waiting(left) => fill(&label.tr("bus.waiting"), "n", &whole_seconds(left)),
        };
        self.bus.set_text(&bus);
    }

    fn draw_player(&mut self, world: &World, local: usize) {
        let Some(player) = world.players().get(local) else {
            return;
        };
        let number = (player.generation + 1).to_string();
        let text = fill(&self.name.tr("hud.name"), "name", &name(world, local));
        let text = fill(&text, "n", &number);
        if self.name.get_text() != text {
            let size = fitting(Font::Text, &text, NAME_SIZE, NAME_ROOM, false);
            self.name.add_theme_font_size_override("font_size", size);
            self.name.set_text(&text);
        }
        let share = player.health / player.loadout.health;
        self.health.set_value(f64::from(share * 100.0));

        let mut lines = Vec::new();
        for (index, upgrade) in world.balance().upgrades.list.iter().enumerate() {
            let count = player.upgrades.iter().filter(|own| **own == index).count();
            let name = self.upgrades.tr(&format!("upgrade.{}", upgrade.id));
            match count {
                0 => {}
                1 => lines.push(name.to_string()),
                _ => lines.push(format!("{name} ×{count}")),
            }
        }
        let lines = lines.join("\n");
        self.upgrades.set_text(&lines);
    }

    /// What the button does here, and how far it is.
    fn draw_prompt(&mut self, world: &World, local: usize) {
        let mission = world.mission();
        let reach = world.balance().mission.use_radius;
        let spot = world
            .players()
            .get(local)
            .filter(|player| player.is_alive() && mission.outcome.is_none())
            .and_then(|player| mission.spot_near(player.position, reach));
        let boarding = mission.boarding > 0.0 && mission.outcome.is_none();
        let share = if boarding {
            mission.boarding
        } else {
            spot.map_or(0.0, |spot| spot.progress)
        };
        let offer = offer_near(world, local).is_some() && mission.outcome.is_none();
        // First aid only works on people who need it.
        let player = world.players().get(local).filter(|p| p.is_alive());
        let healthy = player.is_some_and(|player| {
            let pickup = world.balance().mission.pickup_radius;
            let mut pills = world.pills().iter();
            player.health >= player.loadout.health
                && pills.any(|pill| pill.distance(player.position) < pickup)
        });
        let healthy = healthy && !offer && !boarding && spot.is_none();
        self.prompt
            .label()
            .set_visible(spot.is_some() || boarding || offer || healthy);
        if healthy {
            let text = self.layer.tr("prompt.healthy");
            self.prompt.set(&text, self.device);
        }
        self.progress.set_visible(spot.is_some() || boarding);
        self.progress.set_value(f64::from(share * 100.0));
        if offer {
            let text = self.layer.tr("prompt.offer");
            self.prompt.set(&text, self.device);
        } else if boarding {
            let text = self.layer.tr("prompt.boarding");
            self.prompt.set(&text, self.device);
        } else if let Some(spot) = spot {
            let text = self.layer.tr(&spot_key("prompt", spot.kind, mission));
            self.prompt.set(&text, self.device);
        }
    }

    fn draw_end(&mut self, world: &World, seconds: f32) {
        let Some(outcome) = world.mission().outcome else {
            self.end.set_visible(false);
            return;
        };
        self.ended += seconds;
        self.end.set_visible(self.ended > END_DELAY);
        let read = self.shows_end();
        self.again.label().set_visible(read);
        let (title, text) = match outcome {
            Outcome::Escaped { task_done: true } => ("end.won", "end.won_text"),
            Outcome::Escaped { task_done: false } => ("end.fled", "end.fled_text"),
            Outcome::Lost => ("end.lost", "end.lost_text"),
        };
        let title = self.end_title.tr(title);
        self.end_title.set_text(&title);
        let score = world.score();
        let text = format!(
            "{}\n\n{}",
            self.end_text.tr(text),
            self.end_text.tr("end.stats")
        );
        let text = fill(
            &GString::from(text.as_str()),
            "kills",
            &score.kills.to_string(),
        );
        let text = fill(&text, "deaths", &score.deaths.to_string());
        let text = fill(&text, "bottles", &score.bottles.to_string());
        let euros = self.euros(score.pension_saved).to_string();
        self.end_text.set_text(&fill(&text, "euros", &euros));
    }
}
