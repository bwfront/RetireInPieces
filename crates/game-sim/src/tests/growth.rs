//! Weapons that fire on their own, pension points, team levels, and the cards.

use game_data::Rarity;

use super::*;
use crate::{Card, Draft, points};

/// Any card, as soon as one can be picked.
const PICK: Input = Input {
    pick: Some(0),
    ..USE
};

/// A quiet world for one player with these weapons.
fn armory(armed: &[(&str, u8, bool)]) -> Result<World, Box<dyn Error>> {
    let mut world = quiet(1)?;
    let mut own = Vec::new();
    for (id, level, evolved) in armed {
        let weapon = world.balance.weapons.iter().position(|item| item.id == *id);
        own.push(Armed {
            weapon: weapon.ok_or("no such weapon")?,
            level: *level,
            evolved: *evolved,
        });
    }
    let World {
        players, balance, ..
    } = &mut world;
    for player in players {
        player.arm(balance, &own);
    }
    Ok(world)
}

/// Gives the team enough points for this many levels.
fn level_up(world: &mut World, levels: u32) {
    for _ in 0..levels {
        world.earned += 1.0e6;
        world.level.needed = 1_000_000;
        points::step(world, 0.0);
    }
}

fn draft(world: &World) -> Result<&Draft, Box<dyn Error>> {
    Ok(world.draft().ok_or("no draft")?)
}

fn hand(world: &World) -> Result<Vec<Card>, Box<dyn Error>> {
    Ok(draft(world)?.hands.first().ok_or("no hand")?.cards.clone())
}

#[test]
fn five_weapons_fire_at_once_while_walking_at_full_speed() -> TestResult {
    let ids = ["minigun", "teeth", "walking_stick", "budgies", "mines"];
    let mut world = armory(&ids.map(|id| (id, 1, false)))?;
    let mut fired = std::collections::BTreeSet::new();
    let walk = Input {
        movement: UP,
        ..Input::default()
    };
    let mut fastest = 0.0_f32;
    for _ in 0..180 {
        let here = player(&world)?.position;
        world.enemies.clear();
        add_enemy(&mut world, here + Vec2::new(2.4, 0.0));
        for event in run(&mut world, walk, 1) {
            if let Event::Shot { weapon, .. } = event {
                fired.insert(weapon);
            }
        }
        fastest = fastest.max(player(&world)?.velocity.length());
    }
    assert_eq!(fired.len(), 5);
    assert!((fastest - player(&world)?.loadout.speed).abs() < 0.1);
    Ok(())
}

#[test]
fn nobody_wastes_ammunition() -> TestResult {
    let mut world = armory(&[("minigun", 1, false), ("budgies", 1, false)])?;
    let events = run(&mut world, Input::default(), 120);
    assert!(events.is_empty(), "{events:?}");
    Ok(())
}

#[test]
fn whoever_aims_steers_only_the_first_weapon() -> TestResult {
    let mut world = armory(&[("minigun", 1, false), ("needles", 1, false)])?;
    let start = player(&world)?.position;
    add_enemy(&mut world, start - UP * 7.0);
    for enemy in &mut world.enemies {
        enemy.health = 1.0e6;
    }
    let aim = Input {
        aim: UP,
        ..Input::default()
    };
    let mut directions = Vec::new();
    for event in run(&mut world, aim, 60) {
        if let Event::Shot {
            weapon, direction, ..
        } = event
        {
            directions.push((weapon == player(&world)?.weapon(), direction.y > 0.0));
        }
    }
    assert!(directions.contains(&(true, true)));
    assert!(directions.contains(&(false, false)));
    assert!(directions.iter().all(|(first, up)| first == up));
    Ok(())
}

#[test]
fn points_fly_to_whoever_comes_close_and_count_for_the_team() -> TestResult {
    let mut world = quiet(1)?;
    let here = player(&world)?.position;
    let rules = world.balance.growth.points.clone();
    world.level.needed = 100;
    for distance in [2.0, 30.0] {
        let place = here + UP * distance;
        points::drop(&rules, &mut world.points, &world.players, place, 3);
    }
    let events = run(&mut world, Input::default(), 60);
    let taken = Event::PointTaken {
        player: 0,
        worth: 3,
    };
    assert_eq!(events, [taken]);
    assert_eq!((world.points().len(), world.team_level().points), (1, 3));
    // A magnet reaches everything.
    world.magnets.push(here);
    let events = run(&mut world, Input::default(), 120);
    assert!(events.contains(&Event::MagnetTaken { player: 0 }));
    assert_eq!((world.points().len(), world.team_level().points), (0, 6));
    Ok(())
}

