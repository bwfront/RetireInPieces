use std::error::Error;

use game_data::{Balance, SpotKind};

use crate::{
    Bus, Enemy, Event, Input, Item, Life, MAX_PLAYERS, Outcome, Player, Stage, Urn, Vec2, World,
    director, loot,
};

mod arsenal;

pub(crate) type TestResult = Result<(), Box<dyn Error>>;

pub(crate) const UP: Vec2 = Vec2::AHEAD;
const USE: Input = Input {
    movement: Vec2::ZERO,
    aim: Vec2::ZERO,
    fire: false,
    dash: false,
    interact: true,
    gadget: false,
    pick: None,
    reroll: false,
};

fn world(players: usize) -> Result<World, Box<dyn Error>> {
    Ok(World::new(Balance::builtin()?, 7, players)?)
}

/// A world in which nothing attacks on its own.
pub(crate) fn quiet(players: usize) -> Result<World, Box<dyn Error>> {
    let mut balance = Balance::builtin()?;
    balance.director.first_delay = f32::MAX;
    balance.director.guards = 0.0;
    balance.droppings.first_visit = f32::MAX;
    balance.pensioner.arrival_protection_seconds = f32::MIN_POSITIVE;
    Ok(World::new(balance, 7, players)?)
}

pub(crate) fn player(world: &World) -> Result<&Player, Box<dyn Error>> {
    Ok(world.players.first().ok_or("no player")?)
}

fn add_enemy(world: &mut World, position: Vec2) {
    add_kind(world, "scooter", position);
}

pub(crate) fn add_kind(world: &mut World, id: &str, position: Vec2) {
    let kinds = world.balance.enemies.iter().enumerate();
    for (kind, stats) in kinds.filter(|(_, stats)| stats.id == id) {
        let enemy = Enemy::new(world.next_id, kind, stats, position);
        world.next_id += 1;
        world.enemies.push(enemy);
    }
}

fn place(world: &mut World, position: Vec2) {
    for player in &mut world.players {
        player.position = position;
    }
}

fn spot(world: &World, kind: SpotKind) -> Result<Vec2, Box<dyn Error>> {
    let mut spots = world.mission.spots.iter();
    let spot = spots.find(|spot| spot.kind == kind).ok_or("no such spot")?;
    Ok(spot.position)
}

fn upgrade(world: &World, id: &str) -> Result<usize, Box<dyn Error>> {
    let mut list = world.balance.upgrades.list.iter();
    Ok(list
        .position(|upgrade| upgrade.id == id)
        .ok_or("no such upgrade")?)
}

fn equip(world: &mut World, id: &str) -> TestResult {
    let index = upgrade(world, id)?;
    for player in &mut world.players {
        player.equip(&world.balance, &[index]);
    }
    Ok(())
}

pub(crate) fn run(world: &mut World, input: Input, ticks: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..ticks {
        world.step(&[input]);
        events.extend_from_slice(world.events());
    }
    events
}

/// Busy inputs that differ per player and over time.
fn scripted(tick: u16, player: u8) -> Input {
    let angle = f32::from(tick).mul_add(0.03, f32::from(player));
    Input {
        movement: Vec2::new(angle.sin(), (angle * 0.7).cos()),
        aim: Vec2::new((angle * 0.4).sin(), 1.0),
        fire: tick % 200 < 150,
        dash: tick.is_multiple_of(90),
        interact: tick % 400 > 300,
        gadget: tick % 500 > 480,
        pick: None,
        reroll: false,
    }
}

#[test]
fn same_seed_and_inputs_give_the_same_run() -> TestResult {
    let play = |seed: u64| -> Result<Vec<u64>, Box<dyn Error>> {
        let mut world = World::new(Balance::builtin()?, seed, 3)?;
        let mut prints = Vec::new();
        for tick in 0..3600 {
            world.step(&[0, 1, 2].map(|player| scripted(tick, player)));
            if tick % 100 == 0 {
                prints.push(world.fingerprint()?);
            }
        }
        assert!(world.score().kills > 0, "the replay should contain a fight");
        Ok(prints)
    };
    assert_eq!(play(1)?, play(1)?);
    assert_ne!(play(1)?, play(2)?);
    Ok(())
}

