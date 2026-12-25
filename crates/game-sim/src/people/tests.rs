use std::error::Error;

use game_data::{Balance, Habit, SpotKind, Upgrade};

use crate::{
    Bus, Enemy, Event, Input, Item, Life, Member, Player, Run, Setup, StartError, Vec2, World, loot,
};

type TestResult = Result<(), Box<dyn Error>>;

const UP: Vec2 = Vec2::AHEAD;

fn setup(character: &str, perks: &[&str]) -> Setup {
    Setup {
        character: character.into(),
        perks: perks.iter().map(|id| (*id).into()).collect(),
        ..Setup::default()
    }
}

/// A quiet world whose first character has only this effect, so nothing else is in the way.
fn with(effect: &Upgrade, players: usize) -> Result<World, Box<dyn Error>> {
    let mut balance = Balance::builtin()?;
    balance.director.first_delay = f32::MAX;
    balance.director.guards = 0.0;
    balance.droppings.first_visit = f32::MAX;
    balance.pensioner.arrival_protection_seconds = f32::MIN_POSITIVE;
    for character in &mut balance.characters {
        character.effect = effect.clone();
    }
    Ok(World::new(balance, 7, players)?)
}

fn habit(habit: Habit, players: usize) -> Result<World, Box<dyn Error>> {
    let effect = Upgrade {
        habit,
        ..Upgrade::default()
    };
    with(&effect, players)
}

fn player(world: &World) -> Result<&Player, Box<dyn Error>> {
    Ok(world.players.first().ok_or("no player")?)
}

fn change(world: &mut World, change: impl Fn(&mut Player)) {
    world.players.iter_mut().take(1).for_each(change);
}

fn kill(world: &mut World) {
    change(world, |player| player.health = 0.0);
    world.step(&[]);
}

fn add_enemy(world: &mut World, position: Vec2) {
    if let Some(stats) = world.balance.enemies.first() {
        let mut enemy = Enemy::new(world.next_id, 0, stats, position);
        enemy.health = 10_000.0;
        enemy.attack_delay = f32::MAX;
        world.next_id += 1;
        world.enemies.push(enemy);
    }
}

fn wait(world: &mut World, input: Input, ticks: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        world.step(&[input]);
        events.extend_from_slice(world.events());
    }
    events
}

/// Damage of one player to an enemy at this distance.
fn damage(habit_: Habit, distance: f32, movement: Vec2) -> Result<f32, Box<dyn Error>> {
    let mut world = habit(habit_, 1)?;
    let input = Input {
        movement,
        aim: UP,
        fire: true,
        ..Input::default()
    };
    for _ in 0..90 {
        let here = player(&world)?.position;
        world.enemies.clear();
        add_enemy(&mut world, here + UP * distance);
        world.step(&[input]);
    }
    Ok(player(&world)?.tally.damage)
}

#[test]
fn setups_decide_who_starts_with_what() -> TestResult {
    let balance = Balance::builtin()?;
    let start = |setup: Setup| -> Result<Member, StartError> {
        let run = Run::new(balance.clone(), 1, &[setup], 0, &[])?;
        let member = run.team().members.first().cloned();
        member.ok_or(StartError::Unknown)
    };
    let horst = start(Setup::default())?;
    assert_eq!(horst, start(setup("caretaker", &[]))?);
    assert_eq!((horst.character, horst.perks.len()), (0, 0));
    for (index, character) in balance.characters.iter().enumerate() {
        // Their own weapon comes along, even when nobody has paid for it.
        let member = start(setup(&character.id, &[]))?;
        assert_eq!(member.character, index);
    }
    let other = Setup {
        weapon: "shotgun".into(),
        ..Setup::default()
    };
    assert_ne!(start(other)?.weapon, horst.weapon);
    // The gadget comes along as well, whatever it cost.
    let other = Setup {
        gadget: "emergency_button".into(),
        ..Setup::default()
    };
    assert_ne!(start(other)?.gadget, horst.gadget);
    let other = Setup {
        gadget: "tank".into(),
        ..Setup::default()
    };
    assert!(start(other).is_err());
    assert!(start(setup("minister", &[])).is_err());
    assert!(start(setup("caretaker", &["immortality"])).is_err());
    let many: Vec<&str> = balance.perks.list.iter().map(|p| p.id.as_str()).collect();
    let many = many.get(..=balance.perks.most_slots).ok_or("few perks")?;
    let result = start(setup("caretaker", many));
    assert!(matches!(result, Err(StartError::PerkCount(_))));
    Ok(())
}

