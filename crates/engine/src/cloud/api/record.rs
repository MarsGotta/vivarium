//! Which folders this installation connected, and to where, kept in the app's own data. What a folder says of its copy is obeyed only
//! when it agrees: a folder copied or received from somewhere else never talks to anything by itself.

use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::cloud;
use crate::engine::Engine;
use crate::store::device::Pending;
use crate::store::put_unreadable_aside;

const FILE: &str = "cloud-copies.json";

/// The copy a folder was connected to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Noted {
    pub(super) address: String,
    pub(super) user: Option<String>,
    #[serde(default)]
    pub(super) github: bool,
}

pub(super) type Notes = BTreeMap<PathBuf, Noted>;

/// The notes in `file`, none while there is no file. One that does not parse goes aside, so that no note is written over it. Who
/// calls holds the lock of the notes, so that what goes aside is the file it read.
fn read(file: &Path) -> io::Result<Notes> {
    let bytes = match std::fs::read(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Notes::new()),
        read => read?,
    };
    if let Some(notes) = serde_json::from_slice(&bytes).noted("cloud", "notes-unreadable") {
        return Ok(notes);
    }
    put_unreadable_aside(file)?;
    Ok(Notes::new())
}

fn write(file: &Path, notes: &Notes) -> io::Result<()> {
    let folder = file.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut next = tempfile::NamedTempFile::new_in(folder)?;
    next.write_all(&serde_json::to_vec(notes)?)?;
    next.persist(file).map_err(|error| error.error)?;
    Ok(())
}

impl Engine {
    /// Keeps the notes in `folder`, for a device with no settings of the app to keep them beside: the phone's own folder,
    /// which is beside the space and never in it.
    pub fn keep_cloud_notes_in(&self, folder: &Path) {
        let folder = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
        lock(&self.cloud.inner).notes_in = Some(folder);
    }

    /// What a space is noted by. Beside the phone's folder, by its place there: iOS may move all of it on an update.
    fn named(&self, root: &Path) -> PathBuf {
        let notes_in = lock(&self.cloud.inner).notes_in.clone();
        let beside = notes_in.as_deref().and_then(Path::parent);
        let within = beside.and_then(|beside| root.strip_prefix(beside).ok());
        within.unwrap_or(root).to_path_buf()
    }

    /// Where the notes are: beside the app's settings. Without them, as in a test, they live in memory.
    fn notes_file(&self) -> Option<PathBuf> {
        if let Some(folder) = &lock(&self.cloud.inner).notes_in {
            return Some(folder.join(FILE));
        }
        let settings = self.state().library.settings.clone();
        Some(settings?.with_file_name(FILE))
    }

    fn change_notes(&self, change: impl FnOnce(&mut Notes)) {
        let file = self.notes_file();
        let mut inner = lock(&self.cloud.inner);
        if let Some(file) = file {
            // Notes that cannot be read now are not written over.
            let Some(mut notes) = read(&file).noted("cloud", "notes-not-read") else {
                return;
            };
            change(&mut notes);
            // One that cannot be written leaves the folder unconnected at the next start, which is the safe side.
            write(&file, &notes).noted("cloud", "notes-not-written");
            inner.notes = notes;
        } else {
            change(&mut inner.notes);
        }
    }

    /// The notes as they are now: the file's, or the ones in memory where there is no file.
    fn notes(&self) -> Notes {
        let file = self.notes_file();
        let inner = lock(&self.cloud.inner);
        match file {
            Some(file) => read(&file)
                .noted("cloud", "notes-not-read")
                .unwrap_or_default(),
            None => inner.notes.clone(),
        }
    }

    fn note_of(&self, root: &Path) -> Option<Noted> {
        self.notes().remove(&self.named(root))
    }

    pub(crate) fn note_copy(&self, root: &Path, copy: &crate::store::remote::Copy) {
        let noted = Noted {
            address: copy.address.clone(),
            user: copy.user(),
            github: copy.github.is_some(),
        };
        let root = self.named(root);
        self.change_notes(|notes| {
            notes.insert(root, noted);
        });
    }

    pub(super) fn forget_note(&self, root: &Path) {
        let root = self.named(root);
        self.change_notes(|notes| {
            notes.remove(&root);
        });
    }

    /// Takes the note of a folder to where the folder went.
    pub(super) fn move_note(&self, from: &Path, to: &Path) {
        let (from, to) = (self.named(from), self.named(to));
        self.change_notes(|notes| {
            if let Some(noted) = notes.remove(&from) {
                notes.insert(to, noted);
            }
        });
    }

    /// Whether another folder this installation connected uses the same account at GitHub.
    pub(super) fn account_used_beside(&self, root: &Path, login: &str) -> bool {
        let root = self.named(root);
        self.notes().iter().any(|(folder, noted)| {
            *folder != root && noted.github && noted.user.as_deref() == Some(login)
        })
    }

    /// Whether this installation ever connected the folder at `root`.
    pub(super) fn was_noted(&self, root: &Path) -> bool {
        self.note_of(root).is_some()
    }

    /// Whether this installation connected `root` to that address with that user.
    pub(super) fn noted(&self, root: &Path, noted: &Noted) -> bool {
        self.note_of(root).is_some_and(|kept| kept == *noted)
    }

    /// The unfinished download into `root`, when this installation began it: all that is shown, asked, sent or gone on with of a
    /// half-filled folder comes from here.
    pub(super) fn unfinished(&self, root: &Path) -> Option<Pending> {
        cloud::pending_download_if(root, |pending| {
            let said = Noted {
                address: pending.address.clone(),
                user: pending.user.clone(),
                github: pending.github,
            };
            self.noted(root, &said)
        })
    }

    /// The copy of the space at `root`, when the folder says one and this installation connected it.
    pub(super) fn connected(&self, root: &Path) -> Option<cloud::Settings> {
        cloud::settings(root).filter(|settings| {
            let said = Noted {
                address: settings.address.clone(),
                user: settings.user.clone(),
                github: settings.github,
            };
            self.noted(root, &said)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::store::remote;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn notes_that_do_not_read_go_aside_and_new_ones_begin() -> Tested {
        let (events, _heard) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
        let folder = tempfile::tempdir()?;
        engine.keep_cloud_notes_in(folder.path());
        let copy = |address: &str| remote::Copy {
            address: address.to_owned(),
            auth: None,
            github: None,
        };
        let (one, two) = (folder.path().join("one"), folder.path().join("two"));
        // Cut short, as by a full disk; twice over, so the second never goes over the first.
        for broken in ["{\"/one\":", "{\"/two\":"] {
            fs::write(folder.path().join(FILE), broken)?;
            assert!(!engine.was_noted(&one));
            engine.note_copy(&two, &copy("https://two.example"));
            assert!(engine.was_noted(&two));
        }

        let mut kept = Vec::new();
        for entry in fs::read_dir(folder.path())? {
            let path = entry?.path();
            if path.file_name() != Some(FILE.as_ref()) {
                kept.push(fs::read_to_string(path)?);
            }
        }
        kept.sort();
        assert_eq!(kept, ["{\"/one\":", "{\"/two\":"]);
        Ok(())
    }
}
