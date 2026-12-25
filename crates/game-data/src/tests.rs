use crate::model::parse;
use crate::{Balance, DataError, Rules};

#[test]
fn builtin_data_is_valid() -> Result<(), DataError> {
    Balance::builtin().map(|_| ())
}

#[test]
fn every_data_file_is_loaded() -> Result<(), Box<dyn std::error::Error>> {
    let source = include_str!("model.rs");
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data"))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        assert!(
            source.contains(&format!("data/{name}\")")),
            "data/{name} is not loaded"
        );
    }
    Ok(())
}

#[test]
fn unknown_keys_are_rejected() {
    let text = "tick_rate = 60.0\nrespawn_seconds = 1.0\npension_saved = 1\ntypo = 2\n";
    assert!(parse::<Rules>("rules.toml", text).is_err());
}

fn problem(change: impl FnOnce(&mut Balance)) -> Result<String, DataError> {
    let mut balance = Balance::builtin()?;
    change(&mut balance);
    Ok(balance
        .validate()
        .err()
        .map_or_else(String::new, |error| error.to_string()))
}

#[test]
fn broken_values_name_the_file() -> Result<(), DataError> {
    assert!(problem(|b| b.pensioner.health = 0.0)?.contains("pensioner.toml: health"));
    assert!(problem(|b| b.pensioner.speed = f32::NAN)?.contains("speed"));
    assert!(problem(|b| b.pensioner.weapon = "stick".into())?.contains("unknown weapon stick"));
    assert!(problem(|b| b.horde.flows.clear())?.contains("horde.toml"));
    assert!(problem(|b| b.horde.stages.reverse())?.contains("follow one another"));
    assert!(problem(|b| b.horde.finale.enemy = "bus".into())?.contains("unknown enemy bus"));
    assert!(problem(|b| b.town.structures.clear())?.contains("town.toml"));
    assert!(problem(|b| b.town.districts.iter_mut().for_each(|d| d.rows = 5))?.contains("tiles"));
    assert!(problem(|b| b.objectives.clear())?.contains("objectives.toml"));
    assert!(
        problem(|b| b
            .objectives
            .iter_mut()
            .for_each(|o| o.structure = "bank".into()))?
        .contains("callcenter has no structure")
    );
    assert!(
        problem(|b| b
            .run
            .conditions
            .iter_mut()
            .for_each(|c| c.speed_percent = f32::NAN))?
        .contains("run.toml")
    );
    assert!(problem(|b| b.run.open_levels = 0)?.contains("open_levels"));
    assert!(problem(|b| b.run.care_levels.clear())?.contains("care levels"));
    assert!(problem(|b| b.weapons.extend(b.weapons.clone()))?.contains("defined twice"));
    assert!(problem(|b| b.enemies.iter_mut().for_each(|e| e.blast_percent = 101))?.contains("100"));
    Ok(())
}

#[test]
fn broken_progression_names_the_file() -> Result<(), DataError> {
    let career = |change: &dyn Fn(&mut Balance)| -> Result<String, DataError> {
        let mut balance = Balance::builtin()?;
        change(&mut balance);
        let error = balance.validate_career().err();
        Ok(error.map_or_else(String::new, |error| error.to_string()))
    };
    let order = |change: &dyn Fn(&mut crate::Assignment)| {
        career(&|b| b.assignments.list.iter_mut().take(1).for_each(change))
    };
    assert_eq!(career(&|_| {})?, "");
    assert!(order(&|a| a.enemy = Some("bus".into()))?.contains("only kills"));
    assert!(order(&|a| a.run.district = Some("bank".into()))?.contains("bank does not exist"));
    assert!(order(&|a| a.run.from_level = 99)?.contains("care level"));
    assert!(order(&|a| a.steps.clear())?.contains("goal"));
    assert!(
        order(&|a| a
            .steps
            .iter_mut()
            .for_each(|s| s.unlock = Some("minigun".into())))?
        .contains("nothing to unlock is called minigun")
    );
    assert!(career(&|b| b.career.ranks.reverse())?.contains("ranks.toml"));
    assert!(career(&|b| b.assignments.list.clear())?.contains("nothing unlocks nurse"));
    assert!(
        career(&|b| b
            .characters
            .iter_mut()
            .for_each(|c| c.id = "bowling".into()))?
        .contains("defined twice")
    );

    assert!(problem(|b| b.characters.clear())?.contains("the first character"));
    assert!(
        problem(|b| b
            .characters
            .iter_mut()
            .for_each(|c| c.weapon = Some("stick".into())))?
        .contains("unknown weapon stick")
    );
    assert!(problem(|b| b.perks.list.iter_mut().for_each(|p| p.levels = 0))?.contains("level"));
    let mut negative = Balance::builtin()?;
    for upgrade in &mut negative.upgrades.list {
        upgrade.habit.bus_percent = -5.0;
    }
    assert!(negative.validate().is_err());
    Ok(())
}

#[test]
fn numbers_for_texts_say_how_much_less() {
    let effect = crate::Upgrade {
        speed_percent: -25.0,
        damage_percent: 25.0,
        health: -12.0,
        ..crate::Upgrade::default()
    };
    let numbers = effect.numbers();
    assert_eq!(
        numbers,
        [
            ("damage_percent", 25.0),
            ("speed_percent", 20.0),
            ("health", 12.0)
        ]
    );
    let twice = effect.numbers_of(2);
    let speed = twice.iter().find(|(name, _)| *name == "speed_percent");
    let speed = speed.map_or(0.0, |(_, amount)| *amount);
    assert!((speed - 33.333).abs() < 0.01, "not 40 percent: {speed}");
}