#[test]
fn only_supported_player_counts_start() -> TestResult {
    assert!(world(0).is_err());
    assert!(world(MAX_PLAYERS + 1).is_err());
    for count in 1..=MAX_PLAYERS {
        let world = world(count)?;
        let mut spots: Vec<f32> = world.players().iter().map(|p| p.position.x).collect();
        spots.dedup_by(|a, b| (*a - *b).abs() < 0.9);
        assert_eq!(spots.len(), count, "players start apart");
    }
    Ok(())
}

#[test]
fn pensioners_stay_on_the_map_and_out_of_walls() -> TestResult {
    for tick in 0..32_u8 {
        let mut world = quiet(1)?;
        let angle = f32::from(tick) * 0.2;
        let input = Input {
            movement: Vec2::new(angle.sin(), angle.cos()),
            dash: true,
            ..Input::default()
        };
        for _ in 0..1800 {
            world.step(&[input]);
            let position = player(&world)?.position;
            let radius = world.balance.pensioner.radius - 0.01;
            assert!(!world.town.is_blocked(position, radius), "{position:?}");
        }
    }
    Ok(())
}

#[test]
fn broken_inputs_do_no_harm() -> TestResult {
    let mut world = quiet(1)?;
    let input = Input {
        movement: Vec2::new(f32::NAN, f32::INFINITY),
        aim: Vec2::new(f32::INFINITY, 0.0),
        fire: true,
        dash: true,
        interact: true,
        gadget: true,
        pick: None,
        reroll: false,
    };
    run(&mut world, input, 60);
    let fast = Input {
        movement: Vec2::new(0.0, 1.0e6),
        ..Input::default()
    };
    run(&mut world, fast, 60);
    let player = player(&world)?;
    assert!(player.position.length().is_finite());
    assert!(player.velocity.length() <= world.balance.pensioner.speed + 0.01);
    Ok(())
}

#[test]
fn the_minigun_spins_up_and_then_kills() -> TestResult {
    let mut world = quiet(1)?;
    let start = player(&world)?.position;
    add_enemy(&mut world, start + UP * 12.0);
    let fire = Input {
        aim: UP,
        fire: true,
        ..Input::default()
    };
    assert!(
        run(&mut world, fire, 10).is_empty(),
        "no shot while spinning up"
    );
    let events = run(&mut world, fire, 120);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Struck { .. }))
    );
    assert!(world.enemies().is_empty());
    assert_eq!(world.score().kills, 1);
    Ok(())
}

#[test]
fn the_fire_rate_matches_the_data() -> TestResult {
    let mut world = quiet(1)?;
    let fire = Input {
        aim: UP,
        fire: true,
        ..Input::default()
    };
    run(&mut world, fire, 60);
    let events = run(&mut world, fire, 180);
    let shots = events
        .iter()
        .filter(|event| matches!(event, Event::Shot { .. }))
        .count();
    let expected = usize::try_from(60_u32)?;
    assert!(shots.abs_diff(expected) <= 1, "{shots} shots in 3 seconds");
    Ok(())
}

#[test]
fn walls_stop_bullets() -> TestResult {
    let mut world = quiet(1)?;
    let shed = tile_with(&world, "garden_shed")?;
    place(&mut world, shed - UP * 6.0);
    add_enemy(&mut world, shed + UP * 4.0);
    let aim = Input {
        aim: UP,
        fire: true,
        ..Input::default()
    };
    // Too short for the enemy to drive around the shed.
    run(&mut world, aim, 30);
    assert_eq!(world.enemies().len(), 1);
    assert!(
        world
            .enemies()
            .iter()
            .all(|enemy| enemy.health >= enemy.full_health)
    );
    Ok(())
}

