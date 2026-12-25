//! Runs the simulation in fixed steps and shows it.

use game_data::Balance;
use game_sim::{Event, Run, Setup, StartError, Vec2, Vote, World};
use godot::classes::input::MouseMode;
use godot::classes::{Camera3D, INode3D, Input, InputEvent, Node3D, Time};
use godot::prelude::*;

use crate::backdrop::Backdrop;
use crate::camera::Follow;
use crate::controls::{self, Controls};
use crate::device::Device;
use crate::foe_signs::FoeSigns;
use crate::hearing::Hearing;
use crate::hud::Hud;
use crate::looks::look;
use crate::markers::Markers;
use crate::menus::{self, Command, Cue, Desk, Menus, Page, Reason, RunResult};
use crate::offers::Offers;
use crate::options::{Options, Setting};
use crate::progress::Progress;
use crate::space::seconds;
use crate::stage::Stage;
use crate::threats::Threats;
use crate::tidings::Tidings;
use crate::ui::curtain::Curtain;
use crate::ui::nav::{Nav, Navigator};
use crate::ui::theme;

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
    progress: Progress,
    options: Options,
    /// `None` in the main menu and everything that belongs to it.
    run: Option<Run>,
    /// What the last run has brought.
    result: Option<RunResult>,
    /// The town behind the main menu, until the first trip replaces it.
    backdrop: Option<Backdrop>,
    /// Everything that belongs to the current town.
    scenery: Gd<Node3D>,
    stage: Stage,
    menus: Menus,
    curtain: Curtain,
    /// Happens as soon as the curtain is shut.
    waiting: Option<Command>,
    hud: Hud,
    markers: Markers,
    threats: Threats,
    offers: Offers,
    foe_signs: FoeSigns,
    tidings: Tidings,
    hearing: Hearing,
    camera: Gd<Camera3D>,
    views: Views,
    follow: Follow,
    controls: Controls,
    navigator: Navigator,
    /// Whether the window of the game was in front in the last frame.
    focused: bool,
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

