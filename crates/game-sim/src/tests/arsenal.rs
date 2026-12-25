//! The building blocks of the weapons, the gadgets, and the upgrades that change how a run plays.

use game_data::{Rarity, Upgrade, Weapon};

use super::*;
use crate::{Puddle, loadout::Loadout, targets::Force};

const FIRE: Input = Input {
    movement: Vec2::ZERO,
    aim: UP,
    fire: true,
    dash: false,
    interact: false,
    gadget: false,
    pick: None,
    reroll: false,
};
const THROW: Input = Input {
    fire: false,
    gadget: true,
    pick: None,
    reroll: false,
    ..FIRE
};
const TOUGH: f32 = 1.0e6;

/// A quiet world in which the only player holds this weapon, and enemies hardly move.
fn armed(id: &str) -> Result<World, Box<dyn Error>> {
    let mut world = quiet(1)?;
    let weapon = world.balance.weapons.iter().position(|item| item.id == id);
    let World {
        players, balance, ..
    } = &mut world;
    let player = players.first_mut().ok_or("no player")?;
    player.arm(balance, weapon.ok_or("no such weapon")?);
    for enemy in &mut balance.enemies {
        enemy.speed = 0.01;
        enemy.blast_percent = 0;
    }
    Ok(world)
}

fn carrying(id: &str) -> Result<World, Box<dyn Error>> {
    let mut world = armed("minigun")?;
    let gadget = world.balance.gadgets.iter().position(|item| item.id == id);
    let player = world.players.first_mut().ok_or("no player")?;
    player.arms.pocket(gadget.ok_or("no such gadget")?);
    Ok(world)
}

/// Puts tough enemies at these places relative to the player.
fn crowd(world: &mut World, places: &[(f32, f32)]) -> TestResult {
    let start = player(world)?.position;
    for (x, y) in places {
        add_enemy(world, start + Vec2::new(*x, *y));
    }
    for enemy in &mut world.enemies {
        enemy.health = TOUGH;
    }
    Ok(())
}

fn hurt(world: &World) -> Vec<bool> {
    world
        .enemies
        .iter()
        .map(|enemy| enemy.health < TOUGH)
        .collect()
}

/// Fires a single shot and lets it fly.
fn single_shot(world: &mut World, ticks: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..120 {
        events.extend(run(world, FIRE, 1));
        if events
            .iter()
            .any(|event| matches!(event, Event::Shot { .. }))
        {
            break;
        }
    }
    events.extend(run(world, Input::default(), ticks));
    events
}

fn count(events: &[Event], wanted: fn(&Event) -> bool) -> usize {
    events.iter().filter(|event| wanted(event)).count()
}

#[test]
fn a_swing_hits_everyone_in_front_and_nobody_behind() -> TestResult {
    let mut world = armed("walking_stick")?;
    crowd(
        &mut world,
        &[(0.0, 2.5), (2.0, 1.5), (-2.0, 1.5), (0.0, -2.5), (0.0, 9.0)],
    )?;
    single_shot(&mut world, 0);
    assert_eq!(hurt(&world), [true, true, true, false, false]);
    assert!(world.bullets().is_empty());
    Ok(())
}

#[test]
fn a_swing_returns_phones_to_the_sender() -> TestResult {
    let mut world = armed("walking_stick")?;
    let start = player(&world)?.position;
    add_kind(&mut world, "scammer", start + UP * 11.0);
    let mut events = Vec::new();
    for _ in 0..600 {
        let coming = world
            .throws()
            .iter()
            .any(|throw| throw.position.distance(start) < 3.5);
        let input = Input {
            fire: coming,
            ..FIRE
        };
        events.extend(run(&mut world, input, 1));
    }
    assert!(count(&events, |event| matches!(event, Event::Batted { .. })) > 0);
    assert!(world.score().kills > 0, "the phone comes back harder");
    Ok(())
}

