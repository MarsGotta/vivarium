//! A level put on top of the division of a tree, or taken away (P28, E153). The branches keep their
//! order and their words; the names of what is taken away go to a note of the notebook.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, State};
use crate::kit::species::{SpeciesEdit, SpeciesLevel, SpeciesView};
use crate::library::species::checked;
use crate::notebook::{self, NewEntry};
use crate::store::{self, Change, Directory, Moment};
use crate::story::discoveries;
use crate::tree::api::level_undo::LevelUndo;
use crate::tree::payload::BranchMove;
use crate::tree::{self, Node, Planned};
use crate::writing::event::WritingEvent;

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
    /// When there are three levels already, something is published, or a file cannot be written. Nothing changes then.
    pub fn add_level(
        &self,
        work_id: &str,
        level: &SpeciesLevel,
    ) -> Result<SpeciesView, EngineError> {
        let current = self.species(work_id)?;
        if current.levels.len() >= LEVELS {
            return Err(invalid("a tree names three levels at most"));
        }
        let top = self.top_branches(work_id)?;
        let mut levels = current.levels.clone();
        levels.insert(
            0,
            SpeciesLevel {
                id: String::new(),
                ..level.clone()
            },
        );
        let levels = checked(&levels, &current.levels)?;
        let new = levels[0].id.clone();
        self.version(Moment::Now);
        self.relevel(work_id, (&current, levels), |steps, species| {
            steps.write(species)?;
            if top.is_empty() {
                return Ok(());
            }
            steps.gather(&new, &top)
        })
    }

    /// Takes a level away, never the one the text is written in. What its branches held stays where
    /// they were, in the same order, and their names and their own words are kept in a note.
    ///
    /// # Errors
    /// When it is the last level, something of it is published or set aside, or a file cannot be written. Nothing
    /// changes then.
    pub fn remove_level(
        &self,
        work_id: &str,
        level_id: &str,
        note_title: &str,
    ) -> Result<SpeciesView, EngineError> {
        let current = self.species(work_id)?;
        let levels = without(&current.levels, level_id)?;
        self.keep_what_goes(work_id, level_id)?;
        self.version(Moment::Now);
        let view = self.relevel(work_id, (&current, levels), |steps, species| {
            steps.dissolve(note_title, level_id)?;
            steps.write(species)
        })?;
        self.version(Moment::Now);
        Ok(view)
    }

    /// A branch is only deleted once a version holds what it held: kept before anything moves, and refused by the first where the space keeps none.
    fn keep_what_goes(&self, work_id: &str, level_id: &str) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let groups = groups_of_level(&Directory::open(&work)?, &self.work_kit(&work), level_id)?;
        for (group, _) in &groups {
            self.keep_copies_of(work_id, group)?;
        }
        Ok(())
    }

    /// Writes a change of levels and what it does to the branches step by step under one lock, so that nothing comes in
    /// between. A step that fails takes back the ones before it; when none does, «Deshacer» takes back all of them.
    fn relevel(
        &self,
        work_id: &str,
        (current, levels): (&SpeciesView, Vec<SpeciesLevel>),
        run: impl FnOnce(&mut Steps<'_>, &[Change]) -> Result<(), EngineError>,
    ) -> Result<SpeciesView, EngineError> {
        let edit = SpeciesEdit {
            levels: Some(levels),
            ..SpeciesEdit::default()
        };
        let held = self.held(work_id)?;
        let moved;
        {
            let _one_at_a_time = lock(&self.recording);
            let species = {
                let _hold = self.hold(work_id)?;
                let levels = edit.levels.as_deref();
                self.species_changes(held.directory(), (current, &edit), levels)?
            };
            self.keep_before(&held, &species)?;
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let mut steps = Steps {
                engine: self,
                state,
                work,
                work_id,
                done: Vec::new(),
                moved: Vec::new(),
            };
            match run(&mut steps, &species) {
                Ok(()) => {
                    let done = std::mem::take(&mut steps.done);
                    moved = std::mem::take(&mut steps.moved);
                    steps.state.level_undo = Some(LevelUndo::of(work_id, work, done, &moved)?);
                }
                Err(error) => {
                    steps.state.take_back_steps(work, &steps.done);
                    return Err(error);
                }
            }
        }
        self.tell(WritingEvent::VersionsChanged);
        self.follow_her_moves(work_id, &moved);
        self.refresh_mentions(&held.work, work_id);
        self.species(work_id)
    }

    fn top_branches(&self, work_id: &str) -> Result<Vec<String>, EngineError> {
        let work = self.work(work_id)?;
        let nodes = tree::scan_open(&Directory::open(&work)?, &self.work_kit(&work));
        if nodes.iter().any(Node::published) {
            return Err(invalid("what is published does not move"));
        }
        let top = nodes.iter().filter(|node| node.parent.is_none());
        Ok(top.map(|node| node.id.clone()).collect())
    }
}