#[test]
fn higher_levels_replace_lower_ones() -> TestResult {
    let mut balance = Balance::builtin()?;
    let perk = balance.perks.list.iter().find(|perk| perk.levels.len() > 2);
    let id = perk.ok_or("no perk with levels")?.id.clone();
    for perk in &mut balance.perks.list {
        for (level, health) in perk.levels.iter_mut().zip([10.0, 25.0, 60.0]) {
            level.effect = Upgrade {
                health,
                ..Upgrade::default()
            };
        }
    }
    for (level, health) in [(0, 0.0), (1, 10.0), (2, 25.0), (3, 60.0), (9, 60.0)] {
        let perks = vec![id.as_str(); level];
        let mut run = Run::new(balance.clone(), 1, &[setup("", &perks)], 0, &[])?;
        run.vote(0, crate::Vote::Go { place: 0, level: 0 })?;
        let world = run.world().ok_or("no trip")?;
        let more = player(world)?.loadout.health - balance.pensioner.health;
        assert!((more - health).abs() < 0.01, "level {level}: {more}");
    }
    Ok(())
}

#[test]
fn characters_and_perks_survive_death() -> TestResult {
    let balance = Balance::builtin()?;
    let mut run = Run::new(balance, 1, &[setup("gardener", &["elbows"])], 0, &[])?;
    let before = run.team().members.first().cloned().ok_or("no member")?;
    run.vote(0, crate::Vote::Go { place: 0, level: 0 })?;
    let mut world = run.world().cloned().ok_or("no trip")?;
    kill(&mut world);
    wait(&mut world, Input::default(), 60 * 6);
    let heir = player(&world)?;
    assert!(heir.is_alive());
    assert_eq!(heir.generation, 1);
    assert_eq!(heir.member().character, before.character);
    assert_eq!(heir.member().perks, before.perks);
    assert_eq!(heir.loadout.gnomes, 2);
    assert_eq!(heir.tally.deaths, 1);
    Ok(())
}

#[test]
fn runs_start_with_what_the_care_plan_promises() -> TestResult {
    let balance = Balance::builtin()?;
    let run = |perks: &[&str]| Run::new(balance.clone(), 1, &[setup("", perks)], 0, &[]);
    let plain = run(&[])?;
    let bag = run(&["goody_bag", "goody_bag"])?;
    let upgrades = |run: &Run| run.team().members.first().map(|m| m.upgrades.len());
    assert_eq!((upgrades(&plain), upgrades(&bag)), (Some(0), Some(2)));
    assert!(run(&["large_family"])?.team().reserves > plain.team().reserves);
    let mut attic = run(&["attic_find"])?;
    attic.vote(0, crate::Vote::Go { place: 0, level: 0 })?;
    assert_eq!(attic.world().ok_or("no trip")?.offers().len(), 1);
    Ok(())
}

#[test]
fn steady_and_close_shots_do_more() -> TestResult {
    let steady = Habit {
        steady_damage_percent: 100.0,
        ..Habit::default()
    };
    let close = Habit {
        close_damage_percent: 100.0,
        ..Habit::default()
    };
    let still = Vec2::ZERO;
    let step_right = Vec2::new(1.0, 0.0);
    let factor = |habit: &Habit, distance, movement| -> Result<f32, Box<dyn Error>> {
        let plain = damage(Habit::default(), distance, movement)?;
        Ok(damage(habit.clone(), distance, movement)? / plain)
    };
    assert!((factor(&steady, 4.0, still)? - 2.0).abs() < 0.05);
    assert!(factor(&steady, 4.0, step_right)? < 1.3);
    assert!((factor(&close, 4.0, still)? - 2.0).abs() < 0.05);
    assert!((factor(&close, 12.0, still)? - 1.0).abs() < 0.05);
    Ok(())
}

