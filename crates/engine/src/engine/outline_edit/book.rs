//! The outline's file as a change reads it and writes it back, and the helpers that place a paragraph in it.

use std::path::{Path, PathBuf};

use vivarium_core::{MentionNames, insert_block};

use super::{Desk, Done};
use crate::error::EngineError;
use crate::outline_view::{Snapshot, SnapshotInput};
use crate::payload::DocumentKind;
use crate::store::Change;

/// The name a work's outline takes when it has none yet.
const OUTLINE_FILE: &str = "outline.md";
const FRONT: &str = "---\ntype: Outline\n---\n";

/// The outline's file.
pub(super) struct Book {
    pub(super) path: String,
    before: Option<Vec<u8>>,
    pub(super) text: String,
}

impl Book {
    pub(super) fn load(desk: &Desk<'_>) -> Result<Self, EngineError> {
        let path = crate::tree::documents(desk.work)
            .into_iter()
            .find(|document| document.kind == DocumentKind::Outline)
            .map_or_else(|| OUTLINE_FILE.to_owned(), |document| document.id);
        let before = match desk.dir.read(Path::new(&path)) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        if let Some((open, base)) = &desk.open
            && *open == path
            && before
                .as_deref()
                .is_some_and(|bytes| crate::store::hash(bytes) != *base)
        {
            return Err(EngineError::ExternalEditConflict);
        }
        let text = match &before {
            Some(bytes) => String::from_utf8(bytes.clone())
                .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?,
            None => FRONT.to_owned(),
        };
        Ok(Self { path, before, text })
    }

    /// Writes the text when it changed; what was written is given back for «Deshacer».
    pub(super) fn save(self, desk: &mut Desk<'_>, done: &mut Done) -> Result<(), EngineError> {
        if self.before.as_deref() == Some(self.text.as_bytes()) {
            return Ok(());
        }
        let change = Change {
            path: PathBuf::from(&self.path),
            before: self.before,
            after: Some(self.text.into_bytes()),
            permissions: None,
        };
        let changes = vec![change];
        desk.store
            .reorder(desk.dir, &changes)
            .map_err(crate::engine::refused)?;
        done.wrote.push(self.path);
        done.undoable.extend(changes);
        Ok(())
    }

    /// Adds a paragraph after block `after`, or a section for `heading` at the end with it.
    pub(super) fn put(&mut self, after: Option<usize>, heading: &str, paragraph: &str) {
        match after {
            Some(after) => self.text = insert_block(&self.text, Some(after), paragraph),
            None => {
                let headed = insert_block(&self.text, None, &format!("## {heading}"));
                self.text = insert_block(&headed, None, paragraph);
            }
        }
    }
}

/// The names of the work's roots, as the outline's reader finds them.
pub(super) fn names(desk: &Desk<'_>) -> MentionNames {
    crate::engine::document_views::names_of(desk.catalogue)
}

/// The tree and `text` as they stand now.
pub(super) fn snapshot(desk: &Desk<'_>, text: &str) -> Snapshot {
    let names = names(desk);
    Snapshot::take(
        &SnapshotInput {
            work: desk.work,
            dir: desk.dir,
            kit: desk.kit,
            config: desk.config,
            words: desk.words,
            names: &names,
        },
        text,
    )
}
