//! A level put on top of the division of a tree, or taken away (P28, E153). The branches keep their
//! order and their words; the names of what is taken away go to a note of the notebook.

use std::path::Path;

use vivarium_core::split;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::notebook::{self, NewEntry};
use crate::payload::BranchMove;
use crate::store::{self, Directory, Moment};
use crate::templates::{SpeciesEdit, SpeciesLevel, SpeciesView};
use crate::tree::{self, Node};

/// The most levels a tree may name.
const LEVELS: usize = 3;
const NOTE: &str = "note";

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

impl Engine {
    /// Names a level above the others. When the tree has branches, they go inside one new branch of it,
    /// in the order they had.
    ///
    /// # Errors
    /// When there are three levels already, something is published, or a file cannot be written.
    pub fn add_level(
        &self,
        work_id: &str,
        level: &SpeciesLevel,
    ) -> Result<SpeciesView, EngineError> {
        let mut levels = self.species(work_id)?.levels;
        if levels.len() >= LEVELS {
            return Err(invalid("a tree names three levels at most"));
        }
        let top = self.top_branches(work_id)?;
        levels.insert(
            0,
            SpeciesLevel {
                id: String::new(),
                ..level.clone()
            },
        );
        self.version(Moment::Now);
        let before = self.snapshot(work_id)?;
        let view = self.name_levels(work_id, levels)?;
        if let (Some(new), false) = (view.levels.first(), top.is_empty()) {
            self.gather(work_id, &new.id, &top)?;
        }
        self.keep_undo(work_id, before)?;
        Ok(view)
    }

    /// Takes a level away, never the one the text is written in. What its branches held stays where
    /// they were, in the same order, and their names and their own words are kept in a note.
    ///
    /// # Errors
    /// When it is the last level, something of it is published or set aside, or a file cannot be written.
    pub fn remove_level(
        &self,
        work_id: &str,
        level_id: &str,
        note_title: &str,
    ) -> Result<SpeciesView, EngineError> {
        let levels = self.levels_without(work_id, level_id)?;
        let groups = self.groups_of_level(work_id, level_id)?;
        self.versions_keep(groups.is_empty())?;
        self.version(Moment::Now);
        let before = self.snapshot(work_id)?;
        self.dissolve(work_id, note_title, &groups)?;
        let view = self.name_levels(work_id, levels)?;
        self.keep_undo(work_id, before)?;
        Ok(view)
    }

    fn levels_without(
        &self,
        work_id: &str,
        level_id: &str,
    ) -> Result<Vec<SpeciesLevel>, EngineError> {
        let mut levels = self.species(work_id)?.levels;
        let Some(at) = levels.iter().position(|level| level.id == level_id) else {
            return Err(EngineError::NotFound(level_id.to_owned()));
        };
        levels.remove(at);
        Ok(levels)
    }

    /// Keeps the names of the level's branches in a note and lets what they held take their place.
    fn dissolve(
        &self,
        work_id: &str,
        note_title: &str,
        groups: &[(String, String)],
    ) -> Result<(), EngineError> {
        if !groups.is_empty() {
            self.keep_names(work_id, note_title, groups)?;
        }
        for group in groups {
            self.scatter(work_id, &group.0)?;
        }
        Ok(())
    }

    /// A branch is only deleted where versions keep what it held: asked before anything moves.
    fn versions_keep(&self, nothing_to_delete: bool) -> Result<(), EngineError> {
        if nothing_to_delete || store::keeps(lock(&self.state).root()?) {
            return Ok(());
        }
        Err(invalid(
            "this space keeps no versions, so nothing is deleted",
        ))
    }

    fn name_levels(
        &self,
        work_id: &str,
        levels: Vec<SpeciesLevel>,
    ) -> Result<SpeciesView, EngineError> {
        let edit = SpeciesEdit {
            levels: Some(levels),
            ..SpeciesEdit::default()
        };
        self.set_species(work_id, &edit)
    }