pub(crate) fn tile_with(world: &World, id: &str) -> Result<Vec2, Box<dyn Error>> {
    let mut tiles = world.town.tiles().iter();
    let is = |index: usize| {
        let mut structure = world.balance.town.structures.iter().skip(index);
        structure.next().is_some_and(|item| item.id == id)
    };
    let tile = tiles.find(|tile| tile.structure.is_some_and(is));
    Ok(tile.ok_or("no such structure")?.center)
}

#[test]
fn enemies_find_their_way_around_buildings() -> TestResult {
    let mut world = quiet(1)?;
    let target = tile_with(&world, "callcenter")?;
    place(&mut world, target - UP * 7.0);
    let start = target + UP * 7.0;
    for shift in [-5.0, 0.0, 5.0] {
        add_enemy(&mut world, start + Vec2::new(shift, 0.0));
    }
    let events = run(&mut world, Input::default(), 600);
    assert!(events.contains(&Event::PlayerHurt { player: 0 }));
    Ok(())
}

#[test]
fn the_dead_are_replaced_and_the_state_saves_money() -> TestResult {
    let mut world = quiet(1)?;
    run(&mut world, Input::default(), 1);
    if let Some(player) = world.players.first_mut() {
        player.health = 1.0;
    }
    let position = player(&world)?.position;
    add_enemy(&mut world, position + Vec2::new(0.0, 0.8));
    let events = run(&mut world, Input::default(), 5);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::PlayerDied { .. }))
    );
    assert!(!player(&world)?.is_alive());
    assert_eq!(
        world.score().pension_saved,
        world.balance.rules.pension_saved
    );
    let grave = player(&world)?.position;
    world.enemies.clear();
    let events = run(&mut world, Input::default(), 200);
    assert!(events.contains(&Event::PlayerArrived { player: 0 }));
    let player = player(&world)?;
    assert!(player.is_alive());
    assert_eq!(player.generation, 1);
    assert_eq!(world.reserves(), world.balance.mission.reserves - 1);
    let away = player.position.distance(grave);
    assert!(away <= world.balance.rules.respawn_distance + 0.1);
    Ok(())
}

#[test]
fn dashing_through_a_scooter_does_not_hurt() -> TestResult {
    let mut world = quiet(1)?;
    run(&mut world, Input::default(), 1);
    let start = player(&world)?.clone();
    add_enemy(&mut world, start.position + UP);
    let dash = Input {
        movement: UP,
        dash: true,
        ..Input::default()
    };
    run(&mut world, dash, 8);
    assert!(player(&world)?.health >= start.health);
    assert!(player(&world)?.position.y > start.position.y + 1.5);
    Ok(())
}

#[test]
fn exploding_batteries_chain() -> TestResult {
    let mut world = quiet(1)?;
    for enemy in &mut world.balance.enemies {
        enemy.blast_percent = 100;
    }
    for step in 0..8_u8 {
        let start = world.town.start();
        add_enemy(
            &mut world,
            start + UP * 2.0f32.mul_add(f32::from(step), 14.0),
        );
    }
    if let Some(enemy) = world.enemies.first_mut() {
        enemy.health = 0.0;
    }
    world.step(&[]);
    assert!(world.enemies().is_empty());
    assert_eq!(world.score().kills, 8);
    Ok(())
}

#[test]
fn droppings_warn_first_and_can_be_dodged() -> TestResult {
    let landing = |input: Input| -> Result<f32, Box<dyn Error>> {
        let mut world = quiet(1)?;
        world.pigeon.away = 0.0;
        world.balance.droppings.visit_seconds = 0.5;
        run(&mut world, input, 1);
        assert_eq!(world.droppings().len(), 1);
        let ticks = 120;
        let events = run(&mut world, input, ticks);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::DroppingLanded { .. }))
        );
        Ok(player(&world)?.health)
    };
    let full = Balance::builtin()?.pensioner.health;
    assert!(landing(Input::default())? < full);
    let walking = Input {
        movement: UP,
        ..Input::default()
    };
    assert!(landing(walking)? >= full);
    Ok(())
}

