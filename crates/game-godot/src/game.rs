//! Runs the simulation in fixed steps and shows it.

use game_data::Balance;
use game_sim::{Event, Input as Wish, Run, Setup, StartError, Vec2, World};
use godot::classes::input::MouseMode;
use godot::classes::{Camera3D, INode3D, Input, InputEvent, Node3D, Time};
use godot::prelude::*;

use crate::backdrop::Backdrop;
use crate::camera::Follow;
use crate::controls::{self, Controls};
use crate::device::Device;
use crate::draft::{Answer, Drafting};
use crate::foe_signs::FoeSigns;
use crate::hearing::Hearing;
use crate::hud::{Hud, Scene};
use crate::looks::look;
use crate::markers::Markers;
use crate::menus::{Command, Cue, Desk, Menus, Page, Reason, RunResult};
use crate::numbers::{Numbers, Wanted};
use crate::options::{Options, Setting};
use crate::pace::Pace;
use crate::progress::Progress;
use crate::space::seconds;
use crate::stage::Stage;
use crate::threats::Threats;
use crate::tidings::Tidings;
use crate::ui::curtain::Curtain;
use crate::ui::gallery::Gallery;
use crate::ui::goods;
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
    /// The town behind the main menu, until the first run replaces it.
    backdrop: Option<Backdrop>,
    /// Everything that belongs to the current town.
    scenery: Gd<Node3D>,
    stage: Stage,
    menus: Menus,
    curtain: Curtain,
    /// Happens as soon as the curtain is shut.
    waiting: Option<Command>,
    hud: Hud,
    numbers: Numbers,
    markers: Markers,
    threats: Threats,
    foe_signs: FoeSigns,
    tidings: Tidings,
    drafting: Drafting,
    gallery: Gallery,
    pace: Pace,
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

