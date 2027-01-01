//! The pictures, sounds and films of a document: copying one in beside the file that shows it, and
//! reading one back for the screen.
//!
//! A file's media live in a folder beside it with the same stem (`semilla.md` has `semilla.assets/`).
//! Files are copied in, never moved, through the store's create, which never replaces a file. What
//! the screen may be shown is only a media file inside the open space, never a hidden folder such
//! as `.vivarium/` or `.git/`; the engine answers for it, the interface never reads a path.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use vivarium_core::{check_attachment, check_import, is_showable, mime_type, safe_name};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::{self, Directory};
use crate::writing::media::{MediaSlice, copy_in, link_path, owner_folder, refusal, window};

impl Engine {
    /// Copies a picture, sound or film in beside the Markdown file that will show it, and returns where it
    /// went: its path relative to that file, as a link in the file writes it (`semilla.assets/portrait.jpg`).
    ///
    /// `work_id` names the work the owner is in; none means the owner is a document of the space
    /// itself, such as the practice guide, and its path is relative to the space. The owner is a
    /// Markdown file that exists: a branch too, whose pictures stay behind when it is published. The name is the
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
        self.copy_beside(work_id, owner, file_name, bytes)
    }

    /// Copies a file of any format in beside the Markdown file that will link to it, as `import_media`
    /// does, with the same size cap. The file is only kept there: it is never run, opened or shown.
    ///
    /// # Errors
    /// As `import_media`, but any format is taken except Markdown.
    pub fn import_attachment(
        &self,
        work_id: Option<&str>,
        owner: &str,
        file_name: &str,
        bytes: &[u8],
    ) -> Result<String, EngineError> {
        check_attachment(file_name, bytes.len()).map_err(refusal)?;
        self.copy_beside(work_id, owner, file_name, bytes)
    }

    /// How much an attached file weighs: `link` is the path a document writes to a file of its own
    /// folder (`semilla.assets/plan.pdf`).
    ///
    /// # Errors
    /// When the link is not to a file of that folder, or there is no such file.
    pub fn attachment_size(
        &self,
        work_id: Option<&str>,
        owner: &str,
        link: &str,
    ) -> Result<u64, EngineError> {
        let not_found = || EngineError::NotFound(link.to_owned());
        let state = self.state();
        let root = state.root()?.to_path_buf();
        let base = match work_id {
            Some(id) => state.work(id)?,
            None => root.clone(),
        };
        let directory = Directory::open(&base)?;
        let folder = owner_folder(&directory, &root, work_id.is_some(), owner)?;
        let name = link
            .strip_prefix(&link_path(&folder, ""))
            .filter(|name| !name.contains(['/', '\\']) && !name.starts_with('.'))
            .ok_or_else(not_found)?;
        let file = directory
            .open_regular(&Path::new(&folder).join(name))
            .map_err(|_| not_found())?;
        Ok(file.metadata()?.len())
    }

    fn copy_beside(
        &self,
        work_id: Option<&str>,
        owner: &str,
        file_name: &str,
        bytes: &[u8],
    ) -> Result<String, EngineError> {
        let name = safe_name(file_name).ok_or(EngineError::MediaUnsupported)?;
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let base = match work_id {
            Some(id) => state.work(id)?,
            None => root.clone(),
        };
        let directory = Directory::open(&base)?;
        let folder = owner_folder(&directory, &root, work_id.is_some(), owner)?;
        let _files = store::review::lock_at(&directory)?;
        copy_in(&mut state.store, &directory, &folder, &name, bytes)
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
        let root = self.state().root()?.to_path_buf();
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

#[cfg(test)]
mod window_tests {

    use crate::writing::media::{SLICE, window};
    use vivarium_core::MAX_MEDIA_BYTES;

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