#[test]
fn healers_help_everyone_close_by() -> TestResult {
    let healing = Habit {
        aura_heal: 10.0,
        healing_percent: 100.0,
        ..Habit::default()
    };
    let mut world = habit(healing, 3)?;
    // Only the first one heals.
    for player in world.players.iter_mut().skip(1) {
        player.loadout.habit = Habit::default();
    }
    for player in &mut world.players {
        player.health = 10.0;
    }
    for player in world.players.iter_mut().skip(2) {
        player.position += UP * 30.0;
    }
    wait(&mut world, Input::default(), 60);
    let health: Vec<f32> = world.players.iter().map(|p| p.health).collect();
    let [healer, friend, stranger] = health.as_slice() else {
        return Err("three players".into());
    };
    assert!((healer - 30.0).abs() < 0.5, "twice as much: {healer}");
    assert!((friend - 20.0).abs() < 0.5, "{friend}");
    assert!((stranger - 10.0).abs() < 0.01, "{stranger}");
    Ok(())
}

#[test]
fn a_dash_hits_everyone_in_its_way_once() -> TestResult {
    let mut world = habit(
        Habit {
            dash_damage: 50.0,
            ..Habit::default()
        },
        1,
    )?;
    let here = player(&world)?.position;
    add_enemy(&mut world, here + UP * 2.0);
    add_enemy(&mut world, here + UP * -6.0);
    let dash = Input {
        movement: UP,
        dash: true,
        ..Input::default()
    };
    world.step(&[dash]);
    wait(&mut world, Input::default(), 20);
    let hurt: Vec<f32> = world.enemies.iter().map(|e| 10_000.0 - e.health).collect();
    assert_eq!(hurt, [50.0, 0.0]);
    Ok(())
}

#[test]
fn the_first_upgrades_go_straight_to_the_heir() -> TestResult {
    let mut world = habit(
        Habit {
            kept_upgrades: 2,
            ..Habit::default()
        },
        1,
    )?;
    let balance = world.balance.clone();
    change(&mut world, |player| player.equip(&balance, &[3, 1, 4, 0]));
    kill(&mut world);
    let urn = world.urns.first().ok_or("no urn")?;
    assert_eq!(urn.upgrades, [4, 0]);
    let member = world.team().members.first().cloned().ok_or("no member")?;
    assert_eq!(member.upgrades, [3, 1, 4, 0], "nothing is lost on the bus");
    wait(&mut world, Input::default(), 60 * 4);
    assert_eq!(player(&world)?.upgrades.get(..2), Some([3, 1].as_slice()));
    Ok(())
}

#[test]
fn whoever_withdraws_from_death_gets_up_at_the_grave() -> TestResult {
    let mut world = habit(
        Habit {
            free_returns: 1,
            ..Habit::default()
        },
        1,
    )?;
    let reserves = world.reserves;
    let grave = player(&world)?.position;
    kill(&mut world);
    wait(&mut world, Input::default(), 60 * 4);
    let same = player(&world)?;
    assert!(same.is_alive() && same.position.distance(grave) < 1.0);
    assert_eq!((same.generation, same.returns), (0, 0));
    assert_eq!(world.reserves, reserves);
    kill(&mut world);
    wait(&mut world, Input::default(), 60 * 4);
    assert_eq!(player(&world)?.generation, 1, "only once per trip");
    assert_eq!(world.reserves, reserves - 1);
    Ok(())
}

