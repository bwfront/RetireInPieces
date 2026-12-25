use std::error::Error;

use game_data::{Balance, Form, Wave};

use super::{Rank, edge, episodes, finale, regroup};
use crate::mission::Outcome;
use crate::tests::{add_kind, hold_fire, player, quiet};
use crate::world::{Event, World};
use crate::{Enemy, Input, Vec2, twist};

type TestResult = Result<(), Box<dyn Error>>;

/// A run at this minute, in which nobody can die or fight back.
fn at_minute(minute: f32, players: usize) -> Result<World, Box<dyn Error>> {
    let mut balance = Balance::builtin()?;
    balance.pensioner.health = f32::MAX;
    balance.growth.level.first = f32::MAX;
    balance.droppings.first_visit = f32::MAX;
    let mut world = World::new(balance, 11, players)?;
    hold_fire(&mut world);
    world.elapsed = minute * 60.0;
    Ok(world)
}

fn walk(way: Vec2) -> Input {
    Input {
        movement: way,
        ..Input::default()
    }
}

/// Everybody who came since `first` stands outside of every picture.
fn newcomers_are_hidden(world: &World, first: u32) -> bool {
    let view = world.balance.horde.view;
    let mut newcomers = world.enemies.iter().filter(|enemy| enemy.id >= first);
    newcomers.all(|enemy| {
        // They have already made their first step, and room for each other.
        let inside = |player: &crate::Player| {
            let offset = enemy.position - player.position;
            edge::shows(&view, offset * 1.06)
        };
        !world.players.iter().any(inside)
    })
}

#[test]
fn nobody_appears_inside_the_picture() -> TestResult {
    let mut world = at_minute(12.0, 2)?;
    // Heirs appear where somebody died.
    world.balance.elites.percent = 0.0;
    let ways = [Vec2::new(0.6, 0.8), Vec2::new(-1.0, 0.0), Vec2::ZERO];
    for tick in 0..2400_usize {
        let first = world.next_id;
        let way = ways
            .get(tick / 300 % ways.len())
            .copied()
            .unwrap_or_default();
        world.step(&[walk(way), walk(way)]);
        assert!(newcomers_are_hidden(&world, first), "tick {tick}");
    }
    assert!(world.next_id > 1000);
    Ok(())
}

#[test]
fn every_wave_has_its_shape_and_stays_hidden_at_first() -> TestResult {
    for form in [
        Form::Around,
        Form::Wall,
        Form::Stream,
        Form::Ring,
        Form::Convoy,
    ] {
        let mut world = quiet(1)?;
        let wave = Wave {
            enemy: "scooter".into(),
            count: 80,
            form,
            after: 0.0,
        };
        episodes::call(&mut world, &wave);
        assert!(
            world.enemies.len() > 20,
            "{form:?}: {}",
            world.enemies.len()
        );
        assert!(newcomers_are_hidden(&world, 0), "{form:?}");
        let marches = world.enemies.iter().filter(|enemy| enemy.march.is_some());
        let expected = !matches!(form, Form::Around | Form::Stream);
        assert_eq!(marches.count() > 0, expected, "{form:?}");
    }
    Ok(())
}

#[test]
fn it_gets_more_and_more() -> TestResult {
    let crowd = |minute: f32, players: usize| -> Result<usize, Box<dyn Error>> {
        let mut world = at_minute(minute, players)?;
        world.horde.next = f32::MAX;
        for _ in 0..1500 {
            world.step(&[]);
        }
        // Those who have died already came too.
        Ok(usize::try_from(world.next_id)?)
    };
    let counts = [
        crowd(0.0, 1)?,
        crowd(2.0, 1)?,
        crowd(6.0, 1)?,
        crowd(14.0, 1)?,
    ];
    assert!(counts.is_sorted_by(|a, b| *a * 5 < *b * 4), "{counts:?}");
    assert!(crowd(2.0, 3)? > crowd(2.0, 1)?);
    Ok(())
}