    fn nodes(&self, work_id: &str) -> Result<(Directory, Vec<Node>), EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan_open(&directory, &kit);
        Ok((directory, nodes))
    }

    fn top_branches(&self, work_id: &str) -> Result<Vec<String>, EngineError> {
        let (_, nodes) = self.nodes(work_id)?;
        if nodes.iter().any(Node::published) {
            return Err(invalid("what is published does not move"));
        }
        let top = nodes.iter().filter(|node| node.parent.is_none());
        Ok(top.map(|node| node.id.clone()).collect())
    }

    /// Makes a branch of the new level and puts the ones that were on top inside it.
    fn gather(&self, work_id: &str, level_id: &str, top: &[String]) -> Result<(), EngineError> {
        let mut target = self.add_branch(work_id, None, Some(level_id))?.id;
        for id in top {
            let into = BranchMove::Into {
                target: target.clone(),
            };
            let moved = self.move_branch(work_id, id, &into)?.id;
            // A branch that was one file is a folder from the first one that goes in.
            let (_, nodes) = self.nodes(work_id)?;
            let holder = nodes.iter().find(|node| node.id == moved);
            if let Some(parent) = holder.and_then(|node| node.parent) {
                target.clone_from(&nodes[parent].id);
            }
        }
        Ok(())
    }

    /// The branches of a level, with what the note says of each: its name and its own words.
    fn groups_of_level(
        &self,
        work_id: &str,
        level_id: &str,
    ) -> Result<Vec<(String, String)>, EngineError> {
        let (directory, nodes) = self.nodes(work_id)?;
        let kit = self.work_kit(&self.work(work_id)?);
        if kit
            .node_type(level_id)
            .is_none_or(|kind| kind.children.is_empty())
        {
            return Err(invalid("the level the text is written in stays"));
        }
        let archived = tree::scan_archived(&directory, &kit);
        let mut groups = Vec::new();
        for node in nodes.iter().filter(|node| node.level.id == level_id) {
            let folder = node.id.strip_suffix("branch.md");
            let set_aside =
                folder.is_some_and(|folder| archived.iter().any(|one| one.id.starts_with(folder)));
            if node.published() || set_aside {
                return Err(invalid("a branch of this level holds what cannot move"));
            }
            groups.push((node.id.clone(), noted(&directory, node)?));
        }
        Ok(groups)
    }

    /// Puts what a branch holds beside it, in order, and deletes the branch.
    fn scatter(&self, work_id: &str, group: &str) -> Result<(), EngineError> {
        loop {
            let (_, nodes) = self.nodes(work_id)?;
            let at = nodes.iter().position(|node| node.id == group);
            let Some(child) = nodes
                .iter()
                .find(|node| node.parent.is_some() && node.parent == at)
            else {
                break;
            };
            let before = BranchMove::Before {
                target: group.to_owned(),
            };
            self.move_branch(work_id, &child.id.clone(), &before)?;
        }
        self.delete_branch(work_id, group).map(|_| ())
    }

    fn keep_names(
        &self,
        work_id: &str,
        title: &str,
        groups: &[(String, String)],
    ) -> Result<(), EngineError> {
        let body: Vec<&str> = groups.iter().map(|(_, said)| said.as_str()).collect();
        let body = format!("{}\n", body.join("\n\n"));
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let config = self.notebook_config(&path)?;
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let today = self.today();
        let new = NewEntry {
            kind: NOTE,
            title,
            date: &today,
            body: &body,
            about: None,
            conversation: None,
        };
        notebook::create(&mut state.store, &work, &config, &new).map(|_| ())
    }
}

/// A branch in the note: its name as a heading, and the words of its own under it.
fn noted(directory: &Directory, node: &Node) -> Result<String, EngineError> {
    let bytes = directory.read(Path::new(&node.id))?;
    let source = String::from_utf8(bytes).map_err(|_| invalid("the branch is not text"))?;
    let words = split(&source).body.trim();
    Ok(if words.is_empty() {
        format!("## {}", node.label)
    } else {
        format!("## {}\n\n{words}", node.label)
    })
}
