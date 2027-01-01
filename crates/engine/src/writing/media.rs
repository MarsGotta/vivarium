//! The pictures, sounds and films of a document: copying one in beside the file that shows it, and
//! reading one back for the screen.
//!
//! A file's media live in a folder beside it with the same stem (`semilla.md` has `semilla.assets/`).
//! Files are copied in, never moved, through the store's create, which never replaces a file. What
//! the screen may be shown is only a media file inside the open space, never a hidden folder such
//! as `.vivarium/` or `.git/`; the engine answers for it, the interface never reads a path.

use std::path::{Component, Path};

use vivarium_core::{MAX_MEDIA_BYTES, MediaRefusal, assets_folder, numbered_name};

use crate::base::error::EngineError;
use crate::store::{self, Directory, layout};

/// The most that one answer carries when the screen asks for a part of a file: a player asks again
/// for the next part as it plays.
pub(crate) const SLICE: u64 = 8 * 1024 * 1024;

/// How many names a file is tried under before the copy gives up.
pub(crate) const ATTEMPTS: u32 = 1000;

/// A part of a media file, with what a player needs to know about the whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSlice {
    /// The type of the file, from its extension.
    pub mime: &'static str,
    /// The size of the whole file.
    pub total: u64,
    /// Where in the file this part starts.
    pub start: u64,
    /// The bytes of this part.
    pub bytes: Vec<u8>,
}

/// The media folder of an owner file, when it can hold media: a Markdown file that exists below visible
/// folders and, in a space, no file of a work.
pub(crate) fn owner_folder(
    directory: &Directory,
    space_root: &Path,
    in_work: bool,
    owner: &str,
) -> Result<String, EngineError> {
    let invalid = || EngineError::Invalid("not a document that holds media".to_owned());
    let path = Path::new(owner);
    let plain = path.components().all(|part| {
        matches!(part, Component::Normal(name) if name.to_str().is_some_and(|name| !name.starts_with('.')))
    });
    let folder = assets_folder(owner).filter(|_| plain).ok_or_else(invalid)?;
    directory
        .open_regular(path)
        .map_err(|_| EngineError::NotFound(owner.to_owned()))?;
    if !in_work
        && first_part(owner).is_some_and(|part| layout::work_dir(space_root, part).is_some())
    {
        return Err(invalid());
    }
    Ok(folder)
}

/// The first and one past the last byte to send, or none when the range is outside the file.
pub(crate) fn window(range: Option<(u64, Option<u64>)>, total: u64) -> Option<(u64, u64)> {
    // A request with no range gets the whole file up to what an import takes; a file put there by hand that is larger
    // is sent a slice at a time, as a player asks for it.
    let Some((start, last)) =
        range.or_else(|| (total > MAX_MEDIA_BYTES as u64).then_some((0, None)))
    else {
        return Some((0, total));
    };
    if start >= total {
        return None;
    }
    let end = last.map_or(total, |last| last.saturating_add(1).min(total));
    Some((start, end.min(start.saturating_add(SLICE)).max(start + 1)))
}

/// Copies the bytes into the media folder under the first free name, and returns the link's path.
pub(crate) fn copy_in(
    store: &mut store::Store,
    directory: &Directory,
    folder: &str,
    (stem, extension): &(String, String),
    bytes: &[u8],
) -> Result<String, EngineError> {
    for attempt in 1..=ATTEMPTS {
        let name = numbered_name(stem, extension, attempt);
        if place(store, directory, &Path::new(folder).join(&name), bytes)? {
            return Ok(link_path(folder, &name));
        }
    }
    Err(EngineError::Invalid("no free name for the file".to_owned()))
}

/// Puts the bytes at a path where nothing is yet: false when the name is taken.
pub(crate) fn place(
    store: &mut store::Store,
    directory: &Directory,
    path: &Path,
    bytes: &[u8],
) -> Result<bool, EngineError> {
    match store.create_inside(directory, path, bytes, true) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn first_part(path: &str) -> Option<&str> {
    path.split('/').next().filter(|_| path.contains('/'))
}

pub(crate) fn link_path(folder: &str, name: &str) -> String {
    let folder = folder.rsplit('/').next().unwrap_or(folder);
    format!("{folder}/{name}")
}

pub(crate) fn refusal(refused: MediaRefusal) -> EngineError {
    match refused {
        MediaRefusal::Heic => EngineError::MediaHeic,
        MediaRefusal::TooBig => EngineError::MediaTooBig,
        MediaRefusal::Unsupported | MediaRefusal::Nameless => EngineError::MediaUnsupported,
    }
}
