//! The header image of a part: one picture above the part's text, kept in the part's own front matter
//! (`x-vivarium-cover` and `x-vivarium-cover-alt`) with the file beside the part in `<part-stem>.assets/`.
//!
//! The part's text stays prose only: the picture is no block of it, and changing it never touches the text, so
//! it is allowed on an approved, scheduled or published part too. Pictures only, with the limits every media file has.

use std::io::Read;
use std::path::{Path, PathBuf};

use vivarium_core::{
    MAX_MEDIA_BYTES, assets_folder, check_header_image, part_cover, safe_name, shows_as_header,
    with_part_cover, with_part_cover_alt,
};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::Directory;
use crate::tree;
use crate::writing::media::{copy_in, refusal};
use crate::writing::payload::{PartCoverReceipt, PartCoverView};

impl Engine {
    /// Copies a picture in beside a part, in `<part-stem>.assets/`, and returns its path relative to the part. Only a JPG, PNG, GIF, WebP or HEIC
    /// picture, kept as it is: anything else, an empty file or one over 50 MB is refused. The part is not edited; `set_part_cover` does that.
    ///
    /// # Errors
    /// When the branch is not a branch of the open work, the file is not a picture shown, or the folder does not let it be written.
    pub fn import_part_cover(
        &self,
        work_id: &str,
        branch_id: &str,
        file_name: &str,
        bytes: &[u8],
    ) -> Result<String, EngineError> {
        check_header_image(file_name, bytes.len()).map_err(refusal)?;
        let name = safe_name(file_name).ok_or(EngineError::MediaUnsupported)?;
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let nodes = tree::scan_open(directory, &self.work_kit(directory.path()));
        if !nodes.iter().any(|node| node.id == branch_id) {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        directory
            .open_regular(Path::new(branch_id))
            .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
        let folder = assets_folder(branch_id)
            .ok_or_else(|| EngineError::Invalid("not a part's file".to_owned()))?;
        copy_in(&mut state.store, directory, &folder, &name, bytes)
    }

    /// Does what `import_part_cover` does with a picture the app holds in a folder of its own, at `source`, as the phone's pickers
    /// leave it: its size is asked first, so one over 50 MB is refused before it is read.
    ///
    /// # Errors
    /// As `import_part_cover`, and when `source` is not a plain file that can be read.
    pub fn import_part_cover_file(
        &self,
        work_id: &str,
        branch_id: &str,
        file_name: &str,
        source: &Path,
    ) -> Result<String, EngineError> {
        let missing = || EngineError::NotFound(file_name.to_owned());
        let folder = source.parent().ok_or_else(missing)?;
        let name = source.file_name().ok_or_else(missing)?;
        let file = Directory::open(folder)?
            .open_regular(Path::new(name))
            .map_err(|_| missing())?;
        let length = usize::try_from(file.metadata()?.len()).unwrap_or(usize::MAX);
        check_header_image(file_name, length).map_err(refusal)?;
        let mut bytes = Vec::with_capacity(length);
        file.take(MAX_MEDIA_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        self.import_part_cover(work_id, branch_id, file_name, &bytes)
    }

    /// Sets the header image of the open part to a picture already copied in beside it (`path`, relative to the part), or takes it away
    /// when `path` is `None`: the file stays in its folder and in the versions. Only the front matter changes; the text is never touched,
    /// so a part that is approved, scheduled or published takes it too.
    ///
    /// # Errors
    /// When the part is not the open one, its file changed outside since it was read, the path is not a picture in the part's own
    /// folder, or the folder does not let the file be written.
    pub fn set_part_cover(
        &self,
        work_id: &str,
        branch_id: &str,
        path: Option<&str>,
        base: &str,
    ) -> Result<PartCoverReceipt, EngineError> {
        if let Some(path) = path {
            self.check_cover_path(work_id, branch_id, path)?;
        }
        self.write_cover(work_id, branch_id, base, |source| {
            with_part_cover(source, path)
        })
    }

    /// Gives the open part back the header image and the words it had before a change, or none. It is one write over `base`, so a part
    /// that changed since keeps what it has. The file it names need not be there: a part may name a picture that was lost.
    ///
    /// # Errors
    /// When the part is not the open one, its file changed outside since it was read, the path is not a picture in the part's own
    /// folder, or the folder does not let the file be written.
    pub fn restore_part_cover(
        &self,
        work_id: &str,
        branch_id: &str,
        cover: Option<&PartCoverView>,
        base: &str,
    ) -> Result<PartCoverReceipt, EngineError> {
        if let Some(cover) = cover {
            own_picture(branch_id, &cover.path)?;
        }
        self.write_cover(work_id, branch_id, base, |source| {
            let marked = with_part_cover(source, cover.map(|cover| cover.path.as_str()))?;
            match cover.and_then(|cover| cover.alt.as_deref()) {
                Some(alt) => with_part_cover_alt(&marked, alt),
                None => Some(marked),
            }
        })
    }

    /// Says what the header image shows (empty takes the words away).
    ///
    /// # Errors
    /// When the part is not the open one, has no header image, its file changed outside, or the folder does not let it be written.
    pub fn describe_part_cover(
        &self,
        work_id: &str,
        branch_id: &str,
        alt: &str,
        base: &str,
    ) -> Result<PartCoverReceipt, EngineError> {
        self.write_cover(work_id, branch_id, base, |source| {
            with_part_cover_alt(source, alt)
        })
    }

    fn check_cover_path(
        &self,
        work_id: &str,
        branch_id: &str,
        path: &str,
    ) -> Result<(), EngineError> {
        let file = own_picture(branch_id, path)?;
        let directory = Directory::open(&self.state().work(work_id)?)?;
        directory
            .open_regular(&file)
            .map(drop)
            .map_err(|_| EngineError::NotFound(path.to_owned()))
    }

    fn write_cover(
        &self,
        work_id: &str,
        branch_id: &str,
        base: &str,
        change: impl FnOnce(&str) -> Option<String>,
    ) -> Result<PartCoverReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, _) = hold.parts();
        let (open, store) = state.editing(work_id, branch_id)?;
        open.change_front(store, base, change)?;
        Ok(PartCoverReceipt {
            revision: open.hash().to_owned(),
            cover: part_cover(open.document().source()).map(Into::into),
        })
    }
}

/// Whether the branch, whose file holds `source`, names a header image that is not there as a plain file inside the work.
pub(crate) fn cover_is_missing(work: &Directory, branch_id: &str, source: &str) -> bool {
    let Some(cover) = part_cover(source) else {
        return false;
    };
    let folder = Path::new(branch_id)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    work.open_regular(&folder.join(cover.path)).is_err()
}

/// Where in the work the picture `path` names is, when it is a picture in the part's own folder, as the part writes it.
fn own_picture(branch_id: &str, path: &str) -> Result<PathBuf, EngineError> {
    let invalid = || EngineError::Invalid("not a picture of the part".to_owned());
    let folder = assets_folder(branch_id).ok_or_else(invalid)?;
    let own = folder.rsplit('/').next().unwrap_or(&folder);
    let name = path
        .strip_prefix(own)
        .and_then(|rest| rest.strip_prefix('/'))
        .filter(|name| !name.is_empty() && !name.contains(['/', '\\']) && !name.starts_with('.'))
        .filter(|name| shows_as_header(name))
        .ok_or_else(invalid)?;
    Ok(Path::new(&folder).join(name))
}