#[test]
fn teeth_bounce_from_enemy_to_enemy() -> TestResult {
    let mut world = armed("teeth")?;
    crowd(
        &mut world,
        &[(0.0, 6.0), (3.0, 8.0), (0.0, 9.5), (-3.0, 8.0)],
    )?;
    single_shot(&mut world, 120);
    assert_eq!(hurt(&world), [true; 4]);
    Ok(())
}

#[test]
fn budgies_find_enemies_to_the_side() -> TestResult {
    let mut world = armed("budgies")?;
    crowd(&mut world, &[(7.0, 5.0)])?;
    single_shot(&mut world, 120);
    assert_eq!(hurt(&world), [true]);
    Ok(())
}

#[test]
fn the_remote_control_switches_off_a_whole_group() -> TestResult {
    let mut world = armed("remote")?;
    crowd(&mut world, &[(0.0, 6.0), (4.0, 7.0), (8.0, 7.0)])?;
    let events = single_shot(&mut world, 10);
    assert_eq!(
        count(&events, |event| matches!(event, Event::Zapped { .. })),
        2
    );
    assert_eq!(hurt(&world), [true; 3]);
    assert!(world.enemies.iter().all(Enemy::is_stunned));
    Ok(())
}

#[test]
fn needles_carry_enemies_along_and_pin_them() -> TestResult {
    let mut world = armed("needles")?;
    crowd(&mut world, &[(0.0, 5.0), (0.0, 7.0)])?;
    let start = player(&world)?.position;
    let events = single_shot(&mut world, 60);
    assert_eq!(
        count(&events, |event| matches!(event, Event::Stuck { .. })),
        1
    );
    for enemy in &world.enemies {
        assert!(enemy.is_stunned());
        assert!(enemy.position.y > start.y + 9.0, "{:?}", enemy.position);
    }
    Ok(())
}

#[test]
fn soup_stays_hot_on_the_ground() -> TestResult {
    let mut world = armed("soup")?;
    crowd(&mut world, &[(0.0, 8.0)])?;
    single_shot(&mut world, 40);
    assert_eq!(world.puddles().len(), 1);
    let before = world.enemies.first().ok_or("no enemy")?.health;
    run(&mut world, Input::default(), 60);
    let after = world.enemies.first().ok_or("no enemy")?.health;
    assert!(after < before - 10.0, "{before} {after}");
    run(&mut world, Input::default(), 60 * 6);
    assert!(world.puddles().is_empty());
    Ok(())
}

#[test]
fn tablets_wait_for_someone_to_step_on_them() -> TestResult {
    let mut world = armed("mines")?;
    single_shot(&mut world, 60);
    assert!(!world.bullets().is_empty());
    assert!(world.bullets().iter().all(|mine| mine.resting.is_some()));
    let mine = world.bullets().first().ok_or("no mine")?.position;
    add_enemy(&mut world, mine);
    let events = run(&mut world, Input::default(), 2);
    let splash = |event: &Event| matches!(event, Event::Splash { .. });
    assert!(count(&events, splash) > 0);
    assert!(world.enemies().is_empty());
    Ok(())
}

#[test]
fn the_slipper_comes_back_and_hits_again() -> TestResult {
    let mut world = armed("slipper")?;
    crowd(&mut world, &[(0.0, 6.0)])?;
    let events = single_shot(&mut world, 120);
    assert_eq!(
        count(&events, |event| matches!(event, Event::Struck { .. })),
        2
    );
    assert_eq!(
        count(&events, |event| matches!(event, Event::Caught { .. })),
        1
    );
    assert!(world.bullets().is_empty());
    Ok(())
}

#[test]
fn charging_makes_a_shot_stronger() -> TestResult {
    let damage = |hold: u32| -> Result<f32, Box<dyn Error>> {
        let mut world = armed("stairlift")?;
        crowd(&mut world, &[(0.0, 8.0)])?;
        run(&mut world, FIRE, hold);
        run(
            &mut world,
            Input {
                fire: false,
                ..FIRE
            },
            20,
        );
        Ok(TOUGH - world.enemies.first().ok_or("no enemy")?.health)
    };
    let (weak, strong) = (damage(5)?, damage(80)?);
    assert!(weak > 0.0);
    assert!(strong > weak * 2.0, "{weak} {strong}");
    Ok(())
}