#[test]
fn pressure_grows_with_time_players_and_alarm() -> TestResult {
    let data = Balance::builtin()?;
    for players in 1..MAX_PLAYERS {
        let rate = |minutes, players, alarm| director::rate(&data, minutes, players, alarm);
        assert!(rate(1.0, players, false) > rate(0.0, players, false));
        assert!(rate(1.0, players + 1, false) > rate(1.0, players, false));
        assert!(rate(1.0, players, true) > rate(1.0, players, false));
    }
    Ok(())
}

#[test]
fn enemies_appear_out_of_sight() -> TestResult {
    let mut world = world(1)?;
    world.enemies.clear();
    world.balance.pensioner.health = f32::MAX;
    let mut seen = 0;
    for _ in 0..3600 {
        world.step(&[]);
        for enemy in world.enemies().iter().filter(|enemy| enemy.id >= seen) {
            let distance = enemy.position.distance(player(&world)?.position);
            assert!(distance > world.balance.director.spawn_near - 4.0);
        }
        seen = world.next_id;
    }
    assert!(!world.enemies().is_empty());
    Ok(())
}

#[test]
fn guards_sleep_until_someone_comes_or_shoots() -> TestResult {
    let mut world = quiet(1)?;
    let far = player(&world)?.position + UP * 60.0;
    add_enemy(&mut world, far);
    for enemy in &mut world.enemies {
        enemy.awake = false;
    }
    run(&mut world, Input::default(), 120);
    assert!(world.enemies().iter().all(|enemy| !enemy.awake));
    if let Some(enemy) = world.enemies.first_mut() {
        enemy.hurt(1.0, Some(0));
        assert!(enemy.awake);
    }
    Ok(())
}

#[test]
fn scammers_throw_phones_and_leaf_blowers_push() -> TestResult {
    let mut world = quiet(1)?;
    let start = player(&world)?.position;
    add_kind(&mut world, "scammer", start + UP * 10.0);
    let events = run(&mut world, Input::default(), 120);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Thrown { .. }))
    );
    assert!(events.contains(&Event::PlayerHurt { player: 0 }));

    let mut world = quiet(1)?;
    add_kind(&mut world, "leaf_blower", start + UP * 6.0);
    run(&mut world, Input::default(), 60);
    assert!(player(&world)?.position.y < start.y - 1.0);
    Ok(())
}

#[test]
fn upgrades_change_the_weapon_and_add_up() -> TestResult {
    let mut world = quiet(1)?;
    let before = player(&world)?.loadout.clone();
    for id in [
        "hearing_aid",
        "hearing_aid",
        "second_barrel",
        "angora_underwear",
    ] {
        equip(&mut world, id)?;
    }
    let after = player(&world)?;
    let gain = after.loadout.weapon.damage / before.weapon.damage;
    assert!((gain - 1.5).abs() < 0.01);
    assert!(after.health > before.health);
    let fire = Input {
        aim: UP,
        fire: true,
        ..Input::default()
    };
    run(&mut world, fire, 60);
    let shots = world.bullets().len();
    let mut plain = quiet(1)?;
    run(&mut plain, fire, 60);
    assert_eq!(shots, plain.bullets().len() * 2);
    Ok(())
}

