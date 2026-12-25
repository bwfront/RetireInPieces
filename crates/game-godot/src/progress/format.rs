//! Progress as text: one `key = value` per line. Whatever is missing keeps its default, and unknown
//! keys are kept, so older and newer versions of the game can read the same file.

use std::str::FromStr;

use game_sim::{Profile, Records, Standing};

/// Increase it when a key changes its meaning, and translate the old one in [`read`].
const VERSION: u32 = 1;
/// The last line. Without it, the file was cut off.
const END: &str = "end";

/// A profile and what this version of the game does not know.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Saved {
    pub(super) profile: Profile,
    /// Zero for a new one.
    version: u32,
    unknown: Vec<(String, String)>,
}

impl Saved {
    pub(super) fn new(profile: Profile) -> Self {
        Self {
            profile,
            ..Self::default()
        }
    }
}

fn list(items: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let mut text = String::new();
    for item in items {
        if !text.is_empty() {
            text.push(',');
        }
        text.push_str(item.as_ref());
    }
    text
}

/// Numbers of the records, by their key.
const fn numbers(records: &mut Records) -> [(&'static str, &mut u32); 14] {
    [
        ("most_kills", &mut records.most_kills),
        ("longest_streak", &mut records.longest_streak),
        ("most_bottles", &mut records.most_bottles),
        ("runs", &mut records.runs),
        ("finished", &mut records.finished),
        ("lost", &mut records.lost),
        ("jobs", &mut records.jobs),
        ("kills", &mut records.kills),
        ("deaths", &mut records.deaths),
        ("bottles", &mut records.bottles),
        ("meters", &mut records.meters),
        ("seconds", &mut records.seconds),
        ("team_level", &mut records.best_team_level),
        ("longest_run", &mut records.longest_run),
    ]
}

pub(super) fn write(saved: &Saved) -> String {
    // Without `..`, so that nobody forgets to save a new field.
    let Profile {
        level,
        district,
        condition,
        bottles,
        bought,
        perks,
        stamps,
        character,
        weapon,
        gadget,
        epitaph,
        open_levels,
        experience,
        assignments,
        active,
        postponed,
        swapped,
        seen,
        records,
    } = &saved.profile;
    let mut lines = vec![
        ("version".to_owned(), saved.version.max(VERSION).to_string()),
        ("bottles".into(), bottles.to_string()),
        ("bought".into(), list(bought)),
        ("district".into(), district.clone()),
        ("condition".into(), condition.clone()),
        ("character".into(), character.clone()),
        ("weapon".into(), weapon.clone()),
        ("gadget".into(), gadget.clone()),
        ("epitaph".into(), epitaph.clone()),
        ("open_levels".into(), open_levels.to_string()),
        ("experience".into(), experience.to_string()),
        ("active".into(), list(active)),
        ("postponed".into(), list(postponed)),
        ("swapped".into(), swapped.to_string()),
        ("seen".into(), list(seen)),
    ];
    lines.extend(level.map(|level| ("care_level".into(), level.to_string())));
    let perks = perks.iter();
    lines.extend(perks.map(|(id, level)| (format!("perk.{id}"), level.to_string())));
    let stamps = stamps.iter();
    lines.extend(stamps.map(|(id, level)| (format!("stamp.{id}"), level.to_string())));
    lines.extend(assignments.iter().map(|(id, standing)| {
        let Standing { count, steps } = standing;
        (format!("assignment.{id}"), format!("{count},{steps}"))
    }));
    let mut records = records.clone();
    lines.push(("record.level".into(), records.highest_level.to_string()));
    lines.push(("record.pension".into(), records.pension_saved.to_string()));
    let numbers = numbers(&mut records);
    lines.extend(numbers.map(|(key, number)| (format!("record.{key}"), number.to_string())));
    lines.extend(saved.unknown.iter().cloned());
    lines.push((END.into(), "true".into()));
    let mut text = String::new();
    for (key, value) in lines {
        text.push_str(&key);
        text.push_str(" = ");
        text.push_str(&value);
        text.push('\n');
    }
    text
}

/// Overwrites `target` if the text makes sense, and says whether it did.
fn set<T: FromStr>(target: &mut T, text: &str) -> bool {
    text.parse().map(|value| *target = value).is_ok()
}

fn items<T: FromIterator<String>>(text: &str) -> T {
    let items = text.split(',').map(str::trim);
    let items = items.filter(|item| !item.is_empty());
    items.map(str::to_owned).collect()
}

fn read_record(records: &mut Records, key: &str, value: &str) -> Option<bool> {
    match key {
        "level" => Some(set(&mut records.highest_level, value)),
        "pension" => Some(set(&mut records.pension_saved, value)),
        _ => {
            let mut numbers = numbers(records).into_iter();
            let (_, number) = numbers.find(|(known, _)| *known == key)?;
            Some(set(number, value))
        }
    }
}

/// Reads one line. `None` for an unknown key, and `Some(false)` for a value that makes no sense.
fn read_line(saved: &mut Saved, key: &str, value: &str) -> Option<bool> {
    let profile = &mut saved.profile;
    match key {
        "version" => return Some(set(&mut saved.version, value)),
        "bottles" => return Some(set(&mut profile.bottles, value)),
        "open_levels" => return Some(set(&mut profile.open_levels, value)),
        "experience" => return Some(set(&mut profile.experience, value)),
        "swapped" => return Some(set(&mut profile.swapped, value)),
        "care_level" => {
            profile.level = value.parse().ok();
            return Some(profile.level.is_some());
        }
        "district" => value.clone_into(&mut profile.district),
        "condition" => value.clone_into(&mut profile.condition),
        "character" => value.clone_into(&mut profile.character),
        "weapon" => value.clone_into(&mut profile.weapon),
        "gadget" => value.clone_into(&mut profile.gadget),
        "epitaph" => value.clone_into(&mut profile.epitaph),
        "bought" => profile.bought = items(value),
        "active" => profile.active = items(value),
        "seen" => profile.seen = items(value),
        "postponed" => profile.postponed = items(value),
        _ => {
            if let Some(id) = key.strip_prefix("perk.") {
                let level = profile.perks.entry(id.to_owned()).or_default();
                return Some(set(level, value));
            }
            if let Some(id) = key.strip_prefix("stamp.") {
                let level = profile.stamps.entry(id.to_owned()).or_default();
                return Some(set(level, value));
            }
            if let Some(id) = key.strip_prefix("assignment.") {
                let standing = profile.assignments.entry(id.to_owned()).or_default();
                let (count, steps) = value.split_once(',')?;
                return Some(set(&mut standing.count, count) && set(&mut standing.steps, steps));
            }
            return read_record(&mut profile.records, key.strip_prefix("record.")?, value);
        }
    }
    Some(true)
}

/// Reads as much as possible, and says whether the text is complete and makes sense.
pub(super) fn read(text: &str) -> (Saved, bool) {
    let mut saved = Saved::default();
    let mut intact = true;
    let mut ended = false;
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Some((key, value)) = line.split_once('=') else {
            intact = false;
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if key == END {
            ended = true;
            continue;
        }
        match read_line(&mut saved, key, value) {
            Some(fine) => intact &= fine,
            None => saved.unknown.push((key.to_owned(), value.to_owned())),
        }
    }
    let intact = intact && ended && saved.version > 0;
    (saved, intact)
}

/// Reads the section `game` of `settings.cfg`, where the first versions of the game kept everything.
pub(super) fn read_old(text: &str) -> Option<Profile> {
    let lines = text.lines().map(str::trim);
    let section = lines.skip_while(|line| *line != "[game]").skip(1);
    let section = section.take_while(|line| !line.starts_with('['));
    let mut profile = Profile::default();
    let mut found = false;
    for line in section {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        found |= match key.trim() {
            "care_level" => {
                profile.level = value.parse().ok();
                profile.level.is_some()
            }
            "bottles" => set(&mut profile.bottles, value),
            "open_levels" => set(&mut profile.open_levels, value),
            "unlocked" => {
                profile.bought = items(value);
                true
            }
            _ => false,
        };
    }
    found.then_some(profile)
}
