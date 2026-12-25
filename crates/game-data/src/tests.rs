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
    assert!(problem(|b| b.director.entries.clear())?.contains("director.toml"));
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
