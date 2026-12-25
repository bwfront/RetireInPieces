//! Small helpers for translated texts.

use godot::classes::Engine;
use godot::prelude::*;

/// Replaces `{name}` in a translated text.
pub(crate) fn fill(template: &GString, name: &str, value: &str) -> GString {
    let text = template.to_string().replace(&format!("{{{name}}}"), value);
    GString::from(text.as_str())
}

/// One decimal at most, and only when there is one.
fn amount(number: f32, separator: &str) -> String {
    let text = format!("{number:.1}");
    let whole = text.strip_suffix(".0");
    whole.map_or_else(|| text.replace('.', separator), str::to_owned)
}

/// Replaces the names of all amounts, such as the ones from `Balance::upgrade_numbers`.
pub(crate) fn fill_amounts(template: &GString, amounts: &[(&str, f32)]) -> GString {
    let separator = Engine::singleton()
        .get_main_loop()
        .map_or_else(GString::new, |game| game.tr("number.decimal_separator"));
    let separator = separator.to_string();
    let texts = amounts
        .iter()
        .map(|(name, number)| (*name, amount(*number, &separator)));
    texts.fold(template.clone(), |text, (name, number)| {
        fill(&text, name, &number)
    })
}

/// Writes 1234567 as 1,234,567 with the separator of the language.
pub(crate) fn grouped(amount: u64, separator: &str) -> String {
    let digits = amount.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push_str(separator);
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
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
            include_str!("../../../godot/translations/en.po"),
            include_str!("../../../godot/translations/de.po"),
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
        for elite in &balance.elites.list {
            add(&elite.id, &["elite.{}"]);
        }
        for district in &balance.town.districts {
            add(&district.id, &["district.{}"]);
        }
        for condition in &balance.run.conditions {
            add(&condition.id, &["condition.{}", "condition.{}.text"]);
        }
        for reward in &balance.run.rewards {
            add(&reward.id, &["reward.{}"]);
        }
        for level in &balance.run.care_levels {
            add(&level.id, &["level.{}", "level.{}.text"]);
        }
        for texts in [
            include_str!("../../../godot/translations/en.po"),
            include_str!("../../../godot/translations/de.po"),
        ] {
            for key in &keys {
                assert!(texts.contains(&format!("\"{key}\"")), "{key}");
            }
        }
        Ok(())
    }
}