#[test]
fn the_stairlift_takes_the_way_through_the_house() -> TestResult {
    for (id, reaches) in [("stairlift", true), ("needles", false)] {
        let mut world = armed(id)?;
        let shed = tile_with(&world, "garden_shed")?;
        place(&mut world, shed - UP * 7.0);
        crowd(&mut world, &[(0.0, 14.0)])?;
        single_shot(&mut world, 60);
        assert_eq!(hurt(&world), [reaches], "{id}");
    }
    Ok(())
}

#[test]
fn every_gadget_does_something_and_needs_a_break() -> TestResult {
    let ids: Vec<String> = Balance::builtin()?
        .gadgets
        .into_iter()
        .map(|gadget| gadget.id)
        .collect();
    for id in ids {
        let mut world = carrying(&id)?;
        let events = run(&mut world, THROW, 240);
        let used = |event: &Event| matches!(event, Event::GadgetUsed { .. });
        assert_eq!(
            count(&events, used),
            1,
            "{id}: one until the pockets are full"
        );
        assert_eq!(player(&world)?.arms.stock, 0);
        run(&mut world, Input::default(), 60 * 30);
        assert_eq!(player(&world)?.arms.stock, 1, "{id}");
        assert!(
            world.props().is_empty() && world.vehicles().is_empty(),
            "{id}"
        );
    }
    Ok(())
}

#[test]
fn the_handbag_and_the_ambulance_hurt() -> TestResult {
    for id in ["handbag", "emergency_button"] {
        let mut world = carrying(id)?;
        crowd(&mut world, &[(0.0, 9.0)])?;
        run(&mut world, THROW, 180);
        assert_eq!(hurt(&world), [true], "{id}");
    }
    Ok(())
}

#[test]
fn pills_attract_enemies() -> TestResult {
    let mut world = carrying("pill_dispenser")?;
    world
        .balance
        .enemies
        .iter_mut()
        .for_each(|enemy| enemy.speed = 5.0);
    crowd(&mut world, &[(6.0, 12.0)])?;
    let trap = player(&world)?.position + UP * 9.0;
    run(&mut world, THROW, 150);
    let enemy = world.enemies.first().ok_or("no enemy")?;
    assert!(enemy.position.distance(trap) < 2.0, "{:?}", enemy.position);
    Ok(())
}

#[test]
fn nobody_gets_past_the_folding_chairs() -> TestResult {
    let mut world = carrying("folding_chairs")?;
    world
        .balance
        .enemies
        .iter_mut()
        .for_each(|enemy| enemy.speed = 6.0);
    crowd(&mut world, &[(0.0, 10.0)])?;
    let events = run(&mut world, THROW, 240);
    assert_eq!(
        count(&events, |event| matches!(event, Event::PlayerHurt { .. })),
        0
    );
    Ok(())
}

#[test]
fn the_cuckoo_clock_stops_everyone_and_liqueur_heals() -> TestResult {
    let mut world = carrying("cuckoo_clock")?;
    crowd(&mut world, &[(3.0, 5.0), (-4.0, 7.0)])?;
    run(&mut world, THROW, 80);
    assert!(world.enemies.iter().all(Enemy::is_stunned));

    let mut world = carrying("egg_liqueur")?;
    world.players.first_mut().ok_or("no player")?.health = 20.0;
    run(&mut world, THROW, 80);
    assert!(player(&world)?.health > 50.0);
    Ok(())
}

#[test]
fn the_heirs_keep_the_gadget() -> TestResult {
    let mut world = carrying("cuckoo_clock")?;
    let gadget = player(&world)?.arms.gadget;
    assert_ne!(gadget, 0);
    world.players.first_mut().ok_or("no player")?.health = 0.0;
    run(&mut world, Input::default(), 200);
    assert_eq!(player(&world)?.arms.gadget, gadget);
    let team = world.team();
    assert_eq!(
        team.members.first().map(|member| member.gadget),
        Some(gadget)
    );
    Ok(())
}