#[test]
fn there_is_a_limit_and_dangerous_kinds_stay_rare() -> TestResult {
    let mut world = at_minute(19.0, 1)?;
    for _ in 0..1500 {
        world.step(&[]);
        assert!(world.enemies.len() <= world.balance.horde.most_alive);
    }
    let kind = |id: &str| {
        world
            .balance
            .enemies
            .iter()
            .position(|enemy| enemy.id == id)
    };
    let blowers = kind("leaf_blower");
    let count = world
        .enemies
        .iter()
        .filter(|enemy| Some(enemy.kind) == blowers);
    assert!(count.count() < 40);
    assert!(world.enemies.len() > 1000);
    Ok(())
}

#[test]
fn whoever_is_left_behind_comes_back() -> TestResult {
    let mut world = quiet(1)?;
    let here = player(&world)?.position;
    add_kind(&mut world, "scooter", here + Vec2::new(0.0, 90.0));
    regroup(&mut world, &[0]);
    let enemy = world.enemies.first().ok_or("gone")?;
    let far = world.balance.horde.straggler_distance;
    assert!(enemy.position.distance(here) < far);
    assert!(newcomers_are_hidden(&world, 0));

    for enemy in &mut world.enemies {
        enemy.position = here + Vec2::new(0.0, 90.0);
    }
    for _ in 0..12 {
        world.step(&[]);
    }
    assert_eq!(world.enemies.len(), 1);
    assert!(
        world
            .enemies
            .iter()
            .all(|enemy| enemy.position.distance(here) < far)
    );
    Ok(())
}

#[test]
fn something_happens_about_every_minute_and_never_twice_in_a_row() -> TestResult {
    let mut seen: Vec<usize> = Vec::new();
    let mut world = at_minute(0.0, 1)?;
    world.balance.horde.most_alive = 40;
    for flow in &mut world.balance.horde.episodes {
        flow.waves.clear();
    }
    for _ in 0..60 * 60 * 19 {
        world.step(&[]);
        world.enemies.retain(|enemy| enemy.rank != Rank::Giant);
        seen.extend(world.events.iter().filter_map(|event| match event {
            Event::EpisodeBegan { episode } => Some(*episode),
            _ => None,
        }));
    }
    let count = seen.len();
    assert!((18..=24).contains(&count), "{count} episodes");
    assert!(seen.is_sorted_by(|a, b| a != b));
    let giant = |index: &&usize| {
        let episode = world.balance.horde.episodes.get(**index);
        episode.is_some_and(|episode| !episode.giants.is_empty())
    };
    assert!((4..=6).contains(&seen.iter().filter(giant).count()));
    seen.sort_unstable();
    seen.dedup();
    assert!(seen.len() * 10 >= count * 8, "{} of {count}", seen.len());
    Ok(())
}

#[test]
fn every_episode_does_something() -> TestResult {
    for index in 0..Balance::builtin()?.horde.episodes.len() {
        let mut calm = at_minute(12.0, 1)?;
        calm.horde.next = f32::MAX;
        for stage in &mut calm.balance.horde.stages {
            stage.crowd = 60.0;
        }
        for _ in 0..300 {
            calm.step(&[]);
        }
        let mut world = calm.clone();
        episodes::begin(&mut world, index);
        let mut busy = 0;
        for _ in 0..360 {
            calm.step(&[]);
            world.step(&[]);
            busy = busy.max(world.parcels.len() + world.vehicles.len());
        }
        let pace = |world: &World| world.horde.pace(&world.balance);
        let worth =
            |world: &World| -> u32 { world.enemies.iter().map(|enemy| world.worth(enemy)).sum() };
        let id = world
            .balance
            .horde
            .episodes
            .get(index)
            .map(|e| e.id.clone());
        let differs = world.enemies.len() > calm.enemies.len() + 5
            || (pace(&world) - pace(&calm)).abs() > 0.1
            || worth(&world) > worth(&calm) * 3 / 2
            || busy > 0
            || !world.droppings.is_empty();
        assert!(differs, "{id:?}");
    }
    Ok(())
}

