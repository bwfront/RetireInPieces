//! Runs the simulation in fixed steps and shows it.

use game_data::Balance;
use game_sim::{Ending, Event, Run, StartError, Vec2, Vote, World};
use godot::classes::{Camera3D, INode3D, Input, InputEvent, Node3D, Time};
use godot::prelude::*;

use crate::camera::Follow;
use crate::cards::Cards;
use crate::controls::{Controls, rumble};
use crate::hearing::Hearing;
use crate::hud::Hud;
use crate::looks::look;
use crate::markers::Markers;
use crate::menus::{self, Menu};
use crate::offers::Offers;
use crate::settings::Save;
use crate::space::seconds;
use crate::stage::Stage;
use crate::threats::Threats;

/// After a hiccup, the game slows down instead of catching up forever.
const MOST_STEPS_PER_FRAME: u8 = 5;
/// The player at this computer.
const LOCAL: usize = 0;

/// The camera views from the scene, relative to the player.
#[derive(Clone, Copy)]
struct Views {
    intro: Transform3D,
    play: Transform3D,
}

struct Session {
    root: Gd<Node3D>,
    balance: Balance,
    save: Save,
    /// `None` while shopping.
    run: Option<Run>,
    /// The town behind the first menu.
    backdrop: World,
    /// Everything that belongs to the current town.
    scenery: Gd<Node3D>,
    stage: Stage,
    menu: Option<(Menu, Cards)>,
    hud: Hud,
    markers: Markers,
    threats: Threats,
    offers: Offers,
    hearing: Hearing,
    camera: Gd<Camera3D>,
    views: Views,
    follow: Follow,
    controls: Controls,
    /// Whether the town of a trip has replaced the backdrop.
    travelled: bool,
    /// Time that has passed but is not simulated yet.
    ahead: f32,
}

/// The root of the game scene.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
struct Game {
    session: Option<Session>,
    base: Base<Node3D>,
}

fn local_position(world: &World) -> Vec2 {
    let player = world.players().get(LOCAL);
    player.map_or(Vec2::ZERO, |player| player.position)
}

fn incomplete() -> String {
    "the game scene or a model is incomplete".to_owned()
}

fn seed() -> u64 {
    Time::singleton().get_ticks_usec()
}

/// Builds a town below a new node.
fn build(root: &Gd<Node3D>, world: &World) -> Option<(Gd<Node3D>, Stage)> {
    let scenery = Node3D::new_alloc();
    root.clone().add_child(&scenery);
    let stage = Stage::new(&scenery, world);
    if stage.is_none() {
        scenery.free();
        return None;
    }
    stage.map(|stage| (scenery, stage))
}

impl Session {
    fn new(root: &Gd<Node3D>) -> Result<Self, String> {
        let balance = Balance::builtin().map_err(|error| error.to_string())?;
        let backdrop = World::new(balance.clone(), seed(), 1).map_err(|error| error.to_string())?;
        let marker = |path: &str| {
            root.try_get_node_as::<Node3D>(path)
                .map(|node| node.get_transform())
        };
        let camera = root.try_get_node_as::<Camera3D>("Camera1");
        let camera = camera.ok_or_else(incomplete)?;
        let views = Views {
            intro: marker("Hero1").ok_or_else(incomplete)?,
            play: marker("Play1").ok_or_else(incomplete)?,
        };
        Controls::register();
        let controls = Controls::new();
        let save = Save::load();
        let (scenery, stage) = build(root, &backdrop).ok_or_else(incomplete)?;
        let start = backdrop.town().start();
        Ok(Self {
            scenery,
            stage,
            menu: None,
            hud: Hud::new(root, controls.device()).ok_or_else(incomplete)?,
            markers: Markers::new(root).ok_or_else(incomplete)?,
            threats: Threats::new(root).ok_or_else(incomplete)?,
            offers: Offers::new(root).ok_or_else(incomplete)?,
            hearing: Hearing::new(&mut root.clone())
                .ok_or_else(|| "a sound is missing".to_owned())?,
            follow: Follow::new(camera.clone(), views.intro, views.play, start),
            camera,
            views,
            controls,
            travelled: false,
            ahead: 0.0,
            root: root.clone(),
            run: None,
            backdrop,
            balance,
            save,
        })
    }

    fn frame(&mut self, passed: f32) -> Result<(), String> {
        if self.menu.is_some() {
            return self.choose(passed);
        }
        if self.play(passed) {
            self.finish_trip();
        }
        Ok(())
    }

