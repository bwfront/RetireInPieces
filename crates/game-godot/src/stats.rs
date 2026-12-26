//! How pensioners, weapons, and gadgets compare, as bars.

use game_data::{Balance, Character, Gadget, Weapon};
use game_sim::{Loadout, loadout};

/// How much longer a bar gets when something is twice as good. A little exaggerated: bars that all
/// look the same help nobody.
const CONTRAST: f32 = 1.25;
const SHORTEST: f32 = 0.06;

/// A strength or a weakness. `key` is the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Trait {
    pub(crate) key: &'static str,
    /// From 0 to 1. A normal pensioner has 0.5.
    pub(crate) share: f32,
    /// The same when the special ability works, for example up close.
    pub(crate) best: f32,
}

/// A fact about a weapon or a gadget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fact {
    pub(crate) key: &'static str,
    pub(crate) amount: f32,
    /// From 0 to 1, compared to the best one.
    pub(crate) share: f32,
}

/// The text of a fact, and how to get the amount.
type Measure<T> = (&'static str, fn(&T) -> f32);

fn compared(ratio: f32) -> f32 {
    (ratio - 1.0).mul_add(CONTRAST, 0.5).clamp(SHORTEST, 1.0)
}

/// What makes this character different from a normal pensioner.
pub(crate) fn traits(balance: &Balance, character: &Character) -> Option<[Trait; 4]> {
    let usual = &balance.pensioner;
    let own = character.weapon.as_ref().unwrap_or(&usual.weapon);
    let weapon = balance.weapon(own)?;
    let own: Loadout = loadout(balance, &character.id, &weapon.id)?;
    let damage = own.weapon.damage / weapon.damage;
    let damage = damage * own.weapon.shots_per_second / weapon.shots_per_second;
    let extra = own.habit.close_damage_percent + own.habit.steady_damage_percent;
    let simple = |key, ratio: f32| Trait {
        key,
        share: compared(ratio),
        best: compared(ratio),
    };
    Some([
        simple("trait.health", own.health / usual.health),
        simple("trait.speed", own.speed / usual.speed),
        Trait {
            best: compared(damage * (extra / 100.0 + 1.0)),
            ..simple("trait.damage", damage)
        },
        simple("trait.dash", usual.dash_cooldown / own.dash_cooldown),
    ])
}

/// The damage of a shot when everything hits.
fn punch(weapon: &Weapon) -> f32 {
    weapon
        .damage
        .mul_add(f32::from(weapon.pellets), weapon.blast_damage)
}

/// How a weapon compares to all others.
pub(crate) fn facts(balance: &Balance, weapon: &Weapon) -> [Fact; 3] {
    let fact = |key, amount: fn(&Weapon) -> f32| {
        let best = balance.weapons.iter().map(amount).fold(1.0, f32::max);
        let amount = amount(weapon);
        Fact {
            key,
            amount,
            // With roots, the weak ones are still visible.
            share: (amount / best).sqrt().clamp(SHORTEST, 1.0),
        }
    };
    [
        fact("trait.punch", punch),
        fact("trait.rate", |weapon| weapon.shots_per_second),
        fact("trait.range", |weapon| weapon.range),
    ]
}

/// The most important facts about a gadget, at most three. The last one is how soon there is another
/// one: there, the bar is longer when it takes less time.
pub(crate) fn tricks(balance: &Balance, gadget: &Gadget) -> Vec<Fact> {
    let list = || balance.gadgets.iter();
    let kinds: [Measure<Gadget>; 5] = [
        ("trait.harm", |gadget| {
            let drive = gadget.drive.as_ref();
            gadget.damage + drive.map_or(0.0, |drive| drive.damage)
        }),
        ("trait.heal", |gadget| gadget.heal),
        ("trait.wall", |gadget| gadget.wall_length),
        ("trait.stun", |gadget| gadget.stun_seconds),
        ("trait.radius", |gadget| gadget.radius),
    ];
    let mut facts: Vec<Fact> = Vec::new();
    for (key, amount) in kinds {
        let best = list().map(amount).fold(1.0, f32::max);
        let amount = amount(gadget);
        if amount > 0.0 {
            let share = (amount / best).sqrt().clamp(SHORTEST, 1.0);
            facts.push(Fact { key, amount, share });
        }
    }
    // What it does best says the most about it.
    facts.sort_by(|a, b| b.share.total_cmp(&a.share));
    facts.truncate(2);
    let quickest = list().map(|other| other.cooldown).fold(f32::MAX, f32::min);
    facts.push(Fact {
        key: "trait.cooldown",
        amount: gadget.cooldown,
        share: (quickest / gadget.cooldown).clamp(SHORTEST, 1.0),
    });
    facts
}

#[cfg(test)]
mod tests {
    use game_data::Balance;

    use super::{facts, traits, tricks};

    #[test]
    fn everybody_has_a_strength_or_a_weakness() -> Result<(), game_data::DataError> {
        let balance = Balance::builtin()?;
        for character in &balance.characters {
            let traits = traits(&balance, character);
            assert!(traits.is_some());
            let mut traits = traits.into_iter().flatten();
            assert!(
                traits.any(|own| (own.share - 0.5).abs() > 0.04 || own.best > own.share),
                "{}",
                character.id
            );
        }
        Ok(())
    }

    #[test]
    fn fragile_people_have_shorter_bars() -> Result<(), Box<dyn std::error::Error>> {
        let balance = Balance::builtin()?;
        let mut characters = balance.characters.iter();
        let grandma = characters.find(|item| item.id == "grandma");
        let [health, speed, damage, _] =
            traits(&balance, grandma.ok_or("no grandma")?).ok_or("no weapon")?;
        assert!(health.share < 0.4 && speed.share > 0.5);
        assert!(damage.best > damage.share);
        Ok(())
    }

    #[test]
    fn facts_fit_into_their_bars() -> Result<(), game_data::DataError> {
        let balance = Balance::builtin()?;
        for weapon in &balance.weapons {
            for fact in facts(&balance, weapon) {
                assert!(fact.share > 0.0 && fact.share <= 1.0 && fact.amount > 0.0);
            }
        }
        for gadget in &balance.gadgets {
            let facts = tricks(&balance, gadget);
            assert!((2..=3).contains(&facts.len()), "{}", gadget.id);
            for fact in facts {
                assert!(fact.share > 0.0 && fact.share <= 1.0 && fact.amount > 0.0);
            }
        }
        Ok(())
    }
}
