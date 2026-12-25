use std::error::Error;

use crate::tests::{TestResult, UP, add_kind, hold_fire, player, quiet, run, tile_with};
use crate::{Act, Armed, Delivery, Enemy, Event, Input, Vec2, World};

const STILL: Input = Input {
    movement: Vec2::ZERO,
    aim: Vec2::ZERO,
    dash: false,
    interact: false,
    gadget: false,
    pick: None,
    reroll: false,
};
const FIRE: Input = Input {
    movement: Vec2::ZERO,
    aim: UP,
    dash: false,
    interact: false,
    gadget: false,
    pick: None,
    reroll: false,
};
const RIGHT: Input = Input {
    movement: Vec2::new(1.0, 0.0),
    aim: UP,
    dash: false,
    interact: false,
    gadget: false,
    pick: None,
    reroll: false,
};

fn enemy(world: &World) -> Result<&Enemy, Box<dyn Error>> {
    Ok(world.enemies.first().ok_or("no enemy")?)
}

/// A quiet world with one enemy this far ahead of the only pensioner.
fn duel(kind: &str, distance: f32) -> Result<World, Box<dyn Error>> {
    let mut world = quiet(1)?;
    let start = player(&world)?.position;
    add_kind(&mut world, kind, start + UP * distance);
    hold_fire(&mut world);
    world.level.needed = u32::MAX;
    Ok(world)
}

/// Everybody may shoot after all.
fn open_fire(world: &mut World) {
    let players = world.players.iter_mut();
    for gun in players.flat_map(|player| &mut player.guns) {
        gun.wait = 0.0;
    }
}

fn promote(world: &mut World, id: &str) -> TestResult {
    let list = &world.balance.elites.list;
    let index = list.iter().position(|elite| elite.id == id);
    let index = index.ok_or("no such elite")?;
    let elite = list.get(index).ok_or("no such elite")?.clone();
    for enemy in &mut world.enemies {
        enemy.promote(index, &elite);
    }
    Ok(())
}

#[test]
fn a_charge_is_announced_and_can_be_dodged() -> TestResult {
    let hurt = Event::PlayerHurt { player: 0 };
    let mut world = duel("dog", 6.0)?;
    let events = run(&mut world, STILL, 20);
    assert!(events.iter().any(|e| matches!(e, Event::WindUp { .. })));
    assert!(!events.contains(&hurt), "nobody is hurt without a warning");
    let warnings = world.warnings();
    let warning = warnings.first().ok_or("no warning")?;
    let here = player(&world)?.position;
    assert!(warning.closest(here).distance(here) < warning.radius);
    assert!(run(&mut world, STILL, 60).contains(&hurt));

    let mut world = duel("dog", 6.0)?;
    let events = run(&mut world, RIGHT, 70);
    assert!(events.iter().any(|e| matches!(e, Event::WindUp { .. })));
    assert!(!events.contains(&hurt), "a step aside is enough");
    Ok(())
}

#[test]
fn a_car_that_hits_a_wall_is_helpless() -> TestResult {
    let mut world = quiet(1)?;
    let house = tile_with(&world, "house")?;
    for player in &mut world.players {
        player.position = house - UP * 20.0;
    }
    hold_fire(&mut world);
    add_kind(&mut world, "suv", house - UP * 12.0);
    let stats = world.balance.enemies.iter().find(|stats| stats.id == "suv");
    let stats = stats.ok_or("no car")?.clone();
    for enemy in &mut world.enemies {
        enemy.act = Act::Rush {
            left: 1.0,
            direction: UP,
            struck: false,
        };
    }
    let events = run(&mut world, STILL, 50);
    assert!(events.iter().any(|e| matches!(e, Event::Crashed { .. })));
    let dazed = enemy(&world)?;
    assert!(dazed.is_dazed());
    assert!(dazed.exposure(&stats, UP * -1.0) > 1.0);
    run(&mut world, STILL, 60 * 4);
    assert!(!enemy(&world)?.is_dazed());
    Ok(())
}

#[test]
fn armor_stops_shots_from_the_front_only() -> TestResult {
    let left = |facing: Vec2| -> Result<f32, Box<dyn Error>> {
        let mut world = duel("salesman", 9.0)?;
        for stats in &mut world.balance.enemies {
            stats.turn_degrees = f32::MIN_POSITIVE;
            stats.speed = f32::MIN_POSITIVE;
        }
        for enemy in &mut world.enemies {
            enemy.facing = facing;
            enemy.health = 1.0e4;
        }
        open_fire(&mut world);
        let events = run(&mut world, FIRE, 60);
        let stopped = events.iter().any(|e| matches!(e, Event::ArmorHit { .. }));
        assert_eq!(stopped, facing.y < 0.0);
        Ok(1.0e4 - enemy(&world)?.health)
    };
    let (front, back) = (left(UP * -1.0)?, left(UP)?);
    assert!(front > 0.0 && back > front * 5.0, "{front} and {back}");
    Ok(())
}

