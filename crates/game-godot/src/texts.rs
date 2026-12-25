//! Small helpers for translated texts.

use game_data::{Assignment, Balance};
use game_sim::Source;
use godot::prelude::*;

/// Replaces `{name}` in a translated text.
pub(crate) fn fill(template: &GString, name: &str, value: &str) -> GString {
    let text = template.to_string().replace(&format!("{{{name}}}"), value);
    GString::from(text.as_str())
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

/// The same in the current language.
pub(crate) fn number<T: Inherits<Object>>(root: &Gd<T>, amount: u64) -> GString {
    let root = root.clone().upcast::<Object>();
    let separator = root.tr("number.thousands_separator").to_string();
    GString::from(grouped(amount, &separator).as_str())
}

/// Whole numbers without anything behind the point, everything else with one digit.
fn rounded(amount: f32, point: &str) -> String {
    if (amount - amount.round()).abs() < 0.06 {
        format!("{amount:.0}")
    } else {
        format!("{amount:.1}").replace('.', point)
    }
}

/// An amount with at most one digit behind the point.
pub(crate) fn short(root: &Gd<Node3D>, amount: f32) -> GString {
    let point = root.tr("number.decimal_point").to_string();
    GString::from(rounded(amount, &point).as_str())
}

/// Fills in what an effect changes: `numbers` comes from [`game_data::Upgrade::numbers`].
pub(crate) fn effect(root: &Gd<Node3D>, key: &str, numbers: &[(&str, f32)]) -> GString {
    let point = root.tr("number.decimal_point").to_string();
    let text = root.tr(key);
    numbers.iter().fold(text, |text, (name, amount)| {
        fill(&text, name, &rounded(*amount, &point))
    })
}

/// What has to be done for a step of an assignment, counted from 0.
pub(crate) fn task(root: &Gd<Node3D>, assignment: &Assignment, step: usize) -> GString {
    let step = assignment
        .steps
        .get(step)
        .or_else(|| assignment.steps.last());
    let goal = step.map_or(0, |step| step.goal);
    let key = format!("assignment.{}.text", assignment.id);
    let text = root.tr_n(&key, &key, i32::try_from(goal).unwrap_or(i32::MAX));
    let text = fill(&text, "n", &number(root, u64::from(goal)).to_string());
    let numbers = assignment.numbers().into_iter();
    numbers.fold(text, |text, (name, amount)| {
        fill(&text, name, &amount.to_string())
    })
}

/// "Rank 5: Parking Vigilante", or the name of an assignment and what has to be done.
pub(crate) fn condition(root: &Gd<Node3D>, balance: &Balance, source: &Source) -> GString {
    match source {
        Source::Rank { id, number } => {
            let name = root.tr(&format!("rank.{id}")).to_string();
            let text = fill(&root.tr("career.rank"), "n", &number.to_string());
            fill(&text, "name", &name)
        }
        Source::Assignment { id, step } => {
            let mut list = balance.assignments.list.iter();
            let task = list.find(|item| item.id == *id);
            let task = task.map(|item| self::task(root, item, *step).to_string());
            let name = root.tr(&format!("assignment.{id}")).to_string();
            let text = fill(&root.tr("career.assignment"), "name", &name);
            fill(&text, "task", &task.unwrap_or_default())
        }
    }
}

#[cfg(test)]
mod tests {
    use game_data::Balance;

    use super::{grouped, rounded};

    #[test]
    fn amounts_are_grouped() {
        assert_eq!(grouped(0, ","), "0");
        assert_eq!(grouped(999, ","), "999");
        assert_eq!(grouped(187_200, "."), "187.200");
        assert_eq!(grouped(1_234_567, ","), "1,234,567");
        assert_eq!(rounded(17.98, ","), "18");
        assert_eq!(rounded(1.5, ","), "1,5");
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
        for objective in &balance.objectives {
            add(
                &objective.id,
                &["task.{}", "prompt.{}", "banner.{}", "place.{}"],
            );
            if objective.fuse_seconds > 0.0 {
                add(&objective.id, &["banner.{}.exploded"]);
            }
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