#[test]
fn piercing_bullets_hit_each_enemy_once() -> TestResult {
    let mut world = quiet(1)?;
    equip(&mut world, "dentures")?;
    let start = player(&world)?.position;
    for distance in [8.0, 11.0, 14.0] {
        add_enemy(&mut world, start + UP * distance);
    }
    for enemy in &mut world.enemies {
        enemy.health = 1.0e6;
    }
    world
        .balance
        .enemies
        .iter_mut()
        .for_each(|stats| stats.speed = 0.01);
    let mut shot = world.players.first().ok_or("no player")?.clone();
    shot.aim = UP;
    let town = world.town.clone();
    world.bullets = shot.shoot(&world.balance, 0, &town, &mut world.rng);
    let events = run(&mut world, Input::default(), 60);
    let hits = events
        .iter()
        .filter(|event| matches!(event, Event::Struck { .. }));
    assert_eq!(hits.count(), 2, "one hit and one pierced");
    Ok(())
}

#[test]
fn everyone_takes_one_upgrade_from_an_offer() -> TestResult {
    let mut world = quiet(2)?;
    let start = world.town.start();
    loot::drop_offer(&mut world, start, loot::Goods::Upgrades);
    let offer = world.offers.first().ok_or("no offer")?.clone();
    let items: Vec<Item> = offer.choices.iter().map(|choice| choice.item).collect();
    assert!(matches!(items.as_slice(), [a, b, c] if a != b && b != c && a != c));
    for (index, choice) in offer.choices.iter().enumerate().take(2) {
        // The first player walks over two of them, but only gets one.
        if let Some(player) = world.players.first_mut() {
            player.position = choice.position;
        }
        run(&mut world, Input::default(), 60);
        run(&mut world, USE, 1);
        assert_eq!(player(&world)?.upgrades.len(), 1, "after choice {index}");
    }
    assert_eq!(world.offers().len(), 1);
    if let (Some(player), Some(choice)) = (world.players.last_mut(), offer.choices.last()) {
        player.position = choice.position;
    }
    run(&mut world, Input::default(), 60);
    assert_eq!(world.offers().len(), 1, "nobody takes one by accident");
    world.step(&[USE, USE]);
    assert!(world.offers().is_empty());
    Ok(())
}

#[test]
fn holding_the_button_after_opening_takes_nothing() -> TestResult {
    let mut world = quiet(1)?;
    let gear = spot(&world, SpotKind::Gear)?;
    place(&mut world, gear);
    run(&mut world, USE, 300);
    assert_eq!(world.offers().len(), 1);
    assert_eq!(player(&world)?.upgrades, []);
    Ok(())
}

#[test]
fn pills_heal_only_the_wounded() -> TestResult {
    let mut world = quiet(1)?;
    let here = player(&world)?.position;
    world.pills.push(here);
    world.step(&[]);
    assert_eq!(world.pills().len(), 1);
    if let Some(player) = world.players.first_mut() {
        player.health = 10.0;
    }
    world.step(&[]);
    assert!(player(&world)?.health > 10.0);
    assert_eq!(world.pills(), []);
    Ok(())
}

#[test]
fn the_urn_returns_the_inheritance() -> TestResult {
    let mut world = quiet(1)?;
    equip(&mut world, "dentures")?;
    let grave = player(&world)?.position;
    if let Some(player) = world.players.first_mut() {
        player.health = 0.0;
    }
    run(&mut world, Input::default(), 200);
    assert!(player(&world)?.is_alive());
    assert_eq!(player(&world)?.upgrades, []);
    assert_eq!(player(&world)?.loadout.weapon.pierce, 0);
    assert!(world.urns().iter().any(|urn: &Urn| urn.owner == 0));
    place(&mut world, grave);
    world.step(&[]);
    assert_eq!(player(&world)?.loadout.weapon.pierce, 1);
    assert!(world.urns().is_empty());
    Ok(())
}

