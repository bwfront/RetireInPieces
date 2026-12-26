use std::error::Error;
use std::fs;
use std::path::PathBuf;

use game_data::Balance;
use game_sim::{Profile, Records, Standing};

use super::format::{Saved, read, read_old, write};
use super::vault::{Origin, Vault};

type TestResult = Result<(), Box<dyn Error>>;

/// A profile in which nothing has its default value.
fn veteran() -> Profile {
    let ids = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
    Profile {
        level: Some(4),
        district: "estate".into(),
        condition: "full_moon".into(),
        bottles: 321,
        bought: ids(&["bowling", "crutches"]).into_iter().collect(),
        perks: [("goody_bag".to_owned(), 2), ("elbows".to_owned(), 1)].into(),
        stamps: [("grandma".to_owned(), 3)].into(),
        character: "grandma".into(),
        weapon: "bowling".into(),
        gadget: "cuckoo_clock".into(),
        epitaph: "queue".into(),
        open_levels: 6,
        experience: 1234,
        assignments: [("first_trip".to_owned(), Standing { count: 3, steps: 1 })].into(),
        active: ids(&["small_change", "open_house"]),
        postponed: ids(&["bungee"]),
        swapped: true,
        seen: ["goody_bag:2".to_owned()].into(),
        records: Records {
            highest_level: 5,
            best_team_level: 14,
            longest_run: 1500,
            most_kills: 1,
            longest_streak: 2,
            most_bottles: 3,
            runs: 4,
            finished: 5,
            lost: 7,
            jobs: 8,
            kills: 9,
            deaths: 10,
            bottles: 11,
            meters: 12,
            seconds: 13,
            pension_saved: 9_000_000_000,
        },
    }
}