/// Everything that is shown on cards and has no drawn picture.
fn models(balance: &Balance) -> Vec<String> {
    let weapons = balance.weapons.iter();
    let weapons = weapons.map(|weapon| goods::model("weapon", &weapon.id));
    let others = ["crate".to_owned(), "pills".to_owned()];
    others.into_iter().chain(weapons).collect()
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
            numbers: Numbers::new(root).ok_or_else(incomplete)?,
            markers: Markers::new(root).ok_or_else(incomplete)?,
            threats: Threats::new(root).ok_or_else(incomplete)?,
            foe_signs: FoeSigns::new(root).ok_or_else(incomplete)?,
            tidings: Tidings::new(root).ok_or_else(incomplete)?,
            drafting: Drafting::new(),
            gallery: Gallery::new(root, models(&balance)),
            pace: Pace::new(),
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
        session.show(&[Page::Title]);
        Ok(session)
    }

    /// The device whose buttons are shown.
    fn device(&self) -> Device {
        self.options.icons(self.controls.device())
    }

    /// Opens the last of these screens. The ones before it are the way back.
    fn show(&mut self, path: &[Page]) {
        self.with_menus(|menus, desk| menus.start(path, desk));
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
        self.gallery.update();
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
        if self.play(&nav) {
            self.end_run();
        } else if let Some(reason) = self.interruption(&nav, distracted) {
            self.show(&[Page::Pause(reason)]);
            self.hearing.rest(passed, Some(Cue::Accept));
        }
        Ok(())
    }

    /// Why the run has to stop, if it has to. The result of a run needs no break.
    fn interruption(&mut self, nav: &Nav, distracted: bool) -> Option<Reason> {
        let lost = self.controls.lost_controller();
        let world = self.run.as_ref()?.world();
        let reason = if lost {
            Some(Reason::Controller)
        } else if distracted {
            Some(Reason::Distracted)
        } else {
            nav.pause.then_some(Reason::Asked)
        };
        reason.filter(|_| world.mission().outcome.is_none())
    }

    /// Returns whether the player has seen how the run has ended.
    fn play(&mut self, nav: &Nav) -> bool {
        let device = self.options.icons(self.controls.device());
        let Some(run) = &mut self.run else {
            return false;
        };
        let real = nav.seconds;
        let view = (run.world(), LOCAL);
        let cue = self
            .drafting
            .update(&self.root, &self.gallery, view, nav, device);
        if let Some(cue) = cue {
            self.hearing.draft(cue);
        }
        let waits = run.world().draft().is_some();
        let (passed, shown) = self.pace.pass(real, waits);
        let world = run.world();
        let step = world.seconds_per_tick();
        let wish = self
            .controls
            .read(self.follow.camera(), local_position(world));
        self.ahead = (self.ahead + passed).min(step * f32::from(MOST_STEPS_PER_FRAME));
        let wanted = Wanted::from_choice(self.options.choice(Setting::Numbers));
        for _ in 0..MOST_STEPS_PER_FRAME {
            if self.ahead < step {
                break;
            }
            self.ahead -= step;
            let Answer { pick, reroll } = self.drafting.answer();
            run.step(&[Wish {
                pick,
                reroll,
                ..wish
            }]);
            self.drafting.used();
            self.controls.used();
            let world = run.world();
            self.stage.advance(world);
            self.numbers.react(world, wanted);
            if let Some(rank) = self.hud.react(world, LOCAL) {
                self.hearing.streak(rank);
            }
            self.hearing.react(world, LOCAL);
            feel(&mut self.follow, world, self.options.share(Setting::Rumble));
            self.pace.react(world.events());
        }
        let world = run.world();
        let share = self.ahead / step;
        self.stage.set_amount(self.options.share(Setting::Amount));
        self.stage.draw(world, LOCAL, share, shown);
        let player = world.players().get(LOCAL);
        let aim = player.map_or(Vec2::AHEAD, |player| player.aim);
        self.follow.update(local_position(world), aim, shown);
        let feet = self.stage.feet(LOCAL, share);
        self.numbers.draw(self.follow.camera(), feet, shown);
        self.hud.show_device(device);
        self.hud.draw(&Scene {
            world,
            local: LOCAL,
            feet,
            camera: self.follow.camera(),
            gallery: &self.gallery,
            seconds: real,
        });
        self.markers.draw(world, LOCAL, self.follow.camera());
        let may_open = !self.tidings.draw(world, shown);
        self.foe_signs
            .draw(world, LOCAL, self.follow.camera(), (shown, may_open));
        self.threats.draw(world, LOCAL, self.follow.camera(), shown);
        self.hearing.update(world, LOCAL, real);
        let is_impatient = Input::singleton().is_action_just_pressed("confirm");
        self.hud.is_over(is_impatient)
    }

    /// Puts the deposit bottles into the coffee fund.
    fn pay_out(&mut self) -> Option<RunResult> {
        let mut run = self.run.take()?;
        run.leave();
        run.abandon();
        let past = run.past();
        let balance = &self.balance;
        let before = self.progress.profile().clone();
        let earnings = self
            .progress
            .change(|profile| profile.finish_run(balance, &past, LOCAL));
        Some(RunResult {
            past,
            earnings,
            before,
        })
    }

    fn end_run(&mut self) {
        self.hud.hide();
        self.drafting.clear();
        self.result = self.pay_out();
        if self.result.is_some() {
            self.show(&[Page::Report]);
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
            Command::StartRun => true,
            Command::ToHome => self.backdrop.is_none(),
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
            Command::Continue => {
                self.menus.close();
                Ok(())
            }
            Command::GiveUp => {
                self.end_run();
                Ok(())
            }
            Command::ToHome => self.return_home(),
            Command::Quit => {
                self.root.get_tree().quit();
                Ok(())
            }
        }
    }

    /// Off to the town that the player has chosen.
    fn start_run(&mut self) -> Result<(), StartError> {
        let profile = self.progress.profile();
        let place = profile.place(&self.balance);
        let run = Run::new(
            self.balance.clone(),
            seed(),
            &[profile.setup(&self.balance)],
            place,
            &profile.unlocked(&self.balance),
        )?;
        let world = run.world();
        let Some((scenery, stage)) = build(&self.root, world) else {
            return Ok(());
        };
        self.menus.close();
        self.hud.start();
        self.numbers.clear();
        self.hud.set_epitaph(profile.grave_text(&self.balance));
        self.hearing.start();
        self.follow = Follow::new(
            self.camera.clone(),
            self.views.intro,
            self.views.play,
            world.town().start(),
        );
        self.follow.set_strength(self.options.share(Setting::Shake));
        self.ahead = 0.0;
        self.drafting.clear();
        self.pace = Pace::new();
        self.replace_town(scenery, stage);
        self.backdrop = None;
        self.run = Some(run);
        Ok(())
    }

    /// Another town behind the menus, unless the last one is still there.
    fn return_home(&mut self) -> Result<(), StartError> {
        self.run = None;
        if self.backdrop.is_none() {
            let star = star(&self.progress, &self.balance);
            let backdrop = Backdrop::new(self.balance.clone(), seed(), star)?;
            if let Some((scenery, stage)) = build(&self.root, &backdrop.world) {
                self.replace_town(scenery, stage);
                self.backdrop = Some(backdrop);
            }
        }
        self.show(&[Page::Title, Page::Home]);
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
}

/// Camera shake and controller rumble. `strength` is what the player has set for the controller.
fn feel(follow: &mut Follow, world: &World, strength: f32) {
    let here = local_position(world);
    let rumble = |weak: f32, strong: f32, seconds: f32| {
        controls::rumble(weak * strength, strong * strength, seconds);
    };
    for event in world.events() {
        match event {
            Event::Shot {
                player: LOCAL,
                weapon,
                ..
            } => {
                let shooter = world.players().get(LOCAL);
                // Five weapons at once must not turn the picture into an earthquake.
                if let Some(player) = shooter.filter(|shooter| shooter.weapon() == *weapon) {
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
            godot_error!("The run cannot start: {problem}");
        }
    }

    /// The game quits, one way or the other. A run in between counts as it is.
    fn exit_tree(&mut self) {
        if let Some(session) = &mut self.session {
            session.pay_out();
        }
    }
}