#[test]
fn masses_of_points_are_merged_without_losing_any() -> TestResult {
    let mut world = quiet(1)?;
    let rules = world.balance.growth.points.clone();
    for step in 0..2000_u16 {
        let angle = f32::from(step);
        let place = Vec2::new(angle.sin(), angle.cos()) * angle.mul_add(0.02, 10.0);
        points::drop(&rules, &mut world.points, &world.players, place, 2);
    }
    assert!(world.points.len() <= rules.most);
    assert_eq!(
        world.points.iter().map(|point| point.worth).sum::<u32>(),
        4000
    );
    Ok(())
}

/// Nobody ever goes back for the points on the other side of the town.
#[test]
fn points_still_drop_here_when_too_many_lie_elsewhere() -> TestResult {
    let mut world = quiet(1)?;
    let here = player(&world)?.position;
    let rules = world.balance.growth.points.clone();
    for step in 0..rules.most {
        let step = f32::from(u16::try_from(step)?);
        let place = here + UP * step.mul_add(2.0, 100.0);
        points::drop(&rules, &mut world.points, &world.players, place, 1);
    }
    assert_eq!(world.points.len(), rules.most);
    let place = here + UP * 10.0;
    points::drop(&rules, &mut world.points, &world.players, place, 1);
    let close = world.points.iter().filter(|point| point.position == place);
    assert_eq!(close.map(|point| point.worth).collect::<Vec<_>>(), [2]);
    let all: usize = world.points.iter().map(|point| point.worth as usize).sum();
    assert_eq!((world.points.len(), all), (rules.most, rules.most + 1));
    Ok(())
}

#[test]
fn the_world_waits_until_everyone_has_picked() -> TestResult {
    let mut world = quiet(2)?;
    let start = world.town.start();
    add_enemy(&mut world, start + UP * 8.0);
    level_up(&mut world, 2);
    world.step(&[]);
    assert!(world.events().contains(&Event::LevelUp { level: 2 }));
    let (elapsed, enemies) = (world.elapsed(), world.enemies().to_vec());
    for _ in 0..60 {
        world.step(&[Input::default(), PICK]);
    }
    let picked: Vec<_> = draft(&world)?
        .hands
        .iter()
        .map(|hand| hand.picked)
        .collect();
    assert_eq!(picked, [None, Some(0)]);
    // Two levels in a row are two drafts.
    let mut levels = Vec::new();
    while world.draft().is_some() {
        levels.push(draft(&world)?.level);
        world.step(&[PICK, PICK]);
    }
    levels.dedup();
    assert_eq!(levels, [2, 3]);
    assert!((world.elapsed() - elapsed).abs() < 1.0e-6);
    assert_eq!(world.enemies().len(), enemies.len());
    assert!(world.events().contains(&Event::CardsPicked));
    assert!(world.players().iter().all(|player| player.protection > 0.5));
    world.step(&[]);
    assert!(world.elapsed() > elapsed);
    Ok(())
}

#[test]
fn only_a_team_is_in_a_hurry() -> TestResult {
    for (players, waits) in [(1, true), (2, false)] {
        let mut world = quiet(players)?;
        level_up(&mut world, 1);
        let seconds = world.balance.growth.cards.pick_seconds;
        for _ in 0..crate::tally::whole(seconds * 60.0) + 30 {
            world.step(&[]);
        }
        assert_eq!(world.draft().is_some(), waits);
    }
    Ok(())
}