fn without(levels: &[SpeciesLevel], level_id: &str) -> Result<Vec<SpeciesLevel>, EngineError> {
    let mut levels = levels.to_vec();
    let Some(at) = levels.iter().position(|level| level.id == level_id) else {
        return Err(EngineError::NotFound(level_id.to_owned()));
    };
    levels.remove(at);
    Ok(levels)
}

/// The steps of a change of levels, and everything they have written so far.
struct Steps<'a> {
    engine: &'a Engine,
    state: &'a mut State,
    work: &'a Directory,
    work_id: &'a str,
    done: Vec<Change>,
    /// Where each file that changed place went, one step after another.
    moved: Vec<(String, String)>,
}

impl Steps<'_> {
    fn write(&mut self, changes: &[Change]) -> Result<(), EngineError> {
        self.state.write_step(self.work, changes, &mut self.done)
    }

    fn tree(&mut self, planned: &Planned) -> Result<(), EngineError> {
        self.write(&planned.changes)?;
        planned.tidy(self.work);
        self.moved.extend_from_slice(&planned.moves);
        Ok(())
    }

    fn kit(&self) -> Cow<'_, Kit> {
        self.engine.work_kit(self.work.path())
    }

    fn nodes(&self) -> Vec<Node> {
        tree::scan_open(self.work, &self.kit())
    }

    /// The open document and its revision, which the tree's changes check.
    fn open(&self) -> Option<(&str, &str)> {
        let open = self.state.open.as_ref();
        open.and_then(|open| open.base_in(self.work_id))
    }

    fn move_branch(&mut self, id: &str, action: &BranchMove) -> Result<String, EngineError> {
        let planned = tree::move_branch(self.work, &self.nodes(), id, action, self.open())?;
        self.tree(&planned)?;
        Ok(planned.to)
    }

    /// Makes a branch of the new level and puts the ones that were on top inside it.
    fn gather(&mut self, level_id: &str, top: &[String]) -> Result<(), EngineError> {
        let (planned, _) =
            tree::add_branch(self.work, &self.nodes(), None, Some(level_id), &self.kit())?;
        self.tree(&planned)?;
        let mut target = planned.to;
        for id in top {
            let into = BranchMove::Into {
                target: target.clone(),
            };
            let moved = self.move_branch(id, &into)?;
            // A branch that was one file is a folder from the first one that goes in.
            let nodes = self.nodes();
            let holder = nodes.iter().find(|node| node.id == moved);
            if let Some(parent) = holder.and_then(|node| node.parent) {
                target.clone_from(&nodes[parent].id);
            }
        }
        Ok(())
    }

    /// Lets what the level's branches held take their place, keeps in a note their names and words, and deletes them.
    fn dissolve(&mut self, note_title: &str, level_id: &str) -> Result<(), EngineError> {
        let groups = groups_of_level(self.work, &self.kit(), level_id)?;
        if groups.is_empty() {
            return Ok(());
        }
        let mut said = Vec::new();
        for (group, own) in &groups {
            self.scatter(group)?;
            said.push(self.with_the_rest(group, own)?);
        }
        self.note(note_title, &said)?;
        let mut gone = Vec::new();
        for (group, _) in &groups {
            gone.push(self.delete(group)?);
        }
        self.write(&discoveries::forgotten_in(self.work, &gone)?)
    }

    /// Puts what a branch holds beside it, in order.
    fn scatter(&mut self, group: &str) -> Result<(), EngineError> {
        loop {
            let nodes = self.nodes();
            let at = nodes.iter().position(|node| node.id == group);
            let Some(child) = nodes
                .iter()
                .find(|node| node.parent.is_some() && node.parent == at)
            else {
                return Ok(());
            };
            let before = BranchMove::Before {
                target: group.to_owned(),
            };
            self.move_branch(&child.id, &before)?;
        }
    }

    /// What the note says of a branch: its name and words, then every other text its folder still holds, which is deleted
    /// with it.
    fn with_the_rest(&self, group: &str, own: &str) -> Result<String, EngineError> {
        let taken = tree::removal(self.work, &self.kit(), group, self.open())?;
        let mut said = vec![own.to_owned()];
        for (_, bytes) in taken
            .files
            .iter()
            .filter(|(path, _)| path != Path::new(group))
        {
            said.push(words_of(bytes)?.to_owned());
        }
        said.retain(|words| !words.is_empty());
        Ok(said.join("\n\n"))
    }

    /// Deletes an emptied branch, and says its identifier and how it was called.
    fn delete(&mut self, group: &str) -> Result<(String, String), EngineError> {
        let nodes = self.nodes();
        let at = nodes
            .iter()
            .position(|node| node.id == group)
            .ok_or_else(|| EngineError::NotFound(group.to_owned()))?;
        let label = discoveries::label(&nodes, at);
        let planned = tree::delete(self.work, &self.kit(), group, self.open())?;
        self.tree(&planned)?;
        Ok((group.to_owned(), label))
    }

    fn note(&mut self, title: &str, said: &[String]) -> Result<(), EngineError> {
        let body = format!("{}\n", said.join("\n\n"));
        let config = self.engine.notebook_config(self.work.path())?;
        let today = self.engine.today();
        let new = NewEntry {
            kind: NOTE,
            title,
            date: &today,
            body: &body,
            about: None,
            conversation: None,
        };
        let entry = notebook::create(&mut self.state.store, self.work, &config, &new)?;
        let path = PathBuf::from(entry.id);
        let written = Change {
            after: Some(self.work.read(&path)?),
            path,
            before: None,
            permissions: None,
        };
        store::follow_on(&mut self.done, &[written]);
        Ok(())
    }
}

