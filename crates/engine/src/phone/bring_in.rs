//! Bringing a folder in from the phone: the Mac's half (`serve_phone_bring_in`, which answers each step with the very engine
//! functions the desktop's bring-in commands call) and the phone's half (the copy of the folder the author picked in Files, and
//! the steps it asks the Mac).
//!
//! The phone copies the picked folder into its own author space, one file at a time through the store, as a folder to bring in
//! where the desktop expects one: a folder of the space. It is put together in the phone's own hidden folder first and moved into
//! place whole, so a copy cut off halfway never travels. Nothing in the picked folder is changed, moved or deleted; no link is
//! followed (each component is opened without following one); the name in the space is the picked folder's own name, never a
//! title; and a folder that is more than the phone and the Mac send each other is refused before anything of it is copied. The
//! bringing in itself runs on the Mac, whose engine does each step and whose result reaches the phone by a sync: the phone never
//! converts a file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use vivarium_core::normalize_name;

use crate::base::error::EngineError;
use crate::phone::host::bring_in::{Asking, BringInReply};
use crate::phone::rounds::{MAX_FILES, MAX_INBOX, travels};
use crate::store::layout::MAX_FILE;
use crate::store::{self, Directory, WriteError};
use crate::team::payload::ReviewStage;

/// Where the phone puts a copy together before it moves it into the space: hidden, and never sent to the Mac.
pub(crate) const STAGING: &str = ".vivarium/phone/bring-in";

/// The phone's note of where each copied folder came from, as the screen names it («iCloud Drive › tidewater»).
pub(crate) const BROUGHT: &str = ".vivarium/phone/brought.json";

/// How many names a copy tries when the picked folder's own is taken: `tidewater`, `tidewater-2`…
pub(crate) const NAMES: u32 = 20;

/// The most characters of the note of where a folder came from.
pub(crate) const SHOWN: usize = 200;

/// A proposal a phone asked for: the phone's id and how it stands.
#[derive(Debug, Clone, Default)]
pub(crate) struct Asked {
    pub(crate) id: String,
    pub(crate) asking: Asking,
}

/// The proposals phones asked for, by the space and the folder. A run outlives the request that started it: the phone reads how
/// it stands with the folder's view.
pub(crate) type Proposals = Mutex<BTreeMap<(PathBuf, String), Asked>>;

pub(crate) fn value<T: Serialize>(payload: &T) -> Result<serde_json::Value, EngineError> {
    serde_json::to_value(payload).map_err(|error| EngineError::Io(error.to_string()))
}

/// The word the phone is told for a refusal, and what the engine said.
pub(crate) fn refusal(error: &EngineError) -> BringInReply {
    BringInReply::Refused {
        reason: error.phone_word().to_owned(),
        detail: error.to_string(),
    }
}

/// How a run ended, in the desktop's word for it.
pub(crate) fn stage_word(stage: ReviewStage) -> String {
    serde_json::to_value(stage)
        .ok()
        .and_then(|word| word.as_str().map(str::to_owned))
        .unwrap_or_else(|| "error".to_owned())
}

pub(crate) fn asked_as(id: &str, asking: Asking) -> Asked {
    Asked {
        id: id.to_owned(),
        asking,
    }
}

/// Why a file of the picked folder was not copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LeftWhy {
    /// It is bigger than a file that travels to the Mac.
    TooBig,
    /// It is in iCloud and not on this device yet.
    NotDownloaded,
    /// Another one beside it has the same name but for case or accents, and they cannot be together on the Mac.
    SameName,
    /// It could not be read, or its path is not one that travels.
    Unreadable,
}

/// A file of the picked folder that stayed where it is and was not copied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftFile {
    /// The file, relative to the picked folder.
    pub path: String,
    /// Why.
    pub why: LeftWhy,
}

/// What a copy of a picked folder came to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopiedFolder {
    /// The folder's name in the author space, which the bringing in knows it by.
    pub folder: String,
    /// How many files were copied.
    pub copied: u32,
    /// The files that were not, and why.
    pub left: Vec<LeftFile>,
}

/// The files of the picked folder that will be copied, and those that will not.
#[derive(Debug, Default)]
pub(crate) struct Listing {
    /// The folder's name in the space, which every path that travels starts with.
    pub(crate) folder: String,
    pub(crate) files: Vec<String>,
    bytes: u64,
    pub(crate) left: Vec<LeftFile>,
}

impl Listing {
    pub(crate) fn leave(&mut self, path: &Path, why: LeftWhy) {
        self.left.push(LeftFile {
            path: path.to_string_lossy().into_owned(),
            why,
        });
    }

    /// Takes one regular file of the picked folder, or says why not.
    fn take(&mut self, picked: &Directory, path: &Path) {
        let travelling = Path::new(&self.folder).join(path);
        let size = picked
            .open_regular(path)
            .and_then(|file| file.metadata())
            .map(|meta| meta.len());
        match size {
            Err(_) => self.leave(path, LeftWhy::Unreadable),
            Ok(_) if !travelling.to_str().is_some_and(travels) => {
                self.leave(path, LeftWhy::Unreadable);
            }
            Ok(size) if size > MAX_FILE => self.leave(path, LeftWhy::TooBig),
            Ok(size) => {
                self.bytes += size;
                self.files.push(path.to_string_lossy().into_owned());
            }
        }
    }
}