#[test]
fn armored_enemies_turn_slowly() -> TestResult {
    let mut world = duel("salesman", 5.0)?;
    for enemy in &mut world.enemies {
        enemy.facing = UP;
    }
    run(&mut world, STILL, 30);
    assert!(enemy(&world)?.facing.y > 0.0, "still looks away");
    run(&mut world, STILL, 60 * 4);
    assert!(enemy(&world)?.facing.y < 0.0);
    Ok(())
}

/// Lets a courier send one parcel and removes the courier.
fn delivered() -> Result<World, Box<dyn Error>> {
    let mut world = duel("courier", 10.0)?;
    for _ in 0..200 {
        world.step(&[STILL]);
        if !world.parcels().is_empty() {
            break;
        }
    }
    world.enemies.clear();
    let away = player(&world)?.position - UP * 12.0;
    for player in &mut world.players {
        player.position = away;
    }
    run(&mut world, STILL, 90);
    let parcel = world.parcels().first().ok_or("no parcel")?;
    assert!(matches!(parcel.stage, Delivery::Waiting(_)));
    Ok(world)
}

#[test]
fn parcels_wait_beep_and_explode() -> TestResult {
    let mut world = delivered()?;
    let place = world.parcels().first().ok_or("no parcel")?.position;
    for player in &mut world.players {
        player.position = place;
    }
    let events = run(&mut world, STILL, 5);
    assert!(events.contains(&Event::ParcelBeeped { position: place }));
    assert!(!events.contains(&Event::PlayerHurt { player: 0 }));
    assert_eq!(world.warnings().len(), 1);
    let events = run(&mut world, STILL, 60);
    assert!(events.contains(&Event::PlayerHurt { player: 0 }));
    assert!(world.parcels().is_empty());
    Ok(())
}

#[test]
fn a_shot_returns_the_parcel_to_its_sender() -> TestResult {
    let mut world = delivered()?;
    let place = world.parcels().first().ok_or("no parcel")?.position;
    add_kind(&mut world, "scammer", place + Vec2::new(1.5, 0.0));
    open_fire(&mut world);
    let events = run(&mut world, FIRE, 90);
    assert!(world.parcels().is_empty());
    assert!(!events.contains(&Event::ParcelBeeped { position: place }));
    assert_eq!(world.score().kills, 1);
    Ok(())
}

#[test]
fn music_hurries_and_care_heals_the_others() -> TestResult {
    let mut world = duel("boombox", 12.0)?;
    let start = player(&world)?.position;
    add_kind(&mut world, "receptionist", start + UP * 13.0);
    add_kind(&mut world, "scammer", start + UP * 12.5);
    for enemy in &mut world.enemies {
        enemy.health = 10.0;
    }
    run(&mut world, STILL, 30);
    let [music, care, patient] = world.enemies.as_slice() else {
        return Err("someone is missing".into());
    };
    assert!(patient.hurry > 1.0 && patient.health > 10.0 && patient.healing);
    assert!(music.hurry <= 1.0 && music.health > 10.0);
    assert!(care.hurry > 1.0 && care.health <= 10.0);
    Ok(())
}

#[test]
fn what_flies_takes_the_direct_way() -> TestResult {
    let mut world = quiet(1)?;
    let target = tile_with(&world, "callcenter")?;
    for player in &mut world.players {
        player.position = target - UP * 7.0;
    }
    for kind in ["city_pigeon", "scooter"] {
        add_kind(&mut world, kind, target + UP * 9.0);
    }
    let mut over = [false; 2];
    for _ in 0..240 {
        world.step(&[STILL]);
        for (enemy, over) in world.enemies.iter().zip(&mut over) {
            *over |= world.town.is_blocked(enemy.position, 0.1);
        }
    }
    assert_eq!(over, [true, false]);
    Ok(())
}

#[test]
fn elites_are_tougher_and_leave_a_bag() -> TestResult {
    let mut world = duel("scooter", 12.0)?;
    let plain = enemy(&world)?.clone();
    promote(&mut world, "private_patient")?;
    let elite = enemy(&world)?.clone();
    assert!(elite.health > plain.health * 2.0 && elite.size > 1.0);
    let place = elite.position;
    for enemy in &mut world.enemies {
        enemy.health = 0.0;
    }
    world.step(&[STILL]);
    assert_eq!(world.bags().len(), 1);
    for player in &mut world.players {
        player.position = place;
    }
    world.step(&[STILL]);
    assert_eq!(world.bags(), []);
    assert_eq!(world.score().bottles, world.balance.elites.bottles);
    Ok(())
}