    /// Returns whether the player has seen the result of the trip.
    fn play(&mut self, passed: f32) -> bool {
        let Some(run) = &mut self.run else {
            return false;
        };
        let Some(world) = run.world() else {
            return false;
        };
        let step = world.seconds_per_tick();
        let wish = self
            .controls
            .read(self.follow.camera(), local_position(world));
        self.ahead = (self.ahead + passed).min(step * f32::from(MOST_STEPS_PER_FRAME));
        for _ in 0..MOST_STEPS_PER_FRAME {
            if self.ahead < step {
                break;
            }
            self.ahead -= step;
            run.step(&[wish]);
            self.controls.used();
            if let Some(world) = run.world() {
                self.stage.advance(world);
                self.hud.react(world, LOCAL);
                self.hearing.react(world);
                feel(&mut self.follow, world);
            }
        }
        let Some(world) = run.world() else {
            return false;
        };
        self.stage.draw(world, LOCAL, self.ahead / step, passed);
        self.hud.show_device(self.controls.device());
        self.hud.draw(world, LOCAL, passed);
        let player = world.players().get(LOCAL);
        let aim = player.map_or(Vec2::AHEAD, |player| player.aim);
        self.follow.update(local_position(world), aim, passed);
        let status = self.hud.status_end();
        self.markers
            .draw(world, LOCAL, self.follow.camera(), status);
        self.offers.draw(world, LOCAL);
        self.threats
            .draw(world, LOCAL, self.follow.camera(), passed);
        self.hearing.update(world, LOCAL, passed);
        self.hud.shows_end() && Input::singleton().is_action_just_pressed("confirm")
    }

    /// Back from a trip: on to the next choice, or to the shop when the run is over.
    fn finish_trip(&mut self) {
        self.hud.hide();
        let Some(run) = &mut self.run else {
            return;
        };
        run.leave();
        self.save.open_levels = self.save.open_levels.max(run.open_levels());
        self.save.store();
        if run.ending().is_some() {
            self.end_run();
        } else {
            self.hearing.travel();
            self.menu = Some(menus::destinations(&self.root, run, self.save.level()));
        }
    }

    /// Puts the deposit bottles into the coffee fund.
    fn end_run(&mut self) {
        let Some(run) = self.run.take() else {
            return;
        };
        self.save.bottles += run.team().score.bottles;
        self.save.store();
        self.open_shop(run.ending());
    }

    fn open_shop(&mut self, ending: Option<Ending>) {
        let shop = menus::shop(&self.root, &self.balance, &self.save, ending);
        self.menu = Some(shop);
    }

    /// The town waits in the background while the player chooses.
    fn choose(&mut self, passed: f32) -> Result<(), String> {
        let device = self.controls.device();
        let Some((_, cards)) = &mut self.menu else {
            return Ok(());
        };
        cards.show_device(device);
        let choice = cards.update(passed);
        if cards.moved
            && let Some(run) = &self.run
        {
            menus::show_level(&self.root, run, cards);
        }
        self.hearing.rest(passed, cards.moved, choice.is_some());
        if !self.travelled {
            self.follow
                .update(local_position(&self.backdrop), Vec2::AHEAD, 0.0);
        }
        let Some(index) = choice else {
            return Ok(());
        };
        let Some((menu, cards)) = self.menu.take() else {
            return Ok(());
        };
        let level = cards.level();
        cards.close();
        let result = match menu {
            Menu::Destinations(places) => {
                let vote = places
                    .get(index)
                    .map(|place| place.map_or(Vote::GoHome, |place| Vote::Go { place, level }));
                self.travel(vote)
            }
            Menu::Shop(goods) => self.shop(goods.get(index)),
        };
        result.map_err(|error| error.to_string())
    }

    fn start_run(&mut self) -> Result<(), StartError> {
        let balance = self.balance.clone();
        let run = Run::new(
            balance,
            seed(),
            1,
            self.save.open_levels,
            &self.save.unlocked,
        )?;
        self.menu = Some(menus::destinations(&self.root, &run, self.save.level()));
        self.run = Some(run);
        Ok(())
    }