#[test]
fn mothballs_bounce_and_the_inheritance_splits() -> TestResult {
    for id in ["mothballs", "inheritance"] {
        let mut world = armed("minigun")?;
        equip(&mut world, id)?;
        crowd(&mut world, &[(0.0, 5.0), (2.4, 9.5), (-2.4, 9.5)])?;
        single_shot(&mut world, 60);
        let hits = hurt(&world).into_iter().filter(|hit| *hit).count();
        assert!(hits > 1, "{id}: {hits}");
    }
    Ok(())
}

#[test]
fn the_mirror_shoots_backwards() -> TestResult {
    for weapon in ["minigun", "walking_stick"] {
        let mut world = armed(weapon)?;
        equip(&mut world, "rear_mirror")?;
        crowd(&mut world, &[(0.0, -3.0)])?;
        single_shot(&mut world, 30);
        assert_eq!(hurt(&world), [true], "{weapon}");
    }
    Ok(())
}

#[test]
fn bingo_doubles_the_fire_rate_for_a_while() -> TestResult {
    let mut world = armed("minigun")?;
    equip(&mut world, "bingo")?;
    run(&mut world, FIRE, 60);
    let shots = |world: &mut World| {
        let events = run(world, FIRE, 60);
        count(&events, |event| matches!(event, Event::Shot { .. }))
    };
    let before = shots(&mut world);
    let start = player(&world)?.position;
    for _ in 0..35 {
        add_enemy(&mut world, start + UP * 20.0);
    }
    for enemy in &mut world.enemies {
        enemy.hurt(TOUGH, Some(0));
    }
    let events = run(&mut world, FIRE, 1);
    assert!(events.contains(&Event::Frenzy { player: 0 }));
    let wild = shots(&mut world);
    assert!(wild.abs_diff(before * 2) <= 2, "{before} {wild}");
    run(&mut world, FIRE, 60 * 6);
    assert!(shots(&mut world).abs_diff(before) <= 1);
    Ok(())
}

#[test]
fn a_clerical_error_happens_once() -> TestResult {
    let mut world = armed("minigun")?;
    equip(&mut world, "clerical_error")?;
    for refuses in [true, false] {
        world.players.first_mut().ok_or("no player")?.health = -5.0;
        let events = run(&mut world, Input::default(), 1);
        assert_eq!(player(&world)?.is_alive(), refuses);
        assert_eq!(events.contains(&Event::Refused { player: 0 }), refuses);
    }
    Ok(())
}

#[test]
fn whoever_fights_on_after_death_cannot_refuse_it_anymore() -> TestResult {
    let mut world = armed("minigun")?;
    let player = world.players.first_mut().ok_or("no player")?;
    player.loadout.habit.stubborn_seconds = 1.0;
    player.health = 0.0;
    let events = run(&mut world, Input::default(), 1);
    assert!(events.contains(&Event::LastStand { player: 0 }));
    let player = world.players.first_mut().ok_or("no player")?;
    player.loadout.tricks.lives = 1;
    run(&mut world, Input::default(), 80);
    assert_eq!(world.score().deaths, 1);
    Ok(())
}

#[test]
fn gadgets_get_the_credit_for_their_kills() -> TestResult {
    for (id, kills) in [("handbag", (0, 1)), ("minigun", (1, 0))] {
        let mut world = carrying("handbag")?;
        let ahead = if id == "handbag" { 9.0 } else { 5.0 };
        crowd(&mut world, &[(0.0, ahead)])?;
        for enemy in &mut world.enemies {
            enemy.health = 1.0;
        }
        run(&mut world, if id == "handbag" { THROW } else { FIRE }, 60);
        let tally = &player(&world)?.tally;
        let sum = |kills: &std::collections::BTreeMap<(usize, usize), u32>| -> u32 {
            kills.values().sum()
        };
        assert_eq!((sum(&tally.kills), sum(&tally.gadget_kills)), kills, "{id}");
        assert_eq!(tally.all_kills(), 1);
    }
    Ok(())
}