/// The branches of a level, with what the note says of each: its name and its own words.
fn groups_of_level(
    work: &Directory,
    kit: &Kit,
    level_id: &str,
) -> Result<Vec<(String, String)>, EngineError> {
    if kit
        .node_type(level_id)
        .is_none_or(|kind| kind.children.is_empty())
    {
        return Err(invalid("the level the text is written in stays"));
    }
    let nodes = tree::scan_open(work, kit);
    let archived = tree::scan_archived(work, kit);
    let mut groups = Vec::new();
    for node in nodes.iter().filter(|node| node.level.id == level_id) {
        let folder = node.id.strip_suffix("branch.md");
        let set_aside =
            folder.is_some_and(|folder| archived.iter().any(|one| one.id.starts_with(folder)));
        if node.published() || set_aside {
            return Err(invalid("a branch of this level holds what cannot move"));
        }
        groups.push((node.id.clone(), noted(work, node)?));
    }
    Ok(groups)
}

/// A branch in the note: its name as a heading, and the words of its own under it.
fn noted(directory: &Directory, node: &Node) -> Result<String, EngineError> {
    let bytes = directory.read(Path::new(&node.id))?;
    let words = words_of(&bytes)?;
    Ok(if words.is_empty() {
        format!("## {}", node.label)
    } else {
        format!("## {}\n\n{words}", node.label)
    })
}

fn words_of(bytes: &[u8]) -> Result<&str, EngineError> {
    let source = std::str::from_utf8(bytes).map_err(|_| invalid("the branch is not text"))?;
    Ok(split(source).body.trim())
}
