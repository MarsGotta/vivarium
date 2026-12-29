//! The lines the author draws on the map: labelled links between roots, the text links she asks the
//! map not to draw, the suggestions she turns down, and the ends of a relationship. Each is a change
//! to the front matter of one root, written through the store.

use std::path::Path;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::index::{MapEdgeDetail, read_edge};
use crate::payload::RootType;
use crate::roots::{self, LinkChange};
use crate::store::{self, Store};

/// A labelled link as the root that starts it holds it.
pub struct LinkAt<'a> {
    /// The root that starts it.
    pub owner: &'a str,
    /// The root it goes to.
    pub to: &'a str,
    /// What it says ("" when it says nothing).
    pub label: &'a str,
}

/// A destination of a link as the root writes it, before and after it is repaired.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
pub struct LinkRepairText {
    /// As it is written now.
    pub before: String,
    /// As it would be written, or is now that it was repaired.
    pub after: String,
}

impl Engine {
    /// Draws a labelled link from one root to another, keeping it in the root it starts from.
    ///
    /// # Errors
    /// If a root is not one of the work, they are the same root, or the file cannot be edited safely.
    pub fn add_link(
        &self,
        work_id: &str,
        from: &str,
        to: &str,
        label: &str,
    ) -> Result<(), EngineError> {
        self.write_links(work_id, from, |store, work, types| {
            roots::add_link(store, work, types, (from, to), label)
        })
    }

    /// Changes the end or the words of a labelled link.
    ///
    /// # Errors
    /// If the link is not there, or the file cannot be edited safely.
    pub fn change_link(
        &self,
        work_id: &str,
        link: &LinkAt<'_>,
        new_to: Option<&str>,
        new_label: Option<&str>,
    ) -> Result<(), EngineError> {
        let change = LinkChange {
            to: new_to,
            label: new_label,
        };
        self.write_links(work_id, link.owner, |store, work, types| {
            roots::change_link(
                store,
                work,
                types,
                (link.owner, link.to, link.label),
                &change,
            )
        })
    }

    /// Points the links of a root that lead to a file that is not there at another root of the work. With `apply` false it only says what
    /// would be written, exactly as the file would hold it; with it true the root is rewritten through the store.
    ///
    /// # Errors
    /// If the new root is not one of the work, the root has no such link the author can edit, or the file cannot be edited safely.
    pub fn repair_link(
        &self,
        work_id: &str,
        owner: &str,
        broken: &str,
        new_root: &str,
        apply: bool,
    ) -> Result<Vec<LinkRepairText>, EngineError> {
        let mut made = Vec::new();
        let write = |store: &mut Store, work: &Path, types: &[RootType]| {
            made = roots::repair_link(store, work, types, (owner, broken, new_root), apply)?;
            Ok(())
        };
        if apply {
            self.write_links(work_id, owner, write)?;
        } else {
            let mut state = lock(&self.state);
            let work = state.work(work_id)?;
            let _files = store::review::lock(&work)?;
            let mut write = write;
            write(&mut state.store, &work, &self.root_types_for(&work))?;
        }
        Ok(made
            .into_iter()
            .map(|(before, after)| LinkRepairText { before, after })
            .collect())
    }

    /// Takes a labelled link out of the root that starts it.
    ///
    /// # Errors
    /// If the link is not there, or the file cannot be edited safely.
    pub fn remove_link(&self, work_id: &str, link: &LinkAt<'_>) -> Result<(), EngineError> {
        self.write_links(work_id, link.owner, |store, work, types| {
            roots::remove_link(store, work, types, (link.owner, link.to, link.label))
        })
    }

    /// Stops the map from drawing a link in the text of a root. The text keeps the link.
    ///
    /// # Errors
    /// If the text has no such link, or the file cannot be edited safely.
    pub fn hide_text_link(&self, work_id: &str, owner: &str, to: &str) -> Result<(), EngineError> {
        self.write_links(work_id, owner, |store, work, types| {
            roots::hide_text_link(store, work, types, (owner, to))
        })
    }

    /// Turns down the line the scenes suggest from a root to a character: it is not suggested again.
    ///
    /// # Errors
    /// If a root is not one of the work, or the file cannot be edited safely.
    pub fn dismiss_suggestion(
        &self,
        work_id: &str,
        owner: &str,
        to: &str,
    ) -> Result<(), EngineError> {
        self.write_links(work_id, owner, |store, work, types| {
            roots::dismiss_suggestion(store, work, types, (owner, to))
        })
    }

    /// Puts another character in place of one end of a relationship.
    ///
    /// # Errors
    /// If the relationship does not join that end, the new one cannot join it, the pair already has a
    /// relationship, or the file cannot be edited safely.
    pub fn change_relation_end(
        &self,
        work_id: &str,
        relation: &str,
        old: &str,
        new: &str,
    ) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let config = crate::kit::preparation(self.kit_for(&work))
            .ok_or_else(|| EngineError::Invalid("this kit has no relationships".to_owned()))?;
        self.write_links(work_id, relation, |store, work, types| {
            roots::change_relation_end(store, work, types, &config, (relation, old, new))
        })
    }

    /// Changes the words on a relationship.
    ///
    /// # Errors
    /// If the relationship is not there, the label is too long, or the file cannot be edited safely.
    pub fn change_relation_label(
        &self,
        work_id: &str,
        relation: &str,
        label: &str,
    ) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let config = crate::kit::preparation(self.kit_for(&work))
            .ok_or_else(|| EngineError::Invalid("this kit has no relationships".to_owned()))?;
        self.write_links(work_id, relation, |store, work, types| {
            roots::change_relation_label(store, work, types, &config, (relation, label))
        })
    }

    /// What the line between two roots is made of, and how many scenes the two share.
    ///
    /// # Errors
    /// If the work or a root cannot be read.
    pub fn map_edge(
        &self,
        work_id: &str,
        first: &str,
        second: &str,
    ) -> Result<MapEdgeDetail, EngineError> {
        let (space, work) = {
            let state = lock(&self.state);
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        read_edge(
            &space,
            &work,
            (self.kit_for(&work), &self.root_types_for(&work)),
            (first, second),
        )
    }

    /// Runs one change to the front matter of a root, and tells the open map and the open root.
    fn write_links(
        &self,
        work_id: &str,
        owner: &str,
        change: impl FnOnce(&mut Store, &Path, &[RootType]) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        change(&mut state.store, &work, &self.root_types_for(&work))?;
        if state
            .open_root
            .as_ref()
            .is_some_and(|open| open.matches(&work, owner))
        {
            state.open_root = Some(roots::OpenRoot::read(&work, owner)?);
        }
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(())
    }
}