#[test]
fn a_giant_leaves_a_chest_with_better_cards() -> TestResult {
    let mut world = quiet(1)?;
    let giant = world
        .balance
        .horde
        .episodes
        .iter()
        .position(|e| !e.giants.is_empty());
    episodes::begin(&mut world, giant.ok_or("no giants")?);
    let chief = world.chief().ok_or("no giant came")?;
    assert!(chief.rank == Rank::Giant && chief.size > 1.0);
    let here = player(&world)?.position;
    let ordinary = world.balance.enemies.iter().map(|enemy| enemy.health);
    assert!(chief.health > ordinary.fold(0.0, f32::max));
    world.enemies.retain_mut(|enemy| {
        enemy.position = here + Vec2::new(0.5, 0.0);
        enemy.health = 0.0;
        enemy.rank == Rank::Giant
    });
    let mut events = Vec::new();
    for _ in 0..3 {
        world.step(&[]);
        events.extend(world.events.iter().cloned());
    }
    let opened = |event: &Event| matches!(event, Event::ChestOpened { player: 0, .. });
    assert!(events.iter().any(opened));
    assert_eq!(world.chests(), []);
    assert!(world.draft().is_some_and(|draft| draft.is_bonus));
    Ok(())
}

fn boss(world: &mut World) -> Option<&mut Enemy> {
    let mut enemies = world.enemies.iter_mut();
    enemies.find(|enemy| enemy.rank == Rank::Boss)
}

#[test]
fn the_boss_comes_in_the_end_and_its_death_wins() -> TestResult {
    let mut world = at_minute(19.99, 1)?;
    let mut began = 0;
    for _ in 0..120 {
        world.step(&[]);
        let mut events = world.events.iter();
        began += usize::from(events.any(|event| *event == Event::FinaleBegan));
    }
    assert_eq!(began, 1);
    assert!(world.time_left() <= 0.0);
    let before = world.enemies.len();
    let boss_now = boss(&mut world).ok_or("no boss")?;
    boss_now.health = boss_now.full_health * 0.5;
    world.step(&[]);
    world.step(&[]);
    assert!(world.enemies.len() > before + 20, "it calls for help");
    assert_eq!(world.mission.outcome, None);
    boss(&mut world).ok_or("no boss")?.health = 0.0;
    world.step(&[]);
    assert!(world.events().contains(&Event::FinaleWon));
    let won = Outcome::Escaped { task_done: true };
    assert_eq!(world.mission.outcome, Some(won));
    Ok(())
}

#[test]
fn the_finale_can_begin_at_any_time() -> TestResult {
    let mut world = quiet(1)?;
    finale::begin(&mut world);
    assert_eq!(world.chief().map(|enemy| enemy.rank), Some(Rank::Boss));
    Ok(())
}

#[test]
fn new_kinds_come_step_by_step() -> TestResult {
    let kinds = |minute: f32, balance: &Balance| {
        let flows = balance.horde.flows.iter();
        flows.filter(|flow| flow.from_minute <= minute).count()
    };
    let mut balance = Balance::builtin()?;
    assert!(kinds(0.0, &balance) <= 2, "nobody is flooded at the start");
    assert!(kinds(3.0, &balance) > kinds(1.0, &balance));
    assert_eq!(kinds(f32::MAX, &balance), balance.enemies.len());
    let before = kinds(2.0, &balance);
    let crowd = balance.horde.stage(2.0).ok_or("no stage")?.crowd;
    twist::hurry(&mut balance, 2.0);
    assert!(kinds(2.0, &balance) > before);
    assert!(balance.horde.stage(2.0).ok_or("no stage")?.crowd > crowd);
    let [easy, .., hard] = balance.run.care_levels.as_slice() else {
        return Err("too few levels".into());
    };
    let changed = |level| -> Result<Balance, Box<dyn Error>> {
        let mut balance = Balance::builtin()?;
        twist::apply(&mut balance, level);
        Ok(balance)
    };
    let (easy, hard) = (changed(easy)?, changed(hard)?);
    assert_eq!(kinds(1.0, &easy), 1);
    let normal = Balance::builtin()?;
    assert!(kinds(5.0, &hard) > kinds(5.0, &normal) + 1);
    assert!(hard.elites.percent > balance.elites.percent * 3.0);
    let every = |balance: &Balance| balance.horde.calendar.every_seconds;
    assert!(every(&hard) < every(&balance) && every(&balance) < every(&easy));
    Ok(())
}
