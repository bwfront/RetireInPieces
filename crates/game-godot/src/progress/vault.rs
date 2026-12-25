//! The files with the progress. It must survive crashes, full disks, and power cuts, so there is always
//! a complete file: the new one replaces the old one only after it is written, and the old one stays as
//! a backup. A damaged file is set aside, never overwritten.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

use super::format::{Saved, read, read_old, write};

const FILE: &str = "progress.cfg";
const BACKUP: &str = "progress.backup.cfg";
const DRAFT: &str = "progress.draft.cfg";
const OLD_SETTINGS: &str = "settings.cfg";
/// How many damaged files are kept.
const MOST_DAMAGED: u8 = 20;

/// Where the progress came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Origin {
    /// The first start.
    #[default]
    New,
    File,
    /// From a version of the game that kept it with the settings.
    OldSettings,
    /// The file was damaged or missing.
    Backup,
    /// The file and the backup were damaged. Some of it may be missing.
    Remains,
}

#[derive(Debug)]
pub(super) struct Vault {
    folder: PathBuf,
    /// Whether the current file may become the backup.
    is_intact: bool,
}

impl Vault {
    pub(super) fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
            is_intact: false,
        }
    }

    /// Reads a file, also when parts of it are no text. `None` when there is no such file.
    fn text(&self, name: &str) -> Option<String> {
        match fs::read(self.folder.join(name)) {
            Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            // It exists, so it must be set aside like any other damaged file.
            Err(_) => Some(String::new()),
        }
    }

    fn old_settings(&self) -> Option<Saved> {
        self.text(OLD_SETTINGS)
            .and_then(|text| read_old(&text))
            .map(Saved::new)
    }

    /// Moves a damaged file out of the way, so that someone can still have a look at it.
    fn set_aside(&self) {
        let names = (1..=MOST_DAMAGED).map(|number| format!("progress.damaged-{number}.cfg"));
        let mut free = names
            .map(|name| self.folder.join(name))
            .filter(|path| !path.exists());
        if let Some(path) = free.next() {
            // If this fails, the next save fails too and says so.
            fs::rename(self.folder.join(FILE), path).ok();
        }
    }

    pub(super) fn load(&mut self) -> (Saved, Origin) {
        let file = self.text(FILE).map(|text| read(&text));
        let backup = self.text(BACKUP).map(|text| read(&text));
        self.is_intact = matches!(file, Some((_, true)));
        if file.is_some() && !self.is_intact {
            self.set_aside();
        }
        match (file, backup) {
            (Some((saved, true)), _) => (saved, Origin::File),
            (_, Some((saved, true))) => (saved, Origin::Backup),
            (None, None) => self
                .old_settings()
                .map_or_else(Default::default, |saved| (saved, Origin::OldSettings)),
            (file, backup) => {
                let remains = file.into_iter().chain(backup).map(|(saved, _)| saved);
                let mut remains = remains.filter(|saved| *saved != Saved::default());
                let saved = remains.next().or_else(|| self.old_settings());
                (saved.unwrap_or_default(), Origin::Remains)
            }
        }
    }

    pub(super) fn store(&mut self, saved: &Saved) -> io::Result<()> {
        let path = |name| self.folder.join(name);
        let mut draft = File::create(path(DRAFT))?;
        draft.write_all(write(saved).as_bytes())?;
        // Otherwise a power cut could leave an empty file under the final name.
        draft.sync_all()?;
        drop(draft);
        if self.is_intact {
            fs::rename(path(FILE), path(BACKUP))?;
        }
        fs::rename(path(DRAFT), path(FILE))?;
        self.is_intact = true;
        Ok(())
    }
}