#[test]
fn a_living_will_buys_a_moment_after_death() -> TestResult {
    let mut world = habit(
        Habit {
            stubborn_seconds: 1.0,
            healing_percent: 50.0,
            death_bottles: 7,
            ..Habit::default()
        },
        1,
    )?;
    kill(&mut world);
    assert!(world.events().contains(&Event::LastStand { player: 0 }));
    change(&mut world, |player| player.heal(500.0));
    let shots = wait(
        &mut world,
        Input {
            fire: true,
            ..Input::default()
        },
        50,
    );
    assert!(shots.contains(&Event::Shot { player: 0 }));
    assert!(player(&world)?.is_alive());
    assert_eq!((world.score.deaths, world.score.bottles), (0, 0));
    wait(&mut world, Input::default(), 20);
    assert!(matches!(player(&world)?.life, Life::Waiting(_)));
    assert_eq!((world.score.deaths, world.score.bottles), (1, 7));
    Ok(())
}

#[test]
fn offers_have_what_the_care_plan_adds() -> TestResult {
    let mut world = habit(
        Habit {
            extra_choices: 9,
            crate_bottles: 5,
            rerolls: 1,
            ..Habit::default()
        },
        2,
    )?;
    world.rerolls = 1;
    let here = player(&world)?.position;
    loot::drop_offer(&mut world, here, loot::Goods::Upgrades);
    let items = |world: &World| -> Vec<Item> {
        let choices = world.offers.iter().flat_map(|offer| &offer.choices);
        choices.map(|choice| choice.item).collect()
    };
    let before = items(&world);
    let upgrades = world.balance.perks.most_choices;
    assert_eq!(before.len(), upgrades + 2, "a limit, bottles, and a reroll");
    let mut take = |wanted: Item| -> TestResult {
        let mut choices = world.offers.iter().flat_map(|offer| &offer.choices);
        let choice = choices.find(|choice| choice.item == wanted);
        let place = choice.ok_or("no such crate")?.position;
        change(&mut world, |player| player.position = place);
        wait(&mut world, Input::default(), 60);
        let press = Input {
            interact: true,
            ..Input::default()
        };
        assert_ne!(wait(&mut world, press, 1), []);
        Ok(())
    };
    take(Item::Reroll)?;
    take(Item::Bottles(5))?;
    let after = items(&world);
    assert!(!after.contains(&Item::Reroll), "used up");
    assert!(
        before
            .iter()
            .take(upgrades)
            .all(|item| !after.contains(item))
    );
    assert_eq!(world.score.bottles, 5);
    assert_eq!(
        world.offers.first().map(|o| o.taken.clone()),
        Some(vec![true, false])
    );
    Ok(())
}

#[test]
fn keys_and_tickets_save_time() -> TestResult {
    let call = |habit_: Habit| -> Result<(u32, f32), Box<dyn Error>> {
        let mut world = habit(habit_, 1)?;
        let mut spots = world.mission.spots.iter();
        let stop = spots.find(|spot| spot.kind == SpotKind::BusStop);
        let stop = stop.ok_or("no bus stop")?.position;
        change(&mut world, |player| player.position = stop);
        let hold = Input {
            interact: true,
            ..Input::default()
        };
        for tick in 0..600 {
            if let Bus::Coming(left) = world.mission.bus {
                return Ok((tick, left));
            }
            world.step(&[hold]);
        }
        Err("the bus never came".into())
    };
    let plain = call(Habit::default())?;
    let quick = call(Habit {
        use_percent: 100.0,
        bus_percent: 100.0,
        ..Habit::default()
    })?;
    assert!(quick.0.abs_diff(plain.0 / 2) <= 2, "{quick:?} {plain:?}");
    assert!((plain.1 / quick.1 - 2.0).abs() < 0.01);
    Ok(())
}

#[test]
fn the_pigeon_spares_its_friends() -> TestResult {
    for (pigeon_friend, spared) in [(false, false), (true, true)] {
        let mut world = habit(
            Habit {
                pigeon_friend,
                ..Habit::default()
            },
            1,
        )?;
        let here = player(&world)?.position;
        add_enemy(&mut world, here + UP * 20.0);
        world.pigeon.away = 0.0;
        world.step(&[]);
        let target = world.droppings.first().ok_or("no dropping")?.position;
        assert_eq!(target.distance(here) > 15.0, spared);
    }
    Ok(())
}