#[test]
fn cards_can_be_swapped_a_few_times() -> TestResult {
    let mut world = quiet(1)?;
    level_up(&mut world, 1);
    run(&mut world, Input::default(), 30);
    let swap = Input {
        reroll: true,
        ..Input::default()
    };
    let rerolls = world.balance.growth.cards.rerolls;
    let mut before = hand(&world)?;
    for left in (0..rerolls).rev() {
        // Holding the button swaps only once.
        run(&mut world, swap, 10);
        let after = hand(&world)?;
        assert!(after.iter().all(|card| !before.contains(card)));
        assert_eq!(
            draft(&world)?.hands.first().map(|hand| hand.rerolls),
            Some(left)
        );
        before = after;
        run(&mut world, Input::default(), 1);
    }
    run(&mut world, swap, 1);
    assert_eq!(hand(&world)?, before, "used up");
    Ok(())
}

/// Every hand of many whole runs follows the rules.
#[test]
fn cards_follow_the_rules() -> TestResult {
    let mut evolved = 0;
    for seed in 0..12 {
        let mut world = quiet(1)?;
        world.rng = crate::math::Rng::new(seed);
        for _ in 0..80 {
            level_up(&mut world, 1);
            world.step(&[]);
            let cards = hand(&world)?;
            // When everything is there, only a little something is left.
            let rest = [
                Card::Heal,
                Card::Bottles(world.balance.growth.cards.bottles),
            ];
            assert!(cards.len() == world.balance.growth.cards.count || cards == rest);
            let me = player(&world)?;
            for (place, card) in cards.iter().enumerate() {
                assert!(!cards.iter().skip(place + 1).any(|other| other == card));
                let own = |weapon: usize| me.armed.iter().find(|own| own.weapon == weapon);
                match *card {
                    Card::Weapon(weapon) => assert!(own(weapon).is_none()),
                    Card::WeaponLevel(weapon, level) => {
                        assert_eq!(own(weapon).map(|own| own.level + 1), Some(level));
                    }
                    Card::Evolution(weapon) => {
                        assert!(own(weapon).is_some_and(|own| !own.evolved && own.level == 6));
                    }
                    Card::Upgrade(upgrade, level) => assert_eq!(me.level_of(upgrade) + 1, level),
                    Card::Heal | Card::Bottles(_) => {}
                }
            }
            let place = world.advice(0).ok_or("no advice")?;
            let pick = Input {
                pick: u8::try_from(place).ok(),
                ..Input::default()
            };
            run(&mut world, pick, 30);
        }
        let growth = &world.balance.growth;
        let me = player(&world)?;
        let mut kinds = me.upgrades.clone();
        kinds.sort_unstable();
        kinds.dedup();
        assert_eq!(me.armed.len(), growth.most_weapons);
        assert_eq!(kinds.len(), growth.most_upgrades);
        assert!(me.armed.iter().all(|armed| armed.level == 6), "seed {seed}");
        evolved += me.armed.iter().filter(|armed| armed.evolved).count();
    }
    assert!(
        evolved >= 24,
        "about two super weapons in every run: {evolved}"
    );
    Ok(())
}

#[test]
fn the_right_upgrade_turns_a_weapon_into_something_else() -> TestResult {
    for weapon in Balance::builtin()?.weapons {
        let evolution = weapon.evolution.as_ref().ok_or("no super version")?;
        let mut world = armory(&[(&weapon.id, 6, false)])?;
        let index = player(&world)?.weapon();
        equip(&mut world, &evolution.needs)?;
        level_up(&mut world, 1);
        world.step(&[]);
        let cards = hand(&world)?;
        assert_eq!(
            cards.first(),
            Some(&Card::Evolution(index)),
            "{}",
            weapon.id
        );
        let events = run(&mut world, PICK, 30);
        let evolved = Event::Evolved {
            player: 0,
            weapon: index,
        };
        assert!(events.contains(&evolved));
        assert!(player(&world)?.armed.iter().all(|own| own.evolved));
    }
    Ok(())
}

