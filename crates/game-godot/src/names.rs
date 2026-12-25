//! What the heirs are called. It runs in the family: everyone after Horst Krause is a Krause too.

/// Everybody who does the same job: the ID of the character, the family, and their first names in
/// the order of the inheritance. Proper names are the same in every language.
const FAMILIES: [(&str, &str, [&str; 14]); 6] = [
    (
        "caretaker",
        "Krause",
        [
            "Horst",
            "Günther",
            "Erwin",
            "Heinz",
            "Manfred",
            "Willi",
            "Egon",
            "Siegfried",
            "Detlef",
            "Alfred",
            "Rudi",
            "Herbert",
            "Karl-Heinz",
            "Eberhard",
        ],
    ),
    (
        "grandma",
        "Pfeffer",
        [
            "Erna",
            "Gerda",
            "Hildegard",
            "Waltraud",
            "Irmgard",
            "Edeltraud",
            "Hannelore",
            "Gertrud",
            "Elfriede",
            "Lieselotte",
            "Mechthild",
            "Adelheid",
            "Hedwig",
            "Kunigunde",
        ],
    ),
    (
        "gardener",
        "Rübsam",
        [
            "Günter", "Walter", "Ewald", "Gustav", "Hartmut", "Reinhold", "Norbert", "Bruno",
            "Helmut", "Ottokar", "Dieter", "Wendelin", "Hubert", "Florian",
        ],
    ),
    (
        "nurse",
        "Spritz",
        [
            "Agnes",
            "Hedwig",
            "Ingeborg",
            "Klara",
            "Roswitha",
            "Ortrud",
            "Beate",
            "Friederike",
            "Sieglinde",
            "Theresia",
            "Notburga",
            "Ursula",
            "Magda",
            "Walburga",
        ],
    ),
    (
        "officer",
        "von Zack",
        [
            "Kurt",
            "Ferdinand",
            "August",
            "Wilhelm",
            "Friedrich",
            "Otto",
            "Leopold",
            "Albrecht",
            "Konrad",
            "Ludwig",
            "Eitel",
            "Bodo",
            "Gotthilf",
            "Hasso",
        ],
    ),
    (
        "bowler",
        "Kugler",
        [
            "Rosi", "Uschi", "Moni", "Gitti", "Bärbel", "Christel", "Renate", "Heidi", "Biggi",
            "Traudl", "Marlies", "Helga", "Doris", "Elke",
        ],
    ),
];

/// The full name of a pensioner. `generation` counts from 0. When a family runs out of names, it
/// starts over and counts like kings do.
pub(crate) fn heir(character: &str, generation: u32) -> String {
    let [first, ..] = &FAMILIES;
    let known = FAMILIES.iter().find(|(id, ..)| *id == character);
    let (_, family, names) = known.unwrap_or(first);
    let index = usize::try_from(generation).unwrap_or(0);
    let name = names.iter().cycle().nth(index % names.len());
    let name = name.copied().unwrap_or_default();
    let round = index / names.len() + 1;
    if round == 1 {
        format!("{name} {family}")
    } else {
        format!("{name} {family} {}", roman(round))
    }
}

/// A number as on the gravestone of a king.
fn roman(mut number: usize) -> String {
    let mut text = String::new();
    for (value, sign) in [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while number >= value {
            number -= value;
            text.push_str(sign);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use game_data::Balance;

    use super::{FAMILIES, heir, roman};

    #[test]
    fn everyone_has_a_family() -> Result<(), game_data::DataError> {
        for character in &Balance::builtin()?.characters {
            assert!(FAMILIES.iter().any(|(id, ..)| *id == character.id));
        }
        assert_eq!(heir("caretaker", 0), "Horst Krause");
        assert_eq!(heir("grandma", 1), "Gerda Pfeffer");
        assert_eq!(heir("somebody else", 0), "Horst Krause");
        Ok(())
    }

    #[test]
    fn families_start_over_when_everyone_is_dead() {
        assert_eq!(heir("caretaker", 14), "Horst Krause II");
        assert_eq!(heir("officer", 14 * 3 + 1), "Ferdinand von Zack IV");
        assert_eq!(roman(49), "XLIX");
        assert_ne!(heir("nurse", u32::MAX), "");
    }
}
