//! The header image of a part: one picture above the part's text, kept in the part's own front matter
//! (`x-vivarium-cover` and `x-vivarium-cover-alt`) with the file beside the part in `<part-stem>.assets/`.
//!
//! The part's text stays prose only: the picture is no block of it, and changing it never touches the text, so
//! it is allowed on an approved, scheduled or published part too. Pictures only, with the limits every media file has.

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    MediaKind, assets_folder, check_import, media_kind, part_cover, safe_name, with_part_cover,
    with_part_cover_alt,
};

use super::media::{copy_in, refusal};
use super::{Engine, lock};
use crate::error::EngineError;
use crate::store::{self, Directory, Stamp};
use crate::tree;

/// A part's header image, as the editor shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartCoverView {
    /// The picture's path, relative to the part's file.
    pub path: String,
    /// What it shows, when the author said.
    pub alt: Option<String>,
}

impl From<vivarium_core::PartCover> for PartCoverView {
    fn from(cover: vivarium_core::PartCover) -> Self {
        Self {
            path: cover.path,
            alt: cover.alt,
        }
    }
}

/// What changing the header image of the open part returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartCoverReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The header image the part has now.
    pub cover: Option<PartCoverView>,
}

impl Engine {
    /// Copies a picture in beside a part, in `<part-stem>.assets/`, and returns its path relative to the part. Only a picture: a sound or a film, a
    /// HEIC, an empty file or one over 50 MB is refused. The part is not edited; `set_part_cover` does that.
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
        let kind = check_import(file_name, bytes.len()).map_err(refusal)?;
        if kind != MediaKind::Image {
            return Err(EngineError::MediaUnsupported);
        }
        let name = safe_name(file_name).ok_or(EngineError::MediaUnsupported)?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &self.work_kit(&work));
        if !nodes.iter().any(|node| node.id == branch_id) {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        directory
            .open_regular(Path::new(branch_id))
            .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
        let folder = assets_folder(branch_id)
            .ok_or_else(|| EngineError::Invalid("not a part's file".to_owned()))?;
        let _files = store::review::lock_at(&directory)?;
        copy_in(&mut state.store, &directory, &folder, &name, bytes)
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
        let invalid = || EngineError::Invalid("not a picture beside the part".to_owned());
        let folder = assets_folder(branch_id).ok_or_else(invalid)?;
        let own = folder.rsplit('/').next().unwrap_or(&folder);
        let inside = path
            .strip_prefix(own)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|name| {
                !name.is_empty() && !name.contains(['/', '\\']) && !name.starts_with('.')
            });
        if !inside || media_kind(path) != Some(MediaKind::Image) {
            return Err(invalid());
        }
        let directory = Directory::open(&lock(&self.state).work(work_id)?)?;
        directory
            .open_regular(
                &Path::new(&folder).join(path.trim_start_matches(own).trim_start_matches('/')),
            )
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
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let super::State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the part is not the open one".to_owned()))?;
        rewrite(store, open, base, change)?;
        *reported = None;
        Ok(PartCoverReceipt {
            revision: open.hash.clone(),
            cover: part_cover(open.document.source()).map(Into::into),
        })
    }
}

/// Writes the open part with the front matter `change` makes of it, over the bytes it was read as; the text is never touched.
fn rewrite(
    store: &mut crate::store::Store,
    open: &mut super::Open,
    base: &str,
    change: impl FnOnce(&str) -> Option<String>,
) -> Result<(), EngineError> {
    if open.hash != base {
        return Err(EngineError::ExternalEditConflict);
    }
    open.read_revision(base)?;
    let marked = change(open.document.source()).ok_or_else(|| {
        EngineError::Invalid("the part's front matter cannot be edited".to_owned())
    })?;
    if marked != open.document.source() {
        let document = open.document.resplice(marked);
        let revision = store::hash(document.source().as_bytes());
        open.write_from(store, document.source(), base)?;
        open.document = document.into();
        open.hash = revision;
        open.stamp = Stamp::of(&open.path)?;
    }
    Ok(())
}