#[test]
fn rewards_have_better_cards() -> TestResult {
    let mut found = [0_u32; 2];
    for (place, is_bonus) in [false, true].into_iter().enumerate() {
        for seed in 0..200 {
            let mut world = quiet(1)?;
            world.rng = crate::math::Rng::new(seed);
            world.due.push_back((!is_bonus).then_some(2));
            world.step(&[]);
            assert_eq!(draft(&world)?.is_bonus, is_bonus);
            for card in hand(&world)? {
                let Card::Upgrade(index, _) = card else {
                    continue;
                };
                let upgrade = world.balance.upgrades.list.get(index).ok_or("unknown")?;
                let is_rare = upgrade.rarity != Rarity::Common;
                *found.get_mut(place).ok_or("no place")? += u32::from(is_rare);
            }
        }
    }
    let [usual, better] = found;
    assert!(better > usual * 2, "{usual} {better}");
    Ok(())
}

#[test]
fn heirs_keep_everything() -> TestResult {
    let mut world = armory(&[("teeth", 4, false), ("soup", 6, true)])?;
    equip(&mut world, "dentures")?;
    let before = player(&world)?.clone();
    if let Some(player) = world.players.first_mut() {
        player.health = 0.0;
    }
    run(&mut world, Input::default(), 200);
    let heir = player(&world)?;
    assert_eq!(heir.generation, 1);
    assert_eq!(
        (&heir.armed, &heir.upgrades),
        (&before.armed, &before.upgrades)
    );
    assert_eq!(heir.loadout, before.loadout);
    Ok(())
}

#[test]
fn jobs_are_optional_and_bring_better_cards() -> TestResult {
    let mut world = quiet(1)?;
    let target = spot(&world, SpotKind::Target)?;
    place(&mut world, target);
    let bottles = world.score().bottles;
    for spot in &mut world.mission.spots {
        spot.stage = Stage::Done;
    }
    world.step(&[]);
    assert!(world.events().contains(&Event::JobDone));
    assert!(world.score().bottles > bottles);
    assert_eq!(world.mission().outcome, None);
    world.step(&[]);
    assert!(draft(&world)?.is_bonus);
    Ok(())
}

#[test]
fn whoever_survives_until_the_end_has_made_it() -> TestResult {
    let mut world = quiet(1)?;
    let start = player(&world)?.position;
    world.balance.horde.first_delay = 0.0;
    world.elapsed = world.balance.horde.minutes * 60.0;
    add_enemy(&mut world, start + UP * 6.0);
    world.step(&[]);
    assert!(world.chief().is_some(), "the finale begins");
    assert_eq!(world.mission().outcome, None, "somebody is left");
    for enemy in &mut world.enemies {
        enemy.health = 0.0;
    }
    run(&mut world, Input::default(), 2);
    let survived = Outcome::Escaped { task_done: true };
    assert_eq!(world.mission().outcome, Some(survived));
    let elapsed = world.elapsed();
    assert_eq!(run(&mut world, PICK, 10), []);
    assert!(world.elapsed() <= elapsed, "nothing happens after the end");
    Ok(())
}

/// Damage per second in a crowd that comes from all sides.
fn power(id: &str, level: u8, evolved: bool) -> Result<f32, Box<dyn Error>> {
    let mut world = armory(&[(id, level, evolved)])?;
    for player in &mut world.players {
        player.loadout.health = f32::MAX;
        player.health = f32::MAX;
    }
    for enemy in &mut world.balance.enemies {
        enemy.speed = 2.0;
        enemy.blast_percent = 0;
    }
    let start = player(&world)?.position;
    for step in 0..60_u8 {
        let angle = f32::from(step) * 2.4;
        let place = Vec2::new(angle.sin(), angle.cos()) * f32::from(step % 12 + 2);
        add_enemy(&mut world, start + place);
    }
    for enemy in &mut world.enemies {
        enemy.health = 1.0e6;
    }
    run(&mut world, Input::default(), 600);
    Ok(player(&world)?.tally.damage / 10.0)
}

/// Every step must be felt, and the super version must be absurd.
#[test]
fn every_weapon_grows_into_something_absurd() -> TestResult {
    let mut problems = Vec::new();
    for weapon in Balance::builtin()?.weapons {
        let id = &weapon.id;
        let (first, last) = (power(id, 1, false)?, power(id, 6, false)?);
        let absurd = power(id, 6, true)?;
        if last < first * 3.0 || absurd < last * 1.8 {
            problems.push(format!("{id}: {first:.0} {last:.0} {absurd:.0}"));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    Ok(())
}
