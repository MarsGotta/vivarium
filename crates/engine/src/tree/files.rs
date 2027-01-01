//! The files of a work beside its tree: what the work is called, its documents and the file an identifier names.

use std::fs;
use std::path::{Path, PathBuf};

use vivarium_core::split;

use crate::base::reads;
use crate::store::layout::{self, DOCUMENTS, document_kind, valid_id};
use crate::tree::payload::WorkDocument;

/// What the work in `folder` is called: its title, or else the name of the folder.
pub(crate) fn work_title(folder: &Path) -> String {
    let source = reads::read_to_string(folder.join("index.md")).unwrap_or_default();
    vivarium_core::field(split(&source).front, "title")
        .unwrap_or_else(|| layout::folder_name(folder))
}

/// Whether an identifier names a Markdown file beside the branches, such as an episode's notes: inside `branches/`, never in
/// an archive. It is a document to read and edit, and no part of the tree.
fn is_notes(id: &str) -> bool {
    valid_id(id) && !id.split('/').any(|part| part == "archive")
}

/// Whether a file that is no part of the tree opens in the editor: one of the work's root documents, or notes.
pub(crate) fn opens_apart_from_the_tree(id: &str) -> bool {
    document_kind(id).is_some() || is_notes(id)
}

/// The work's documents that exist as plain files, in the order the navigator lists them.
pub(crate) fn documents(work: &Path) -> Vec<WorkDocument> {
    DOCUMENTS
        .iter()
        .filter(|(name, _)| {
            fs::symlink_metadata(work.join(name)).is_ok_and(|found| found.file_type().is_file())
        })
        .map(|(name, kind)| WorkDocument {
            id: (*name).to_owned(),
            kind: *kind,
            name: None,
        })
        .collect()
}

/// The file an identifier names, when it is a Markdown file inside the work's `branches/` or one of
/// the work's root documents.
pub(crate) fn resolve(work: &Path, id: &str) -> Option<PathBuf> {
    if !valid_id(id) && document_kind(id).is_none() {
        return None;
    }
    let path = fs::canonicalize(work.join(id)).ok()?;
    path.starts_with(work).then_some(path)
}
