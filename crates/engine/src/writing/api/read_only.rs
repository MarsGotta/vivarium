//! The read-only reads a second app uses to show a work: its tree as the desktop's `open_work` returns it,
//! its documents in tree order, and one of them as the Markdown its file holds. Nothing is opened, recovered or written, and the document's id is
//! resolved by the tree and read through the work's own directory, never from a title.

use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::Directory;
use crate::tree;
use crate::tree::payload::WorkView;

/// One document of a work, as the tree lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentListing {
    /// The document's identifier in the tree.
    pub id: String,
    /// What the tree calls it: its number and title.
    pub label: String,
    /// How deep it sits in the tree, 0 for the outermost.
    pub depth: u32,
}

impl Engine {
    /// A work's tree as `open_work` returns it, without opening anything: no interrupted save is put back,
    /// no move is recovered, nothing is indexed and nothing is written. The work is resolved by its id
    /// through the space, never from a title. The space keeps no versions here, because this read never
    /// asks git.
    ///
    /// # Errors
    /// When the app was not launched on a space or the work is not there.
    pub fn work_tree(&self, work_id: &str) -> Result<WorkView, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        Ok(self.work_view(work_id, &work, &directory, false))
    }

    /// The documents of a work in tree order. Nothing is opened and nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space or the work is not there.
    pub fn list_documents(&self, work_id: &str) -> Result<Vec<DocumentListing>, EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work);
        Ok(tree::scan(&work, &kit)
            .into_iter()
            .map(|node| DocumentListing {
                id: node.id,
                label: node.label,
                depth: node.depth,
            })
            .collect())
    }

    /// One document's file as the Markdown it holds, byte for byte. Nothing is opened and nothing is
    /// written.
    ///
    /// # Errors
    /// When the work or the document is not there, or the file is not UTF-8 text.
    pub fn document_markdown(
        &self,
        work_id: &str,
        document_id: &str,
    ) -> Result<String, EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work);
        if !tree::scan(&work, &kit)
            .iter()
            .any(|node| node.id == document_id)
        {
            return Err(EngineError::NotFound(document_id.to_owned()));
        }
        let path = tree::resolve(&work, document_id)
            .ok_or_else(|| EngineError::NotFound(document_id.to_owned()))?;
        let relative = path
            .strip_prefix(&work)
            .map_err(|_| EngineError::NotFound(document_id.to_owned()))?;
        let bytes = Directory::open(&work)?.read(Path::new(relative))?;
        String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))
    }
}
