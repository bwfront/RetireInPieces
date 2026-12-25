use std::error::Error;

use game_data::{Balance, Ground, SpotKind};

use crate::{Routes, Setup, Team, Trip, Vec2, World};

const SEEDS: u64 = 12;

/// Calls `check` for towns of every district with every objective.
fn every_town(
    check: impl Fn(&World, &str) -> Result<(), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    let balance = Balance::builtin()?;
    let team = Team::new(&balance, &[Setup::default()])?;
    for district in 0..balance.town.districts.len() {
        for objective in 0..balance.objectives.len() {
            for seed in 0..SEEDS {
                let trip = Trip {
                    district,
                    objective,
                    ..Trip::default()
                };
                let world = World::enter(balance.clone(), seed, &team, trip)?;
                let name = format!("district {district}, objective {objective}, seed {seed}");
                check(&world, &name)?;
            }
        }
    }
    Ok(())
}

#[test]
fn every_place_can_be_reached_on_foot() -> Result<(), Box<dyn Error>> {
    every_town(|world, name| {
        let start = world.town.start();
        let mut routes = Routes::new(&world.town);
        routes.update([start]);
        for spot in &world.mission.spots {
            let mut here = spot.position;
            assert!(
                !world.town.is_blocked(here, world.balance.pensioner.radius),
                "{name}: {:?} is inside a wall",
                spot.kind
            );
            for _ in 0..2000 {
                let Some(direction) = routes.direction(here) else {
                    break;
                };
                here += direction * 0.5;
            }
            assert!(
                here.distance(start) < 4.0,
                "{name}: {:?} is cut off",
                spot.kind
            );
        }
        Ok(())
    })
}

#[test]
fn towns_have_everything_the_district_promises() -> Result<(), Box<dyn Error>> {
    every_town(|world, name| {
        let count = |kind| {
            let spots = world.mission.spots.iter();
            spots.filter(|spot| spot.kind == kind).count()
        };
        assert_eq!(
            count(SpotKind::Target),
            usize::from(world.mission.objective.sites),
            "{name}"
        );
        assert!(count(SpotKind::Gear) >= 2, "{name}");
        assert!(count(SpotKind::Medicine) >= 1, "{name}");
        assert_eq!(count(SpotKind::BusStop), 1, "{name}");
        // Nobody has to look for something behind a house.
        for spot in &world.mission.spots {
            let mut tiles = world.town.tiles().iter();
            let house = tiles.find(|tile| tile.center.distance(spot.position) < 11.0);
            let hidden = house.is_some_and(|house| house.facing == Vec2::AHEAD);
            assert!(
                !hidden || spot.kind == SpotKind::BusStop,
                "{name}: {:?}",
                spot.kind
            );
        }
        // The target and the way home are a walk away.
        for spot in &world.mission.spots {
            if matches!(spot.kind, SpotKind::Target | SpotKind::BusStop) {
                let distance = spot.position.distance(world.town.start());
                assert!(distance > 45.0, "{name}: {:?} at {distance}", spot.kind);
            }
        }
        Ok(())
    })
}

#[test]
fn streets_have_no_dead_ends_except_the_entrance() -> Result<(), Box<dyn Error>> {
    every_town(|world, name| {
        let ends = world.town.tiles().iter().filter(|tile| {
            tile.ground == Ground::Road && tile.links.iter().filter(|link| **link).count() < 2
        });
        assert_eq!(ends.count(), 1, "{name}");
        Ok(())
    })
}

#[test]
fn seeds_build_different_towns() -> Result<(), Box<dyn Error>> {
    let plan = |seed| -> Result<Vec<_>, Box<dyn Error>> {
        let world = World::new(Balance::builtin()?, seed, 1)?;
        let tiles = world.town.tiles().iter();
        Ok(tiles.map(|tile| (tile.ground, tile.structure)).collect())
    };
    assert_eq!(plan(1)?, plan(1)?);
    assert_ne!(plan(1)?, plan(2)?);
    Ok(())
}