/// The spaces a folder is being copied into now: a space takes one copy at a time.
pub(crate) static COPYING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

pub(crate) fn copying() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    COPYING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A copy under way into one space; the space takes another when it ends.
pub(crate) struct OneCopy(PathBuf);

impl Drop for OneCopy {
    fn drop(&mut self) {
        copying().remove(&self.0);
    }
}

/// The space's one copy, or a refusal while another runs.
pub(crate) fn one_copy(root: &Path) -> Result<OneCopy, EngineError> {
    if copying().insert(root.to_path_buf()) {
        Ok(OneCopy(root.to_path_buf()))
    } else {
        Err(EngineError::Invalid(
            "a folder is already being copied in".to_owned(),
        ))
    }
}

/// The name the copy takes in the space: the picked folder's own, or the next free one.
pub(crate) fn destination(root: &Path, source: &Path) -> Result<String, EngineError> {
    free_name(root, &picked_name(source)?).ok_or(EngineError::FolderTaken)
}

/// The name iCloud gives a file that is not on the device yet (`.parte-1.md.icloud`), as the file's own name.
pub(crate) fn not_downloaded(name: &str) -> Option<&str> {
    name.strip_prefix('.')?.strip_suffix(".icloud")
}

/// Lists the regular files and real folders below `folder` of the picked folder; links and hidden files are passed by.
pub(crate) fn walk(
    picked: &Directory,
    folder: &Path,
    listing: &mut Listing,
) -> std::io::Result<()> {
    let mut entries = picked.entries(folder)?;
    entries.sort();
    let mut names = BTreeSet::new();
    for (name, is_dir) in entries {
        let Some(name) = name.to_str() else { continue };
        if !names.insert(normalize_name(name)) {
            listing.leave(&folder.join(name), LeftWhy::SameName);
        } else if let Some(waiting) = not_downloaded(name) {
            listing.leave(&folder.join(waiting), LeftWhy::NotDownloaded);
        } else if name.starts_with('.') {
            continue;
        } else if is_dir {
            walk(picked, &folder.join(name), listing)?;
        } else {
            listing.take(picked, &folder.join(name));
        }
    }
    Ok(())
}

/// How many files the author space holds that travel.
pub(crate) fn held(space: &Directory, folder: &Path) -> std::io::Result<usize> {
    let mut count = 0;
    for (name, is_dir) in space.entries(folder)? {
        if name.to_str().is_none_or(|name| name.starts_with('.')) {
            continue;
        }
        count += if is_dir {
            held(space, &folder.join(name))?
        } else {
            1
        };
    }
    Ok(count)
}

/// Refuses a folder that is more than the phone and the Mac send each other, before anything of it is copied: half a folder would
/// be brought in as if it were whole.
pub(crate) fn travels_whole(root: &Path, listing: &Listing) -> Result<(), EngineError> {
    let files = listing.files.len() + held(&Directory::open(root)?, Path::new(""))?;
    if listing.bytes > MAX_INBOX || files > MAX_FILES {
        return Err(EngineError::FolderTooBig {
            bytes: listing.bytes,
            files,
            most_bytes: MAX_INBOX,
            most_files: MAX_FILES,
        });
    }
    Ok(())
}

/// The picked folder's own name, when it is one a folder of the space may have.
pub(crate) fn picked_name(source: &Path) -> Result<String, EngineError> {
    source
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.starts_with('.') && travels(name))
        .map(str::to_owned)
        .ok_or_else(|| EngineError::Invalid("the picked folder has no name to keep".to_owned()))
}

/// The first name the space has nothing under: the folder's own, then with `-2`, `-3`…
pub(crate) fn free_name(space: &Path, wanted: &str) -> Option<String> {
    let space = Directory::open(space).ok()?;
    let free = |name: &Path| space.has_name(name).is_ok_and(|taken| !taken);
    (1..=NAMES)
        .map(|n| {
            if n == 1 {
                wanted.to_owned()
            } else {
                format!("{wanted}-{n}")
            }
        })
        .find(|name| travels(name) && free(Path::new(name)) && free(&Path::new(STAGING).join(name)))
}

/// Removes, through the store, what an earlier copy left in the phone's hidden folder.
pub(crate) fn clear(store: &mut store::Store, folder: &Path) -> Result<(), EngineError> {
    let Ok(listed) = Directory::open(folder) else {
        return Ok(());
    };
    for (name, is_dir) in listed.entries(Path::new(""))? {
        let path = folder.join(&name);
        if is_dir {
            clear(store, &path)?;
            continue;
        }
        let held = listed.read(Path::new(&name))?;
        match store.remove(&path, &store::hash(&held)) {
            Ok(()) | Err(WriteError::Changed) => {}
            Err(WriteError::Io(error)) => return Err(error.into()),
        }
    }
    store::remove_empty_dir(folder)?;
    Ok(())
}

/// What there is to copy of the picked folder; a folder that cannot travel whole is refused.
pub(crate) fn listed(
    root: &Path,
    picked: &Directory,
    folder: &str,
) -> Result<Listing, EngineError> {
    let mut listing = Listing {
        folder: folder.to_owned(),
        ..Listing::default()
    };
    walk(picked, Path::new(""), &mut listing)?;
    travels_whole(root, &listing)?;
    Ok(listing)
}