    fn travel(&mut self, vote: Option<Vote>) -> Result<(), StartError> {
        let (Some(run), Some(vote)) = (&mut self.run, vote) else {
            return Ok(());
        };
        run.vote(LOCAL, vote)?;
        if let Vote::Go { level, .. } = vote {
            self.save.level = Some(level);
            self.save.store();
        }
        if run.ending().is_some() {
            self.end_run();
            return Ok(());
        }
        let Some(world) = run.world() else {
            return Ok(());
        };
        if let Some((scenery, stage)) = build(&self.root, world) {
            self.scenery.queue_free();
            self.scenery = scenery;
            self.stage = stage;
            self.travelled = true;
        }
        let condition = run.destination().and_then(|place| place.condition);
        let condition = condition.and_then(|index| run.balance().run.conditions.get(index));
        let level = menus::level_name(&self.root, run.balance(), run.level().unwrap_or(0));
        self.hud
            .start(&level, condition.map(|condition| condition.id.as_str()));
        self.hearing.start();
        self.follow = Follow::new(
            self.camera.clone(),
            self.views.intro,
            self.views.play,
            world.town().start(),
        );
        self.ahead = 0.0;
        Ok(())
    }

    /// Buys something, or starts the next run.
    fn shop(&mut self, goods: Option<&(String, u32)>) -> Result<(), StartError> {
        let Some((id, price)) = goods else {
            return self.start_run();
        };
        if let Some(left) = self.save.bottles.checked_sub(*price) {
            self.save.bottles = left;
            self.save.unlocked.push(id.clone());
            self.save.store();
        }
        self.open_shop(None);
        Ok(())
    }
}

/// Camera shake and controller rumble.
fn feel(follow: &mut Follow, world: &World) {
    let here = local_position(world);
    for event in world.events() {
        match event {
            Event::Shot { player: LOCAL } => {
                if let Some(player) = world.players().get(LOCAL) {
                    let look = look(&player.loadout.weapon.id);
                    follow.shake(look.shake);
                    follow.kick(player.aim * -look.kick);
                    let (weak, strong, seconds) = look.rumble;
                    rumble(weak, strong, seconds);
                }
            }
            Event::Dashed { player: LOCAL } => rumble(0.0, 0.4, 0.12),
            Event::PlayerHurt { player: LOCAL } => {
                follow.shake(0.25);
                rumble(0.6, 0.8, 0.2);
            }
            Event::PlayerDied { player: LOCAL, .. } => {
                follow.shake(0.6);
                rumble(1.0, 1.0, 0.6);
            }
            Event::SiteExploded { position } => {
                let near = (1.0 - position.distance(here) / 150.0).max(0.2);
                follow.shake(1.6 * near);
                rumble(1.0, 1.0, 0.9);
            }
            Event::ItemTaken { player: LOCAL, .. } => rumble(0.5, 0.0, 0.2),
            Event::Refused { player: LOCAL } => {
                follow.shake(0.6);
                rumble(1.0, 1.0, 0.4);
            }
            Event::Frenzy { player: LOCAL } => {
                follow.shake(0.2);
                rumble(0.9, 0.3, 0.35);
            }
            Event::GadgetUsed { player: LOCAL, .. } => rumble(0.2, 0.4, 0.1),
            Event::Caught { player: LOCAL } => rumble(0.4, 0.0, 0.07),
            Event::GadgetBurst {
                position, radius, ..
            } if position.distance(here) < *radius => {
                follow.shake(0.12);
                rumble(0.3, 0.5, 0.15);
            }
            Event::Splash { position, .. } => {
                let near = (1.0 - position.distance(here) / 22.0).max(0.0);
                follow.shake(0.15 * near);
                rumble(0.1 * near, 0.4 * near, 0.1);
            }
            Event::Blast { position, .. } | Event::DroppingLanded { position, .. } => {
                let near = (1.0 - position.distance(here) / 22.0).max(0.0);
                follow.shake(0.4 * near);
                rumble(0.3 * near, 0.7 * near, 0.15);
            }
            _ => {}
        }
    }
}

#[godot_api]
impl INode3D for Game {
    fn ready(&mut self) {
        let root = self.to_gd().upcast::<Node3D>();
        let session = Session::new(&root).and_then(|mut session| {
            session.start_run().map_err(|error| error.to_string())?;
            Ok(session)
        });
        match session {
            Ok(session) => self.session = Some(session),
            Err(problem) => godot_error!("The game cannot start: {problem}"),
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Some(session) = &mut self.session {
            session.controls.notice(&event);
        }
    }

    fn process(&mut self, delta: f64) {
        let result = self
            .session
            .as_mut()
            .map_or(Ok(()), |session| session.frame(seconds(delta)));
        if let Err(problem) = result {
            godot_error!("The trip cannot start: {problem}");
        }
        if Input::singleton().is_action_just_pressed("quit") {
            self.base().get_tree().quit();
        }
    }
}