#[test]
fn thin_nerves_explode_and_coffee_burns() -> TestResult {
    let mut world = armed("minigun")?;
    equip(&mut world, "thin_nerves")?;
    crowd(&mut world, &[(0.0, 0.9)])?;
    let events = run(&mut world, Input::default(), 30);
    assert_eq!(
        count(&events, |event| matches!(event, Event::Blast { .. })),
        1
    );

    let mut world = armed("minigun")?;
    equip(&mut world, "full_pot")?;
    let dash = Input {
        movement: UP,
        dash: true,
        ..Input::default()
    };
    run(&mut world, dash, 15);
    assert!(world.puddles().len() > 1);
    Ok(())
}

#[test]
fn fire_spreads_and_the_crematorium_blows_up() -> TestResult {
    let mut world = armed("minigun")?;
    equip(&mut world, "firelighter")?;
    equip(&mut world, "crematorium")?;
    for upgrade in &mut world.balance.upgrades.list {
        upgrade.fire_spread_percent = upgrade.fire_spread_percent.min(1) * 100;
        upgrade.kill_blast_percent = upgrade.kill_blast_percent.min(1) * 100;
    }
    equip(&mut world, "firelighter")?;
    crowd(&mut world, &[(0.0, 8.0), (2.0, 8.0)])?;
    if let Some(enemy) = world.enemies.first_mut() {
        enemy.ignite(3.0, 10.0);
        enemy.hurt(TOUGH, Some(0));
    }
    let events = run(&mut world, Input::default(), 1);
    assert_eq!(
        count(&events, |event| matches!(event, Event::FireSpread { .. })),
        1
    );
    assert_eq!(
        count(&events, |event| matches!(event, Event::Blast { .. })),
        1
    );
    assert!(world.enemies.iter().all(Enemy::is_burning));
    Ok(())
}

#[test]
fn a_puddle_on_the_same_spot_refills_the_old_one() -> TestResult {
    let mut world = armed("minigun")?;
    let force = Force {
        owner: 0,
        damage: 10.0,
        knockback: 0.0,
        glue: 1.0,
        burn: 0.0,
        stun: 0.0,
        mean: 1.0,
    };
    for shift in [0.0, 0.3, 5.0] {
        let place = Vec2::new(shift, 0.0);
        Puddle::new(place, 2.0, force).lasting(3.0).pour(&mut world);
    }
    assert_eq!(world.puddles().len(), 2);
    Ok(())
}

/// Every upgrade must change something for every weapon, or finding it would be a letdown.
#[test]
fn every_upgrade_changes_every_weapon_or_the_pensioner() -> TestResult {
    let balance = Balance::builtin()?;
    let build = |weapon: &Weapon, found: &[&Upgrade]| Loadout::new(&balance, weapon, found);
    for weapon in &balance.weapons {
        for upgrade in &balance.upgrades.list {
            let (plain, better) = (build(weapon, &[]), build(weapon, &[upgrade]));
            assert_ne!(plain, better, "{} with {}", weapon.id, upgrade.id);
        }
    }
    Ok(())
}

#[test]
fn rare_upgrades_are_rare() -> TestResult {
    let mut world = quiet(1)?;
    let mut found = [0_u32; 3];
    for _ in 0..600 {
        world.offers.clear();
        loot::drop_offer(&mut world, Vec2::ZERO, loot::Goods::Upgrades);
        for choice in world.offers.iter().flat_map(|offer| &offer.choices) {
            let Item::Upgrade(index) = choice.item else {
                return Err("not an upgrade".into());
            };
            let upgrade = world.balance.upgrades.list.get(index);
            let slot = match upgrade.ok_or("no such upgrade")?.rarity {
                Rarity::Common => &mut found[0],
                Rarity::Rare => &mut found[1],
                Rarity::Legendary => &mut found[2],
            };
            *slot += 1;
        }
    }
    let [common, rare, legendary] = found;
    assert_eq!(common + rare + legendary, 1800);
    assert!(
        common > rare && rare > legendary * 2 && legendary > 60,
        "{found:?}"
    );
    Ok(())
}
