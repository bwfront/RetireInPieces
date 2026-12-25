use game_data::{Balance, Rarity};

use super::{amount, grouped};

#[test]
fn amounts_are_grouped() {
    assert_eq!(grouped(0, ","), "0");
    assert_eq!(grouped(999, ","), "999");
    assert_eq!(grouped(187_200, "."), "187.200");
    assert_eq!(grouped(1_234_567, ","), "1,234,567");
}

#[test]
fn amounts_have_a_decimal_only_when_they_need_one() {
    for (number, wanted) in [(25.0, "25"), (19.999_998, "20"), (2.5, "2,5"), (0.0, "0")] {
        assert_eq!(amount(number, ","), wanted);
    }
}

/// Nobody should have to read `{damage_percent}`.
#[test]
fn texts_of_upgrades_only_use_amounts_that_exist() -> Result<(), game_data::DataError> {
    let balance = Balance::builtin()?;
    for texts in [
        include_str!("../../../../godot/translations/en.po"),
        include_str!("../../../../godot/translations/de.po"),
    ] {
        for upgrade in &balance.upgrades.list {
            let key = format!("\"upgrade.{}.effect\"\n", upgrade.id);
            let text = texts.split_once(&key).map_or("", |(_, rest)| rest);
            let mut text = text.lines().next().unwrap_or_default().to_owned();
            for (name, _) in balance.upgrade_numbers(upgrade) {
                text = text.replace(&format!("{{{name}}}"), "");
            }
            assert!(!text.is_empty() && !text.contains('{'), "{key}: {text}");
        }
    }
    Ok(())
}

/// "9.9 % slower" looks like a bill.
#[test]
fn percentages_are_whole() -> Result<(), game_data::DataError> {
    let balance = Balance::builtin()?;
    let perks = balance.perks.list.iter().map(|perk| &perk.effect);
    let characters = balance.characters.iter().map(|item| &item.effect);
    let upgrades = balance.upgrades.list.iter();
    for effect in upgrades.chain(perks).chain(characters) {
        let numbers = effect.numbers().into_iter();
        for (name, number) in numbers.filter(|(name, _)| name.ends_with("_percent")) {
            let shown = amount(number, ".");
            assert!(!shown.contains('.'), "{}: {name} is {shown}", effect.id);
        }
    }
    Ok(())
}

/// These keys are put together from IDs, so the guard cannot see them.
#[test]
fn everything_in_the_data_has_texts() -> Result<(), game_data::DataError> {
    let balance = Balance::builtin()?;
    let mut keys = Vec::new();
    let mut add = |id: &str, forms: &[&str]| {
        keys.extend(forms.iter().map(|form| form.replace("{}", id)));
    };
    for upgrade in &balance.upgrades.list {
        add(&upgrade.id, &["upgrade.{}", "upgrade.{}.effect"]);
    }
    for weapon in &balance.weapons {
        add(&weapon.id, &["weapon.{}", "weapon.{}.effect"]);
        let evolution = weapon.evolution.as_ref();
        if evolution.is_some() {
            add(&weapon.id, &["weapon.{}.super", "weapon.{}.super.effect"]);
        }
        let boosts = evolution.map(|evolution| &evolution.boost);
        for boost in weapon.levels.iter().chain(boosts) {
            for (name, _) in boost.numbers() {
                add(name, &["boost.{}"]);
            }
        }
    }
    for gadget in &balance.gadgets {
        add(&gadget.id, &["gadget.{}", "gadget.{}.effect"]);
    }
    for rarity in [Rarity::Common, Rarity::Rare, Rarity::Legendary] {
        add(rarity.id(), &["rarity.{}"]);
    }
    for objective in &balance.objectives {
        add(
            &objective.id,
            &["task.{}", "prompt.{}", "banner.{}", "place.{}"],
        );
        if objective.fuse_seconds > 0.0 {
            add(&objective.id, &["banner.{}.exploded"]);
        }
    }
    for enemy in &balance.enemies {
        add(&enemy.id, &["enemy.{}", "enemy.{}.hint"]);
    }
    for episode in &balance.horde.episodes {
        add(&episode.id, &["episode.{}", "episode.{}.text"]);
        for giant in &episode.giants {
            add(giant, &["chief.{}"]);
        }
    }
    add(&balance.horde.finale.enemy, &["chief.{}"]);
    for elite in &balance.elites.list {
        add(&elite.id, &["elite.{}"]);
    }
    for district in &balance.town.districts {
        add(&district.id, &["district.{}", "district.{}.text"]);
    }
    for condition in &balance.run.conditions {
        add(&condition.id, &["condition.{}", "condition.{}.text"]);
    }
    for level in &balance.run.care_levels {
        add(&level.id, &["level.{}", "level.{}.text"]);
    }
    for texts in [
        include_str!("../../../../godot/translations/en.po"),
        include_str!("../../../../godot/translations/de.po"),
    ] {
        for key in &keys {
            assert!(texts.contains(&format!("\"{key}\"")), "{key}");
        }
    }
    Ok(())
}