/// An empty folder that is gone after the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Result<Self, std::io::Error> {
        let path = std::env::temp_dir().join(format!("retire-{name}-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    fn vault(&self) -> Vault {
        Vault::new(&self.0)
    }

    fn files(&self, part: &str) -> Result<usize, std::io::Error> {
        let mut count = 0;
        for entry in fs::read_dir(&self.0)? {
            count += usize::from(entry?.file_name().to_string_lossy().contains(part));
        }
        Ok(count)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn everything_comes_back() {
    for profile in [Profile::default(), veteran()] {
        let text = write(&Saved::new(profile.clone()));
        let (saved, intact) = read(&text);
        assert!(intact, "{text}");
        assert_eq!(saved.profile, profile);
    }
}

#[test]
fn missing_and_unknown_fields_are_fine() {
    let text = "version = 7\nbottles = 5\nhat = fedora\nrecord.naps = 3\nend = true\n";
    let (saved, intact) = read(text);
    assert!(intact);
    assert_eq!(saved.profile.bottles, 5);
    assert_eq!(saved.profile.experience, 0);
    // A newer version of the game finds its fields again.
    let again = write(&saved);
    for line in ["version = 7", "hat = fedora", "record.naps = 3"] {
        assert!(again.contains(line), "{line}");
    }
}

#[test]
fn damage_is_noticed() {
    let text = write(&Saved::new(veteran()));
    let half = text.get(..text.len() / 2).unwrap_or_default();
    let garbled = text.replace("bottles = 321", "bottles = 3x1");
    for broken in ["", half, garbled.as_str(), "\0\0\0\0"] {
        assert!(!read(broken).1, "{broken}");
    }
    assert_eq!(
        read(&garbled).0.profile.experience,
        1234,
        "the rest is fine"
    );
}

#[test]
fn old_settings_are_taken_over() -> TestResult {
    let text = "[sound]\n\nbottles=\"9\"\n\n[game]\n\ncare_level=\"3\"\nbottles=\"140\"\n\
                unlocked=\"bowling,garden_gnome\"\nopen_levels=\"5\"\n\n[video]\n\nbottles=\"8\"\n";
    let folder = Folder::new("old")?;
    fs::write(folder.0.join("settings.cfg"), text)?;
    let mut vault = folder.vault();
    let (saved, origin) = vault.load();
    assert_eq!(origin, Origin::OldSettings);
    let profile = &saved.profile;
    assert_eq!((profile.level, profile.open_levels), (Some(3), 5));
    assert_eq!((profile.bottles, profile.bought.len()), (140, 2));
    vault.store(&saved)?;
    assert_eq!(
        folder.vault().load(),
        (read(&write(&saved)).0, Origin::File)
    );
    assert_eq!(read_old("[sound]\nvolume=1\n"), None);
    Ok(())
}

#[test]
fn a_damaged_file_never_costs_the_progress() -> TestResult {
    let folder = Folder::new("damaged")?;
    let mut vault = folder.vault();
    assert_eq!(vault.load().1, Origin::New);
    let mut profile = veteran();
    vault.store(&Saved::new(profile.clone()))?;
    profile.bottles += 100;
    vault.store(&Saved::new(profile))?;
    let main = folder.0.join("progress.cfg");
    let good = fs::read_to_string(&main)?;

    fs::write(&main, "\0\0\0")?;
    let mut vault = folder.vault();
    let (saved, origin) = vault.load();
    assert_eq!((saved.profile.bottles, origin), (321, Origin::Backup));
    assert_eq!(
        folder.files("damaged-")?,
        1,
        "someone may want to look at it"
    );
    vault.store(&saved)?;
    assert_eq!(folder.vault().load().1, Origin::File);

    // Both files damaged: at least the readable part survives.
    let half = good.get(..good.len() / 2).ok_or("too short")?;
    fs::write(&main, half)?;
    fs::write(folder.0.join("progress.backup.cfg"), "")?;
    let (saved, origin) = folder.vault().load();
    assert_eq!((saved.profile.bottles, origin), (421, Origin::Remains));

    // The game was closed between two steps of saving.
    fs::write(folder.0.join("progress.backup.cfg"), &good)?;
    assert_eq!(folder.vault().load().1, Origin::Backup);
    Ok(())
}

/// The texts of a key, several for plurals.
fn texts(file: &str, key: &str) -> Vec<String> {
    let start = format!("msgid \"{key}\"");
    let mut entries = file.split("\n\n");
    let entry = entries.find(|entry| entry.lines().any(|line| line == start));
    let lines = entry.unwrap_or_default().lines();
    let lines = lines.filter(|line| line.starts_with("msgstr"));
    lines.map(str::to_owned).collect()
}

/// These keys are put together from IDs, so the guard cannot see them. Every number in the data must
/// be in the text, or players would not know about a drawback.
#[test]
fn people_perks_and_assignments_explain_themselves() -> TestResult {
    let balance = Balance::builtin()?;
    let mut keys: Vec<(String, Vec<&str>)> = Vec::new();
    for character in &balance.characters {
        let numbers = character.effect.numbers().into_iter().map(|(name, _)| name);
        keys.push((format!("character.{}", character.id), vec![]));
        keys.push((format!("character.{}.text", character.id), vec![]));
        keys.push((
            format!("character.{}.effect", character.id),
            numbers.collect(),
        ));
    }
    for perk in &balance.perks.list {
        keys.push((format!("perk.{}", perk.id), vec![]));
        let numbers = perk.effect.numbers().into_iter().map(|(name, _)| name);
        keys.push((format!("perk.{}.effect", perk.id), numbers.collect()));
    }
    for assignment in &balance.assignments.list {
        let numbers = assignment.numbers().into_iter().map(|(name, _)| name);
        let numbers = numbers.chain(["n"]).collect();
        keys.push((format!("assignment.{}", assignment.id), vec![]));
        keys.push((format!("assignment.{}.text", assignment.id), numbers));
    }
    for rank in &balance.career.ranks {
        keys.push((format!("rank.{}", rank.id), vec![]));
        let epitaph = rank.epitaph.iter();
        keys.extend(epitaph.map(|id| (format!("epitaph.{id}"), vec![])));
    }
    for file in [
        include_str!("../../../../godot/translations/en.po"),
        include_str!("../../../../godot/translations/de.po"),
    ] {
        for (key, numbers) in &keys {
            let texts = texts(file, key);
            let plural = texts.last().ok_or_else(|| format!("{key} is missing"))?;
            for name in numbers {
                let is_named = plural.contains(&format!("{{{name}}}"));
                assert!(is_named, "{key} does not mention {name}");
            }
            let wanted = plural.matches('{').count();
            assert_eq!(wanted, numbers.len(), "{key} has a placeholder too many");
        }
    }
    Ok(())
}
