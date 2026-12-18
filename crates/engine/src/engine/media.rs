//! The pictures, sounds and films of a document: copying one in beside the file that shows it, and
//! reading one back for the screen.
//!
//! A file's media live in a folder beside it with the same stem (`semilla.md` has `semilla.assets/`).
//! Files are copied in, never moved, through the store's create, which never replaces a file. What
//! the screen may be shown is only a media file inside the open space, never a hidden folder such
//! as `.vivarium/` or `.git/`; the engine answers for it, the interface never reads a path.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path};

use vivarium_core::{
    MAX_MEDIA_BYTES, MediaRefusal, assets_folder, check_import, is_showable, mime_type,
    numbered_name, safe_name,
};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::store::{self, Directory};
use crate::{space, tree};

/// The most that one answer carries when the screen asks for a part of a file: a player asks again
/// for the next part as it plays.
const SLICE: u64 = 8 * 1024 * 1024;

/// How many names a file is tried under before the copy gives up.
const ATTEMPTS: u32 = 1000;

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

impl Engine {
    /// Copies a picture, sound or film in beside the Markdown file that will show it, and returns where it
    /// went: its path relative to that file, as a link in the file writes it (`semilla.assets/portrait.jpg`).
    ///
    /// `work_id` names the work the owner is in; none means the owner is a document of the space
    /// itself, such as the practice guide, and its path is relative to the space. The owner is a
    /// Markdown file that exists and is not a branch: branches are prose only. The name is the
    /// original one made of lowercase letters, digits and hyphens, with `-2`, `-3` when it is
    /// taken. Nothing is replaced and the owner is not edited: the interface does that with the
    /// text the author saves.
    ///
    /// # Errors
    /// When the app was not launched on a space, the owner is not a file it can hold media for, the
    /// file is not a format shown, is empty or is over 50 MB, or the folder does not let it be written.
    pub fn import_media(
        &self,
        work_id: Option<&str>,
        owner: &str,
        file_name: &str,
        bytes: &[u8],
    ) -> Result<String, EngineError> {
        check_import(file_name, bytes.len()).map_err(refusal)?;
        let name = safe_name(file_name).ok_or(EngineError::MediaUnsupported)?;
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let base = match work_id {
            Some(id) => state.work(id)?,
            None => root.clone(),
        };
        let directory = Directory::open(&base)?;
        let folder = self.owner_folder(&directory, &root, work_id.is_some(), owner)?;
        let _files = store::review::lock_at(&directory)?;
        copy_in(&mut state.store, &directory, &folder, &name, bytes)
    }

    /// The media folder of an owner file, when it can hold media: a Markdown file that exists below visible
    /// folders and is no branch, and in a space, no file of a work.
    fn owner_folder(
        &self,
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
        if in_work {
            self.refuse_branch(directory, owner)?;
        } else if first_part(owner).is_some_and(|part| space::work_dir(space_root, part).is_some())
        {
            return Err(invalid());
        }
        Ok(folder)
    }

    /// Branches keep prose only: a branch file is refused, a note beside the branches is not.
    fn refuse_branch(&self, directory: &Directory, owner: &str) -> Result<(), EngineError> {
        if !owner.starts_with("branches/") {
            return Ok(());
        }
        let kit = self.work_kit(directory.path());
        let is_node = |id: &str| id == owner;
        let in_tree = tree::scan_open(directory, &kit)
            .iter()
            .any(|node| is_node(&node.id))
            || tree::scan_archived(directory, &kit)
                .iter()
                .any(|node| is_node(&node.id));
        if in_tree || !tree::is_notes(owner) {
            return Err(EngineError::MediaInBranch);
        }
        Ok(())
    }

    /// A part of a media file of the open space, for the screen to show: `path` is relative to the
    /// space. Only a media file below visible folders is shown, never a link out of the space.
    /// `range` is the first and last byte a player asked for; none sends the whole file.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the path is no media file inside it.
    pub fn media_slice(
        &self,
        path: &str,
        range: Option<(u64, Option<u64>)>,
    ) -> Result<MediaSlice, EngineError> {
        let not_found = || EngineError::NotFound(path.to_owned());
        if !is_showable(path) {
            return Err(not_found());
        }
        let root = lock(&self.state).root()?.to_path_buf();
        let mut file = Directory::open(&root)?
            .open_regular(Path::new(path))
            .map_err(|_| not_found())?;
        let total = file.metadata()?.len();
        let (start, end) = window(range, total).ok_or_else(not_found)?;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = Vec::new();
        file.take(end - start).read_to_end(&mut bytes)?;
        Ok(MediaSlice {
            mime: mime_type(path),
            total,
            start,
            bytes,
        })
    }
}

/// The first and one past the last byte to send, or none when the range is outside the file.
fn window(range: Option<(u64, Option<u64>)>, total: u64) -> Option<(u64, u64)> {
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
pub(super) fn copy_in(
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
fn place(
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

fn first_part(path: &str) -> Option<&str> {
    path.split('/').next().filter(|_| path.contains('/'))
}

fn link_path(folder: &str, name: &str) -> String {
    let folder = folder.rsplit('/').next().unwrap_or(folder);
    format!("{folder}/{name}")
}

pub(super) fn refusal(refused: MediaRefusal) -> EngineError {
    match refused {
        MediaRefusal::Heic => EngineError::MediaHeic,
        MediaRefusal::TooBig => EngineError::MediaTooBig,
        MediaRefusal::Unsupported | MediaRefusal::Nameless => EngineError::MediaUnsupported,
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;

    #[test]
    fn a_request_with_no_range_gets_the_whole_file_up_to_what_an_import_takes() {
        let total = MAX_MEDIA_BYTES as u64;
        assert_eq!(window(None, total), Some((0, total)));
        assert_eq!(window(None, 10), Some((0, 10)));
    }

    #[test]
    fn a_larger_file_is_sent_a_slice_at_a_time_even_with_no_range() {
        let total = MAX_MEDIA_BYTES as u64 + 1;
        assert_eq!(window(None, total), Some((0, SLICE)));
        assert_eq!(window(Some((SLICE, None)), total), Some((SLICE, 2 * SLICE)));
    }
}