#[test]
fn the_run_is_lost_when_nobody_is_left_and_recruits_help() -> TestResult {
    let mut world = quiet(2)?;
    world.reserves = 0;
    if let Some(player) = world.players.first_mut() {
        player.health = 0.0;
    }
    world.step(&[]);
    assert_eq!(player(&world)?.life, Life::Out);
    assert_eq!(world.mission().outcome, None);
    crate::players::recruit(&mut world, 1);
    run(&mut world, Input::default(), 200);
    assert!(player(&world)?.is_alive());
    for player in &mut world.players {
        player.health = 0.0;
    }
    world.step(&[]);
    assert_eq!(world.mission().outcome, Some(Outcome::Lost));
    Ok(())
}

#[test]
fn letting_go_of_the_button_starts_over() -> TestResult {
    let mut world = quiet(1)?;
    let bomb = spot(&world, SpotKind::Target)?;
    place(&mut world, bomb);
    run(&mut world, USE, 60);
    let progress = |world: &World| {
        let mut spots = world.mission().spots.iter();
        spots
            .find(|spot| spot.kind == SpotKind::Target)
            .map(|spot| spot.progress)
    };
    assert!(progress(&world) > Some(0.1));
    run(&mut world, Input::default(), 1);
    assert!(progress(&world) < Some(0.1));
    assert!(!world.mission().is_alarmed());
    Ok(())
}

#[test]
fn a_whole_mission_with_bomb_and_bus() -> TestResult {
    let mut world = quiet(2)?;
    let (bomb, stop) = (
        spot(&world, SpotKind::Target)?,
        spot(&world, SpotKind::BusStop)?,
    );
    place(&mut world, bomb);
    run(&mut world, USE, 200);
    assert!(world.mission().is_alarmed());
    place(&mut world, stop);
    let saved = world.score().pension_saved;
    // The bomb goes off first, then the bus takes everyone along.
    let events = run(&mut world, Input::default(), 60 * 46);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::SiteExploded { .. }))
    );
    assert!(world.mission().is_done());
    assert!(world.score().pension_saved > saved);
    run(&mut world, USE, 60 * 46);
    let escaped = Outcome::Escaped { task_done: true };
    assert_eq!(world.mission().outcome, Some(escaped));
    let elapsed = world.elapsed();
    assert_eq!(run(&mut world, USE, 10), []);
    assert!(world.elapsed() <= elapsed, "nothing happens after the end");
    Ok(())
}

#[test]
fn leaving_early_works_and_a_missed_bus_can_be_called_again() -> TestResult {
    let mut world = quiet(1)?;
    let stop = spot(&world, SpotKind::BusStop)?;
    let away = stop + Vec2::new(0.0, 15.0);
    place(&mut world, stop);
    run(&mut world, USE, 100);
    assert!(matches!(world.mission().bus, Bus::Coming(_)));
    place(&mut world, away);
    let events = run(&mut world, Input::default(), 60 * 75);
    assert!(events.contains(&Event::BusArrived) && events.contains(&Event::BusLeft));
    assert_eq!(world.mission().bus, Bus::Away);
    place(&mut world, stop);
    run(&mut world, USE, 60 * 46);
    let escaped = Outcome::Escaped { task_done: false };
    assert_eq!(world.mission().outcome, Some(escaped));
    Ok(())
}

#[test]
fn the_bomb_does_not_care_who_stands_next_to_it() -> TestResult {
    let mut world = quiet(1)?;
    let bomb = spot(&world, SpotKind::Target)?;
    place(&mut world, bomb);
    for spot in &mut world.mission.spots {
        spot.stage = Stage::Fuse(0.01);
    }
    world.step(&[]);
    world.step(&[]);
    assert_eq!(world.score().deaths, 1);
    Ok(())
}