/// Who stands in the road behind the main menu. The care plan does not matter there.
fn star(progress: &Progress, balance: &Balance) -> Setup {
    let mut setup = progress.profile().setup(balance);
    setup.perks.clear();
    setup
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
        theme::install();
        let balance = Balance::builtin().map_err(|error| error.to_string())?;
        let progress = Progress::load(&balance);
        let backdrop = Backdrop::new(balance.clone(), seed(), star(&progress, &balance))
            .map_err(|error| error.to_string())?;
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
        let (scenery, stage) = build(root, &backdrop.world).ok_or_else(incomplete)?;
        let start = backdrop.world.town().start();
        let hearing = Hearing::new(&mut root.clone());
        let hearing = hearing.ok_or_else(|| "a sound is missing".to_owned())?;
        // The sound of the options needs the buses that the sounds have made.
        let options = Options::load();
        options.apply(&Options::default(), root);
        let mut session = Self {
            scenery,
            stage,
            menus: Menus::default(),
            curtain: Curtain::new(root),
            waiting: None,
            hud: Hud::new(root, options.icons(controls.device())).ok_or_else(incomplete)?,
            markers: Markers::new(root).ok_or_else(incomplete)?,
            threats: Threats::new(root).ok_or_else(incomplete)?,
            offers: Offers::new(root).ok_or_else(incomplete)?,
            foe_signs: FoeSigns::new(root).ok_or_else(incomplete)?,
            tidings: Tidings::new(root).ok_or_else(incomplete)?,
            hearing,
            follow: Follow::new(camera.clone(), views.intro, views.play, start),
            camera,
            views,
            controls,
            navigator: Navigator::default(),
            focused: false,
            ahead: 0.0,
            root: root.clone(),
            run: None,
            result: None,
            backdrop: Some(backdrop),
            progress,
            balance,
            options,
        };
        session.show(Page::Title);
        Ok(session)
    }

    /// The device whose buttons are shown.
    fn device(&self) -> Device {
        self.options.icons(self.controls.device())
    }

    /// Opens a screen with nothing to go back to.
    fn show(&mut self, page: Page) {
        self.with_menus(|menus, desk| menus.start(page, desk));
    }

    /// Lets the menus work with everything they may see.
    fn with_menus<T>(
        &mut self,
        work: impl FnOnce(&mut Menus, &mut Desk<'_>) -> T,
    ) -> (T, Option<Cue>) {
        let device = self.device();
        let mut desk = Desk {
            root: &self.root,
            balance: &self.balance,
            run: self.run.as_ref(),
            result: self.result.as_ref(),
            progress: &mut self.progress,
            options: &mut self.options,
            device,
            used_up: self.backdrop.as_ref().map_or(0, |town| town.used_up),
            cue: None,
        };
        let result = work(&mut self.menus, &mut desk);
        (result, desk.cue)
    }

    fn frame(&mut self, passed: f32) -> Result<(), String> {
        let nav = self.navigator.read(&self.root, passed);
        let focused = self
            .root
            .get_window()
            .is_some_and(|window| window.has_focus());
        let distracted = std::mem::replace(&mut self.focused, focused) && !focused;
        let hidden = self.controls.device().is_controller();
        Input::singleton().set_mouse_mode(if hidden {
            MouseMode::HIDDEN
        } else {
            MouseMode::VISIBLE
        });
        if self.curtain.update(passed)
            && let Some(command) = self.waiting.take()
        {
            return self.perform(command).map_err(|error| error.to_string());
        }
        if let Some(backdrop) = &mut self.backdrop {
            backdrop.update(&mut self.stage, passed);
            self.camera.set_transform(backdrop.view());
        }
        if self.menus.is_open() {
            return self.choose(&nav).map_err(|error| error.to_string());
        }
        if self.play(passed) {
            self.finish_trip();
        } else if let Some(reason) = self.interruption(&nav, distracted) {
            self.show(Page::Pause(reason));
            self.hearing.rest(passed, Some(Cue::Accept));
        }
        Ok(())
    }

    /// Why the trip has to stop, if it has to. The result of a trip needs no break.
    fn interruption(&mut self, nav: &Nav, distracted: bool) -> Option<Reason> {
        let lost = self.controls.lost_controller();
        let world = self.run.as_ref()?.world()?;
        let reason = if lost {
            Some(Reason::Controller)
        } else if distracted {
            Some(Reason::Distracted)
        } else {
            nav.pause.then_some(Reason::Asked)
        };
        reason.filter(|_| world.mission().outcome.is_none())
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
                feel(&mut self.follow, world, self.options.share(Setting::Rumble));
            }
        }
        let Some(world) = run.world() else {
            return false;
        };
        self.stage.draw(world, LOCAL, self.ahead / step, passed);
        self.hud
            .show_device(self.options.icons(self.controls.device()));
        self.hud.draw(world, LOCAL, passed);
        let player = world.players().get(LOCAL);
        let aim = player.map_or(Vec2::AHEAD, |player| player.aim);
        self.follow.update(local_position(world), aim, passed);
        let status = self.hud.status_end();
        self.markers
            .draw(world, LOCAL, self.follow.camera(), status);
        self.offers.draw(world, LOCAL);
        let may_open = !self.tidings.draw(world, passed);
        self.foe_signs
            .draw(world, LOCAL, self.follow.camera(), (passed, may_open));
        self.threats
            .draw(world, LOCAL, self.follow.camera(), passed);
        self.hearing.update(world, LOCAL, passed);
        self.hud.shows_end() && Input::singleton().is_action_just_pressed("confirm")
    }

    /// Back from a trip: on to the next choice, or to the result when the run is over.
    fn finish_trip(&mut self) {
        let Some(run) = &mut self.run else {
            return;
        };
        run.leave();
        if run.ending().is_some() {
            self.end_run();
            return;
        }
        self.progress.change(|profile| profile.open(run));
        self.hud.hide();
        self.hearing.travel();
        self.show(Page::Trip);
    }

    /// Puts the deposit bottles into the coffee fund.
    fn pay_out(&mut self) -> Option<RunResult> {
        let run = self.run.take()?;
        let balance = &self.balance;
        let before = self.progress.profile().clone();
        let earnings = self
            .progress
            .change(|profile| profile.finish_run(balance, &run, LOCAL));
        let member = run.team().members.get(LOCAL);
        let character = member.and_then(|own| run.balance().characters.get(own.character));
        Some(RunResult {
            ending: run.ending()?,
            score: run.team().score,
            trips: run.trips(),
            seconds: run.duration(),
            deaths: run.tally(LOCAL).deaths,
            character: character.map_or_else(String::new, |own| own.id.clone()),
            earnings,
            before,
        })
    }

    fn end_run(&mut self) {
        self.hud.hide();
        self.result = self.pay_out();
        if self.result.is_some() {
            self.show(Page::Report);
        }
    }

    /// Whoever quits in the middle of a run gets what is left of the bottles.
    fn close_up(&mut self) {
        if let Some(run) = &mut self.run {
            run.abandon();
            self.pay_out();
        }
    }

    /// The town waits in the background while the player chooses.
    fn choose(&mut self, nav: &Nav) -> Result<(), StartError> {
        if self.curtain.is_closing() {
            self.hearing.rest(nav.seconds, None);
            return Ok(());
        }
        let before = self.options.clone();
        let (command, cue) = self.with_menus(|menus, desk| menus.update(desk, nav));
        self.hearing.rest(nav.seconds, cue);
        self.recast()?;
        if self.options != before {
            self.options.apply(&before, &self.root);
            self.options.store();
            self.follow.set_strength(self.options.share(Setting::Shake));
            if self.options.get(Setting::Language) != before.get(Setting::Language) {
                self.with_menus(|menus, desk| menus.translate(desk));
                self.hud.translate();
            }
        }
        let Some(command) = command else {
            return Ok(());
        };
        let needs_town = match command {
            Command::Vote(vote) => vote != Vote::GoHome,
            Command::ToTitle => self.backdrop.is_none(),
            _ => false,
        };
        if needs_town {
            self.curtain.close();
            self.waiting = Some(command);
            return Ok(());
        }
        self.perform(command)
    }

    fn perform(&mut self, command: Command) -> Result<(), StartError> {
        match command {
            Command::StartRun => self.start_run(),
            Command::Vote(vote) => self.travel(vote),
            Command::Continue => {
                self.menus.close();
                Ok(())
            }
            Command::GiveUp => {
                if let Some(run) = &mut self.run {
                    run.abandon();
                }
                self.end_run();
                Ok(())
            }
            Command::ToTitle => self.return_to_title(),
            Command::Quit => {
                self.root.get_tree().quit();
                Ok(())
            }
        }
    }

    fn start_run(&mut self) -> Result<(), StartError> {
        let balance = self.balance.clone();
        let profile = self.progress.profile();
        let run = Run::new(
            balance,
            seed(),
            &[profile.setup(&self.balance)],
            profile.open_levels,
            &profile.unlocked(&self.balance),
        )?;
        self.run = Some(run);
        self.show(Page::Trip);
        Ok(())
    }

    /// Another town for the main menu, unless the last one is still there.
    fn return_to_title(&mut self) -> Result<(), StartError> {
        self.run = None;
        if self.backdrop.is_none() {
            let star = star(&self.progress, &self.balance);
            let backdrop = Backdrop::new(self.balance.clone(), seed(), star)?;
            if let Some((scenery, stage)) = build(&self.root, &backdrop.world) {
                self.replace_town(scenery, stage);
                self.backdrop = Some(backdrop);
            }
        }
        self.show(Page::Title);
        Ok(())
    }

    /// Whoever is chosen holds the road behind the menu.
    fn recast(&mut self) -> Result<(), StartError> {
        let star = star(&self.progress, &self.balance);
        if let Some(backdrop) = &mut self.backdrop
            && backdrop.recast(star)?
        {
            self.stage.recast(&self.scenery, &backdrop.world);
        }
        Ok(())
    }

    fn replace_town(&mut self, scenery: Gd<Node3D>, stage: Stage) {
        self.scenery.queue_free();
        self.scenery = scenery;
        self.stage = stage;
    }

    fn travel(&mut self, vote: Vote) -> Result<(), StartError> {
        let Some(run) = &mut self.run else {
            return Ok(());
        };
        run.vote(LOCAL, vote)?;
        if let Vote::Go { level, .. } = vote {
            self.progress.change(|profile| profile.level = Some(level));
        }
        if run.ending().is_some() {
            self.end_run();
            return Ok(());
        }
        let Some(world) = run.world() else {
            return Ok(());
        };
        self.menus.close();
        let town = build(&self.root, world);
        let condition = run.destination().and_then(|place| place.condition);
        let condition = condition.and_then(|index| run.balance().run.conditions.get(index));
        let level = menus::level_name(&self.root, run.balance(), run.level().unwrap_or(0));
        self.hud
            .start(&level, condition.map(|condition| condition.id.as_str()));
        let grave = self.progress.profile().grave_text(&self.balance);
        self.hud.set_epitaph(grave);
        self.hearing.start();
        self.follow = Follow::new(
            self.camera.clone(),
            self.views.intro,
            self.views.play,
            world.town().start(),
        );
        self.follow.set_strength(self.options.share(Setting::Shake));
        self.ahead = 0.0;
        if let Some((scenery, stage)) = town {
            self.replace_town(scenery, stage);
            self.backdrop = None;
        }
        Ok(())
    }
}

/// Camera shake and controller rumble. `strength` is what the player has set for the controller.
fn feel(follow: &mut Follow, world: &World, strength: f32) {
    let here = local_position(world);
    let rumble = |weak: f32, strong: f32, seconds: f32| {
        controls::rumble(weak * strength, strong * strength, seconds);
    };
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
        match Session::new(&root) {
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
    }

    /// The game quits, one way or the other.
    fn exit_tree(&mut self) {
        if let Some(session) = &mut self.session {
            session.close_up();
        }
    }
}