#[test]
fn elites_leave_heirs_or_a_warning() -> TestResult {
    let die = |id: &str| -> Result<World, Box<dyn Error>> {
        let mut world = duel("scammer", 12.0)?;
        promote(&mut world, id)?;
        for enemy in &mut world.enemies {
            enemy.health = 0.0;
        }
        world.step(&[STILL]);
        Ok(world)
    };
    let world = die("heirs")?;
    assert_eq!(world.enemies.len(), 4);
    assert!(world.enemies.iter().all(|heir| heir.elite.is_none()));

    let mut world = die("swollen_battery")?;
    let warning = *world.warnings().first().ok_or("no warning")?;
    for player in &mut world.players {
        player.position = warning.from;
    }
    assert!(!run(&mut world, STILL, 30).contains(&Event::PlayerHurt { player: 0 }));
    assert!(run(&mut world, STILL, 60).contains(&Event::PlayerHurt { player: 0 }));
    Ok(())
}

/// The only pensioner throws this gadget to the front, and it lands.
fn throw(world: &mut World, id: &str) -> TestResult {
    let gadget = world.balance.gadgets.iter().position(|item| item.id == id);
    let player = world.players.first_mut().ok_or("no player")?;
    player.arms.gadget = gadget.ok_or("no such gadget")?;
    player.arms.stock = 1;
    let input = Input {
        gadget: true,
        ..FIRE
    };
    run(world, input, 1);
    Ok(())
}

#[test]
fn folding_chairs_stop_a_charge() -> TestResult {
    let mut world = duel("dog", 6.0)?;
    let start = player(&world)?.position;
    throw(&mut world, "folding_chairs")?;
    let ticks = run(&mut world, STILL, 90);
    let hurt = Event::PlayerHurt { player: 0 };
    assert!(ticks.iter().any(|e| matches!(e, Event::Crashed { .. })));
    assert!(!ticks.contains(&hurt), "it never gets past the chairs");
    assert!(enemy(&world)?.position.distance(start) > 2.0);
    Ok(())
}

#[test]
fn pigeons_fly_over_folding_chairs_and_puddles() -> TestResult {
    let hurt = Event::PlayerHurt { player: 0 };
    let mut world = duel("city_pigeon", 8.0)?;
    throw(&mut world, "folding_chairs")?;
    assert!(run(&mut world, STILL, 180).contains(&hurt));

    for (kind, is_hurt) in [("scooter", true), ("city_pigeon", false)] {
        let mut world = duel(kind, 12.0)?;
        let place = enemy(&world)?.position;
        let force = crate::targets::Force {
            owner: 0,
            weapon: None,
            critical: false,
            damage: 5.0,
            knockback: 0.0,
            glue: 1.0,
            burn: 0.0,
            stun: 0.0,
            mean: 1.0,
        };
        crate::Puddle::new(place, 4.0, force)
            .lasting(1.0)
            .pour(&mut world);
        run(&mut world, STILL, 5);
        let enemy = enemy(&world)?;
        assert_eq!(enemy.health < enemy.full_health, is_hurt, "{kind}");
    }
    Ok(())
}

#[test]
fn a_stun_ends_an_attack_and_pills_are_more_interesting() -> TestResult {
    let mut world = duel("dog", 6.0)?;
    let events = run(&mut world, STILL, 20);
    assert!(events.iter().any(|e| matches!(e, Event::WindUp { .. })));
    for enemy in &mut world.enemies {
        enemy.stun(1.0);
    }
    assert_eq!(world.warnings().len(), 0);
    let hurt = Event::PlayerHurt { player: 0 };
    assert!(!run(&mut world, STILL, 50).contains(&hurt));

    let mut world = duel("dog", 6.0)?;
    throw(&mut world, "pill_dispenser")?;
    let events = run(&mut world, STILL, 200);
    assert!(!events.contains(&hurt), "it eats");
    Ok(())
}

#[test]
fn armor_stops_a_stick_and_large_elites_are_easier_to_hit() -> TestResult {
    let mut world = duel("mower", 2.5)?;
    let stick = world
        .balance
        .weapons
        .iter()
        .position(|weapon| weapon.id == "walking_stick")
        .ok_or("no stick")?;
    let World {
        players, balance, ..
    } = &mut world;
    let player = players.first_mut().ok_or("no player")?;
    let armed = Armed {
        weapon: stick,
        level: 1,
        evolved: false,
    };
    player.arm(balance, &[armed]);
    for enemy in &mut world.enemies {
        enemy.facing = UP * -1.0;
    }
    open_fire(&mut world);
    let events = run(&mut world, FIRE, 60);
    assert!(events.iter().any(|e| matches!(e, Event::ArmorHit { .. })));

    let mut world = duel("scooter", 5.0)?;
    let reach = |world: &mut World| {
        let place = world.enemies.first().map_or(Vec2::ZERO, |e| e.position);
        let targets = crate::targets::Targets {
            balance: &world.balance,
            enemies: &mut world.enemies,
            herd: std::cell::OnceCell::new(),
        };
        let beside = place
            + Vec2::new(
                targets.balance.enemies.first().map_or(0.0, |e| e.radius),
                0.0,
            );
        targets.within(beside, 0.1).len() + targets.within(beside + Vec2::new(0.2, 0.0), 0.1).len()
    };
    let before = reach(&mut world);
    promote(&mut world, "heirs")?;
    assert!(reach(&mut world) > before);
    Ok(())
}
