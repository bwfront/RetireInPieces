//! Which picture stands for which button.

use crate::device::Device;

/// Texts write these names in braces. Pictures for Xbox, `PlayStation`, and the keyboard.
const BUTTONS: [(&str, [&[&str]; 3]); 17] = [
    (
        "move",
        [
            &["stick_l"],
            &["stick_l"],
            &["key_w", "key_a", "key_s", "key_d"],
        ],
    ),
    ("aim", [&["stick_r"], &["stick_r"], &["mouse"]]),
    ("fire", [&["xbox_rt"], &["ps_r2"], &["mouse_left"]]),
    ("dash", [&["xbox_a"], &["ps_cross"], &["key_space"]]),
    ("gadget", [&["xbox_lb"], &["ps_l1"], &["key_q"]]),
    ("use", [&["xbox_x"], &["ps_square"], &["key_e"]]),
    ("choose", [&["stick_l"], &["stick_l"], &["arrows"]]),
    (
        "sides",
        [&["dpad_sides"], &["dpad_sides"], &["arrows_sides"]],
    ),
    (
        "heights",
        [&["dpad_heights"], &["dpad_heights"], &["arrows_heights"]],
    ),
    ("confirm", [&["xbox_a"], &["ps_cross"], &["key_enter"]]),
    ("back", [&["xbox_b"], &["ps_circle"], &["key_escape"]]),
    ("extra", [&["xbox_x"], &["ps_square"], &["key_f"]]),
    ("turn", [&["stick_r"], &["stick_r"], &["mouse_left"]]),
    ("pause", [&["xbox_menu"], &["ps_options"], &["key_escape"]]),
    ("tab_left", [&["xbox_lb"], &["ps_l1"], &["key_q"]]),
    ("tab_right", [&["xbox_rb"], &["ps_r1"], &["key_e"]]),
    (
        "tabs",
        [
            &["xbox_lb", "xbox_rb"],
            &["ps_l1", "ps_r1"],
            &["key_q", "key_e"],
        ],
    ),
];

/// The same for signs that look alike everywhere.
const SIGNS: [(&str, &[&str]); 2] = [("bottle", &["sign_bottle"]), ("lock", &["sign_lock"])];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Piece<'a> {
    Text(&'a str),
    Icon(&'static str),
}

/// The pictures for the name of a button or a sign, or nothing when it is neither.
fn icons(name: &str, device: Device) -> Option<&'static [&'static str]> {
    if let Some((_, pictures)) = SIGNS.iter().find(|(known, _)| *known == name) {
        return Some(pictures);
    }
    let (_, [xbox, playstation, keyboard]) = BUTTONS.iter().find(|(known, _)| *known == name)?;
    Some(match device {
        Device::Xbox => xbox,
        Device::PlayStation => playstation,
        Device::Keyboard => keyboard,
    })
}

/// Splits "Hold {use} to wait" into texts and icons. Other names in braces stay text.
pub(crate) fn pieces(template: &str, device: Device) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let mut rest = template;
    let mut searched = 0;
    while let Some(open) = rest
        .get(searched..)
        .and_then(|part| part.find('{'))
        .map(|at| at + searched)
    {
        let tail = rest.get(open + 1..).unwrap_or_default();
        let button = tail
            .split_once('}')
            .and_then(|(name, after)| Some((icons(name, device)?, after)));
        let Some((pictures, after)) = button else {
            searched = open + 1;
            continue;
        };
        found.extend(rest.get(..open).map(Piece::Text));
        found.extend(pictures.iter().map(|picture| Piece::Icon(picture)));
        rest = after;
        searched = 0;
    }
    found.push(Piece::Text(rest));
    found.retain(|piece| *piece != Piece::Text(""));
    found
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{BUTTONS, Piece, SIGNS, pieces};
    use crate::device::Device;

    #[test]
    fn only_buttons_become_icons() {
        let text = "Hold {use}, {n} s left. {use}!";
        let wanted = [
            Piece::Text("Hold "),
            Piece::Icon("xbox_x"),
            Piece::Text(", {n} s left. "),
            Piece::Icon("xbox_x"),
            Piece::Text("!"),
        ];
        assert_eq!(pieces(text, Device::Xbox), wanted);
        assert_eq!(pieces("{", Device::Xbox), [Piece::Text("{")]);
        assert_eq!(pieces("", Device::Xbox), []);
    }

    #[test]
    fn some_buttons_need_several_keys() {
        let icons = pieces("{move}", Device::Keyboard);
        assert_eq!(icons.len(), 4);
        assert_eq!(
            pieces("{move}", Device::PlayStation),
            [Piece::Icon("stick_l")]
        );
    }

    #[test]
    fn every_icon_exists() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../godot/assets/ui");
        for icon in BUTTONS
            .iter()
            .flat_map(|(_, lists)| lists)
            .copied()
            .chain(SIGNS.map(|(_, pictures)| pictures))
            .flatten()
        {
            assert!(folder.join(format!("{icon}.png")).exists(), "{icon}");
        }
    }
}
