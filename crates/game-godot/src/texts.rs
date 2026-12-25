//! Small helpers for translated texts.

use game_data::{Assignment, Balance};
use game_sim::Source;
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

/// The same in the current language.
pub(crate) fn number<T: Inherits<Object>>(root: &Gd<T>, amount: u64) -> GString {
    let root = root.clone().upcast::<Object>();
    let separator = root.tr("number.thousands_separator").to_string();
    GString::from(grouped(amount, &separator).as_str())
}

/// An amount with at most one digit behind the point.
pub(crate) fn short(root: &Gd<Node3D>, number: f32) -> GString {
    let separator = root.tr("number.decimal_separator").to_string();
    GString::from(amount(number, &separator).as_str())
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
mod tests;
