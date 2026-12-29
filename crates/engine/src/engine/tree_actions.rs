use std::path::{Path, PathBuf};
use std::sync::Arc;

use vivarium_core::{Document, Kit, split};

use super::{Engine, archived_branches, branch_node, lock};
use crate::error::EngineError;
use crate::index::Mentions;
use crate::kit::preparation;
use crate::payload::{BranchMove, MovedBranch, Preparation, TreeEdit};
use crate::store::{Moment, Outcome};
use crate::{roots, store, tree};

/// The tree as the folder has it now.
pub(super) fn tree_now(directory: &store::Directory, kit: &Kit) -> TreeEdit {
    let nodes = tree::scan_open(directory, kit);
    TreeEdit {
        nodes: (0..nodes.len())
            .map(|index| branch_node(&nodes, index, kit))
            .collect(),
        archived: archived_branches(directory, kit),
    }
}

impl Engine {
    /// Moves an unpublished leaf and returns the resulting tree.
    ///
    /// # Errors
    /// If the move is invalid, files changed outside Vivarium, or the store cannot complete it.
    pub fn move_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        action: &BranchMove,
    ) -> Result<MovedBranch, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let files = store::review::lock_at(&directory)?;
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id)
            .map(|open| (open.branch_id.clone(), open.hash.clone()));
        let base = open.as_ref().map(|(id, hash)| (id.as_str(), hash.as_str()));
        let kit = self.work_kit(&work);
        let id = tree::move_branch(&mut state.store, &directory, &kit, branch_id, action, base)?;
        let nodes = tree::scan_open(&directory, &kit);
        let into = matches!(action, BranchMove::Into { .. });
        if base.is_some() && (id != branch_id || into) {
            state.open = None;
            state.reported = None;
        }
        let nodes = nodes
            .iter()
            .enumerate()
            .map(|(index, _)| branch_node(&nodes, index, &kit))
            .collect();
        drop(files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(MovedBranch { id, nodes })
    }

    /// Gives a branch a name of the author's own, or takes it away when `name` is `None`. The kit's
    /// label stays; the name shows beside it.
    ///
    /// # Errors
    /// If the name is too long, files changed outside Vivarium, or the store cannot complete it.
    pub fn rename_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        name: Option<&str>,
    ) -> Result<TreeEdit, EngineError> {
        self.edit_tree(work_id, |store, directory, kit, open| {
            tree::rename(store, directory, kit, branch_id, name, open)
        })
    }

    /// Gives a branch another type, or none when `type_id` is `None`. Its text does not change.
    ///
    /// # Errors
    /// If the type is not one of the work's, the branch is published, files changed outside Vivarium,
    /// or the store cannot complete it.
    pub fn set_branch_type(
        &self,
        work_id: &str,
        branch_id: &str,
        type_id: Option<&str>,
    ) -> Result<TreeEdit, EngineError> {
        self.edit_tree(work_id, |store, directory, kit, open| {
            tree::set_type(store, directory, kit, branch_id, type_id, open)
        })
    }

    /// The types the work's branches may have: the kit's and the work's own, with how many branches
    /// have each.
    ///
    /// # Errors
    /// If the work is not there.
    pub fn work_types(&self, work_id: &str) -> Result<crate::WorkTypes, EngineError> {
        let work = self.work(work_id)?;
        Ok(crate::work_types::list(&work, self.kit_for(&work)))
    }

    /// Adds a type to the work or changes one, and returns its identifier.
    ///
    /// # Errors
    /// If the type has no name or too long a one, or the work's settings cannot be written.
    pub fn save_work_type(
        &self,
        work_id: &str,
        info: &crate::TypeInfo,
    ) -> Result<(String, crate::WorkTypes), EngineError> {
        let id = {
            let mut state = lock(&self.state);
            let work = state.work(work_id)?;
            let directory = store::Directory::open(&work)?;
            let _files = store::review::lock_at(&directory)?;
            crate::work_types::save(&mut state.store, &directory, self.kit_for(&work), info)?
        };
        let gender = match info.gender {
            crate::payload::Gender::Masculine => "masculine",
            crate::payload::Gender::Feminine => "feminine",
        };
        let level = crate::templates::SpeciesLevel {
            id: id.clone(),
            singular: info.label.trim().to_owned(),
            plural: info.plural.trim().to_owned(),
            gender: gender.to_owned(),
            numbered: info.numbering != crate::payload::NumberingMode::None,
        };
        self.keep_level(work_id, &id, Some(level))?;
        self.reserve_work(work_id);
        Ok((id, self.work_types(work_id)?))
    }

    /// Takes a type out of the work's settings, once no branch has it.
    ///
    /// # Errors
    /// If a branch still has the type, it is not one the work added or changed, or the settings
    /// cannot be written.
    pub fn remove_work_type(
        &self,
        work_id: &str,
        type_id: &str,
    ) -> Result<crate::WorkTypes, EngineError> {
        {
            let mut state = lock(&self.state);
            let work = state.work(work_id)?;
            let directory = store::Directory::open(&work)?;
            let _files = store::review::lock_at(&directory)?;
            crate::work_types::remove(&mut state.store, &directory, self.kit_for(&work), type_id)?;
        }
        if self
            .kit_for(&self.work(work_id)?)
            .node_type(type_id)
            .is_none()
        {
            self.keep_level(work_id, type_id, None)?;
        }
        self.reserve_work(work_id);
        self.work_types(work_id)
    }

    /// Lends the AI tools the work's types again after they changed.
    fn reserve_work(&self, work_id: &str) {
        let Ok(work) = self.work(work_id) else {
            return;
        };
        let Ok(directory) = store::Directory::open(&work) else {
            return;
        };
        let mut server = lock(&self.server);
        if server.work_id.as_deref() == Some(work_id) {
            server.vivarium = self.work_tools(work_id.to_owned(), directory);
        }
    }

    /// Archives a branch that is not published: its file stays where it is, out of the tree.
    ///
    /// # Errors
    /// If the branch is published or holds a published one, files changed outside Vivarium, or the
    /// store cannot complete it.
    pub fn archive_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        day: &str,
    ) -> Result<TreeEdit, EngineError> {
        self.edit_tree(work_id, |store, directory, kit, open| {
            tree::archive(store, directory, kit, branch_id, day, open)
        })
    }

    /// Deletes a branch that is not published, and all it holds: its file, or its whole folder. What
    /// was saved goes into a version first, with the files that go, and the deletion is a version of
    /// its own: the author gets them back from the history.
    ///
    /// # Errors
    /// If the branch or something it holds is published, the space keeps no versions, files changed
    /// outside Vivarium, or the store cannot complete it. Nothing is deleted then.
    pub fn delete_branch(&self, work_id: &str, branch_id: &str) -> Result<TreeEdit, EngineError> {
        let taken = self.keep_copies_of(work_id, branch_id)?;
        let gone = self.called(work_id, &taken)?;
        let edit = self.edit_tree(work_id, |store, directory, kit, open| {
            tree::delete(store, directory, kit, branch_id, open)
        })?;
        self.forget_branches(work_id, &gone)?;
        self.version(Moment::Now);
        Ok(edit)
    }

    /// Puts what a deletion takes in a version before anything is deleted.
    fn keep_copies_of(&self, work_id: &str, branch_id: &str) -> Result<Vec<PathBuf>, EngineError> {
        let files = {
            let mut state = lock(&self.state);
            let work = state.work(work_id)?;
            let directory = store::Directory::open(&work)?;
            let _files = store::review::lock_at(&directory)?;
            let kit = self.work_kit(&work);
            let open = state
                .open
                .as_ref()
                .filter(|open| open.work_id == work_id)
                .map(|open| (open.branch_id.clone(), open.hash.clone()));
            let base = open.as_ref().map(|(id, hash)| (id.as_str(), hash.as_str()));
            let taken = tree::removal(&directory, &kit, branch_id, base)?;
            if !store::keeps(state.root()?) {
                return Err(EngineError::Invalid(
                    "this space keeps no versions, so nothing is deleted".to_owned(),
                ));
            }
            state.store.keep_copies(&directory, &taken.files);
            taken.files.iter().map(|(path, _)| path.clone()).collect()
        };
        match self.version(Moment::Now) {
            Outcome::Failed => Err(EngineError::SaveFailed(
                "a copy could not be put in the history".to_owned(),
            )),
            _ => Ok(files),
        }
    }

    /// Takes an archived branch back into the tree, as a draft after its siblings.
    ///
    /// # Errors
    /// If the branch is not archived, its container is not in the tree, or the store cannot
    /// complete it.
    pub fn restore_branch(&self, work_id: &str, branch_id: &str) -> Result<TreeEdit, EngineError> {
        self.edit_tree(work_id, |store, directory, kit, _| {
            tree::restore(store, directory, kit, branch_id)
        })
    }

    /// Runs one change to the tree under the files' lock. The branch in the editor is let go, since
    /// its file may have been written: the UI opens it again from what is saved.
    fn edit_tree(
        &self,
        work_id: &str,
        change: impl FnOnce(
            &mut store::Store,
            &store::Directory,
            &vivarium_core::Kit,
            Option<(&str, &str)>,
        ) -> Result<(), EngineError>,
    ) -> Result<TreeEdit, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let files = store::review::lock_at(&directory)?;
        let kit = self.work_kit(&work);
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id)
            .map(|open| (open.branch_id.clone(), open.hash.clone()));
        let base = open.as_ref().map(|(id, hash)| (id.as_str(), hash.as_str()));
        change(&mut state.store, &directory, &kit, base)?;
        if open.is_some() {
            state.open = None;
            state.reported = None;
        }
        let edit = tree_now(&directory, &kit);
        drop(files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(edit)
    }

    /// Reads the local plan, roots and practice guide for the branch currently open.
    ///
    /// # Errors
    /// If the branch is no longer open or its context cannot be read.
    pub fn branch_preparation(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<Preparation>, EngineError> {
        let (space, work, document) = self.preparation_source(work_id, branch_id)?;
        let directory = store::Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan_open(&directory, &kit);
        let Some(at) = unfinished(&nodes, branch_id) else {
            return Ok(None);
        };
        let Some(config) = preparation(&kit) else {
            return Ok(None);
        };
        let plan_label = tree::plan_of(&nodes, at).map_or(config.plan_label.clone(), |plan| {
            crate::kit::plan_label(&nodes[plan].level)
        });
        let plan = plan_prose(&directory, &nodes, at);
        let part_item = part_item(plan.as_deref(), &kit, &nodes, at);
        let practice = read_prose(
            &store::Directory::open(&space)?,
            Path::new(&config.practice_guide),
        );
        let practice_now = practice
            .as_deref()
            .and_then(|guide| vivarium_core::practice_now(guide, &config.practice_now));
        let mentions = Mentions::read_at(directory.clone(), self.root_names(&work)?)?
            .mentioned_in(branch_id, &document);
        let (locations, moves_unread) = moved_parts(&directory);
        let roots = roots::preparation_roots(
            &directory,
            plan.as_deref(),
            &mentions,
            &nodes,
            at,
            &config,
            &locations,
        );
        let preparation = Preparation {
            plan,
            part_item,
            plan_label,
            roots,
            practice,
            practice_now,
            moves_unread,
        };
        Ok((!is_blank(&preparation)).then_some(preparation))
    }

    fn preparation_source(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(PathBuf, PathBuf, Arc<Document>), EngineError> {
        let state = lock(&self.state);
        let work = state.work(work_id)?;
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        Ok((state.root()?.to_owned(), work, open.document.clone()))
    }
}

/// The plan's item for the part at `at`, found by the name the outline's reader recognises.
fn part_item(
    plan: Option<&str>,
    kit: &vivarium_core::Kit,
    nodes: &[tree::Node],
    at: usize,
) -> Option<String> {
    vivarium_core::plan_item(
        &Document::parse(plan?.to_owned()),
        &crate::kit::view_words(kit),
        &tree::outline_known(nodes),
        tree::plan_of(nodes, at),
        at,
    )
}

fn is_blank(preparation: &Preparation) -> bool {
    preparation.plan.is_none()
        && preparation.practice.is_none()
        && preparation.roots.is_empty()
        && !preparation.moves_unread
}

/// Where parts moved, and whether that record could not be read.
fn moved_parts(work: &store::Directory) -> (tree::Locations, bool) {
    tree::Locations::read(work).map_or_else(
        |_| (tree::Locations::default(), true),
        |found| (found, false),
    )
}

/// The open branch while it is still being written: an approved, scheduled or published part is
/// finished, and the card that prepares a part is not shown on it.
fn unfinished(nodes: &[tree::Node], branch_id: &str) -> Option<usize> {
    use crate::payload::NodeStatus::{Approved, Published, Scheduled};
    nodes.iter().position(|node| {
        node.id == branch_id && !matches!(node.shown, Some(Approved | Scheduled | Published))
    })
}

fn plan_prose(work: &store::Directory, nodes: &[tree::Node], at: usize) -> Option<String> {
    tree::plan_of(nodes, at).and_then(|i| read_prose(work, Path::new(&nodes[i].id)))
}

fn read_prose(dir: &store::Directory, path: &Path) -> Option<String> {
    let source = String::from_utf8(dir.read(path).ok()?).ok()?;
    let text = split(&source).body.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