#[test]
fn enemies_come_from_the_front() -> TestResult {
    let mut world = world(1)?;
    world.enemies.clear();
    world.balance.director.spawn_arc_degrees = 90.0;
    let mut seen = 0;
    for _ in 0..1800 {
        world.step(&[Input {
            aim: UP,
            ..Input::default()
        }]);
        if let Some(player) = world.players.first_mut() {
            player.health = f32::MAX;
        }
        let here = player(&world)?.position;
        for enemy in world.enemies().iter().filter(|enemy| enemy.id >= seen) {
            assert!(enemy.position.y > here.y, "{:?}", enemy.position);
        }
        seen = world.next_id;
    }
    assert!(seen > 0);
    Ok(())
}

#[test]
fn the_next_pensioner_gets_some_room() -> TestResult {
    let mut world = quiet(1)?;
    world.balance.rules.respawn_distance = 0.1;
    let start = player(&world)?.position;
    if let Some(player) = world.players.first_mut() {
        player.life = Life::Waiting(0.05);
    }
    for step in 0..8_u8 {
        let side = Vec2::new(f32::from(step) - 4.0, 3.0);
        add_enemy(&mut world, start + side);
    }
    run(&mut world, Input::default(), 60);
    assert!(player(&world)?.is_alive());
    assert_eq!(world.enemies().len(), 0);
    Ok(())
}

#[test]
fn pensioners_arrive_where_they_were_announced() -> TestResult {
    let mut world = quiet(2)?;
    assert_eq!(world.landing_place(0), None);
    assert_eq!(world.landing_place(9), None);
    if let Some(player) = world.players.first_mut() {
        player.life = Life::Waiting(0.5);
    }
    let mut announced = None;
    while !player(&world)?.is_alive() {
        announced = world.landing_place(0);
        assert!(announced.is_some());
        world.step(&[]);
    }
    assert_eq!(announced, Some(player(&world)?.position));
    assert_eq!(world.landing_place(0), None);
    Ok(())
}

/// Shoots at a tough enemy and returns the events.
fn duel(world: &mut World, distance: f32, ticks: u32) -> Result<Vec<Event>, Box<dyn Error>> {
    let start = player(world)?.position;
    add_enemy(world, start + UP * distance);
    for enemy in &mut world.enemies {
        enemy.health = 1.0e6;
    }
    let fire = Input {
        aim: UP,
        fire: true,
        ..Input::default()
    };
    Ok(run(world, fire, ticks))
}

#[test]
fn every_weapon_hurts_and_rockets_explode() -> TestResult {
    for weapon in 0..Balance::builtin()?.weapons.len() {
        let mut world = quiet(1)?;
        let World {
            players, balance, ..
        } = &mut world;
        let explodes = balance.weapons.get(weapon).ok_or("no weapon")?.blast_radius > 0.0;
        players.first_mut().ok_or("no player")?.arm(balance, weapon);
        let events = duel(&mut world, 9.0, 120)?;
        assert!(world.enemies().iter().all(|enemy| enemy.health < 1.0e6));
        let blast = |event: &Event| matches!(event, Event::Splash { .. });
        assert_eq!(events.iter().any(blast), explodes);
    }
    Ok(())
}

#[test]
fn glue_and_fire_stick_and_gnomes_bump() -> TestResult {
    let mut world = quiet(1)?;
    equip(&mut world, "denture_cream")?;
    equip(&mut world, "rubbing_alcohol")?;
    duel(&mut world, 9.0, 60)?;
    let enemy = world.enemies.first().ok_or("no enemy")?.clone();
    assert!(enemy.is_burning() && enemy.slowed.0 > 0.0);
    world.bullets.clear();
    world.step(&[]);
    assert!(world.enemies.iter().all(|now| now.health < enemy.health));

    let mut world = quiet(1)?;
    equip(&mut world, "garden_gnome")?;
    assert_eq!(crate::gnome_places(&world, 0).len(), 1);
    let start = player(&world)?.position;
    add_enemy(&mut world, start + UP * 3.0);
    let events = run(&mut world, Input::default(), 240);
    let died = |event: &Event| matches!(event, Event::EnemyDied { .. });
    assert!(events.iter().any(died));
    Ok(())
}
