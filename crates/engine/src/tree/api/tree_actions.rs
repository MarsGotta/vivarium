use std::path::{Path, PathBuf};
use std::sync::Arc;

use vivarium_core::{Document, Kit, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit::payload::{Gender, NumberingMode, TypeInfo, WorkTypes};
use crate::kit::species::{SPECIES, SpeciesEdit, SpeciesLevel};
use crate::kit::{self, preparation};
use crate::library::species::{changed_file, releveled};
use crate::roots;
use crate::store::{self, Change, Moment};
use crate::story::discoveries;
use crate::story::index::Mentions;
use crate::tree::nodes::{archived_branches, branch_node};
use crate::tree::payload::{
    AddOption, AddedBranch, BranchMove, MovedBranch, Preparation, TreeEdit,
};
use crate::tree::types::{self, TypesEdit};
use crate::tree::{self, Planned};
use crate::writing::event::WritingEvent;

/// The tree as the folder has it now.
pub(crate) fn tree_now(directory: &store::Directory, kit: &Kit) -> TreeEdit {
    let nodes = tree::scan_open(directory, kit);
    TreeEdit {
        nodes: (0..nodes.len())
            .map(|index| branch_node(&nodes, index, kit))
            .collect(),
        archived: archived_branches(directory, kit),
    }
}

/// What deleting a branch writes: its files gone and, with them, what the roots said of it. All of it, or nothing is deleted.
pub(crate) fn deletion(
    directory: &store::Directory,
    kit: &Kit,
    branch_id: &str,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let nodes = tree::scan_open(directory, kit);
    let mut planned = tree::delete(directory, kit, branch_id, open)?;
    let gone = discoveries::called(&nodes, &planned.changes);
    let forgotten = discoveries::forgotten_in(directory, &gone)?;
    planned.changes.extend(forgotten);
    Ok(planned)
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
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let kit = self.work_kit(directory.path());
        let nodes = tree::scan_open(directory, &kit);
        let open = state.open.as_ref();
        let base = open.and_then(|open| open.base_in(work_id));
        let planned = tree::move_branch(directory, &nodes, branch_id, action, base)?;
        state.change_tree(directory, &planned)?;
        let nodes = tree::scan_open(directory, &kit);
        let nodes = nodes
            .iter()
            .enumerate()
            .map(|(index, _)| branch_node(&nodes, index, &kit))
            .collect();
        let directory = directory.clone();
        drop(hold);
        self.follow_her_moves(work_id, &planned.moves);
        self.refresh_mentions(directory.path(), work_id);
        Ok(MovedBranch {
            id: planned.to,
            nodes,
        })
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
        self.edit_tree(work_id, |directory, kit, open| {
            tree::rename(directory, kit, branch_id, name, open)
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
        self.edit_tree(work_id, |directory, kit, open| {
            tree::set_type(directory, kit, branch_id, type_id, open)
        })
    }

    /// The types the work's branches may have: the kit's and the work's own, with how many branches
    /// have each.
    ///
    /// # Errors
    /// If the work is not there.
    pub fn work_types(&self, work_id: &str) -> Result<WorkTypes, EngineError> {
        let work = self.work(work_id)?;
        Ok(types::list(&work, self.kit_for(&work)))
    }

    /// Adds a type to the work or changes one, and returns its identifier.
    ///
    /// # Errors
    /// If the type has no name or too long a one, or the work's settings cannot be written.
    pub fn save_work_type(
        &self,
        work_id: &str,
        info: &TypeInfo,
    ) -> Result<(String, WorkTypes), EngineError> {
        let id = self.write_types(work_id, |work, base| {
            let (id, types) = types::saved(work, base, info)?;
            let level = (id.clone(), Some(level_of(&id, info)));
            Ok((id, types, Some(level)))
        })?;
        Ok((id, self.work_types(work_id)?))
    }

    /// Takes a type out of the work's settings, once no branch has it.
    ///
    /// # Errors
    /// If a branch still has the type, it is not one the work added or changed, or the settings
    /// cannot be written.
    pub fn remove_work_type(&self, work_id: &str, type_id: &str) -> Result<WorkTypes, EngineError> {
        self.write_types(work_id, |work, base| {
            let types = types::removed(work, base, type_id)?;
            let kit_has_it = base.node_type(type_id).is_some();
            let level = (!kit_has_it).then(|| (type_id.to_owned(), None));
            Ok(((), types, level))
        })?;
        self.work_types(work_id)
    }

    /// Writes the types of a work where they are said, `.vivarium/types.json` and the levels of `species.md`, both or
    /// neither, over what they were worked out from.
    fn write_types<T>(
        &self,
        work_id: &str,
        change: impl FnOnce(
            &store::Directory,
            &Kit,
        ) -> Result<(T, TypesEdit, Option<Level>), EngineError>,
    ) -> Result<T, EngineError> {
        let held = self.held(work_id)?;
        let done = {
            let _one_at_a_time = lock(&self.recording);
            let (done, changes) = {
                let _hold = self.hold(work_id)?;
                let directory = held.directory();
                let (done, types, level) = change(directory, self.kit_for(directory.path()))?;
                (done, self.types_changes(directory, types, level)?)
            };
            // A new species file is a version of its own, kept with the engine's state let go.
            let new = |one: &Change| one.before.is_none() && one.path == Path::new(SPECIES);
            if changes.iter().any(new) {
                self.keep_before(&held, &changes)?;
            }
            let mut hold = self.hold(work_id)?;
            let (state, directory) = hold.parts();
            state.write_files(directory, &changes)?;
            done
        };
        self.tell(WritingEvent::VersionsChanged);
        Ok(done)
    }

    /// What a change of types writes: `species.md` when its levels change with it, and the types file, which gives it
    /// the name of the outline. Asked with the files locked.
    fn types_changes(
        &self,
        directory: &store::Directory,
        types: TypesEdit,
        level: Option<Level>,
    ) -> Result<Vec<Change>, EngineError> {
        let species = match level {
            Some((id, said)) => {
                let kit = self.work_kit(directory.path());
                let current = types::species_of(directory.path(), directory, &kit);
                let levels = releveled(&current.levels, &id, said);
                let edit = SpeciesEdit::default();
                changed_file(directory, &current, &edit, Some(&levels))?
            }
            None => None,
        };
        let types = types.change(species.is_some())?;
        Ok(species.into_iter().chain([types]).collect())
    }

    /// Archives a branch that is not published: its file stays where it is, out of the tree.
    ///
    /// # Errors
    /// If the branch is published or holds a published one, files changed outside Vivarium, or the
    /// store cannot complete it.
    pub fn archive_branch(&self, work_id: &str, branch_id: &str) -> Result<TreeEdit, EngineError> {
        let day = self.today();
        self.edit_tree(work_id, |directory, kit, open| {
            tree::archive(directory, kit, branch_id, &day, open)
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
        self.keep_copies_of(work_id, branch_id)?;
        let edit = self.edit_tree(work_id, |directory, kit, open| {
            deletion(directory, kit, branch_id, open)
        })?;
        self.version(Moment::Now);
        Ok(edit)
    }

    /// Puts what a deletion takes in a version before anything is deleted.
    pub(crate) fn keep_copies_of(&self, work_id: &str, branch_id: &str) -> Result<(), EngineError> {
        self.keep_before_deleting(work_id, |state, directory| {
            let kit = self.work_kit(directory.path());
            let open = state.open.as_ref();
            let base = open.and_then(|open| open.base_in(work_id));
            Ok(tree::removal(directory, &kit, branch_id, base)?.files)
        })?;
        Ok(())
    }

    /// Takes an archived branch back into the tree, as a draft after its siblings.
    ///
    /// # Errors
    /// If the branch is not archived, its container is not in the tree, or the store cannot
    /// complete it.
    pub fn restore_branch(&self, work_id: &str, branch_id: &str) -> Result<TreeEdit, EngineError> {
        self.edit_tree(work_id, |directory, kit, _| {
            tree::restore(directory, kit, branch_id)
        })
    }

    /// Runs one change to the tree under the files' lock.
    fn edit_tree(
        &self,
        work_id: &str,
        change: impl FnOnce(
            &store::Directory,
            &vivarium_core::Kit,
            Option<(&str, &str)>,
        ) -> Result<Planned, EngineError>,
    ) -> Result<TreeEdit, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let kit = self.work_kit(directory.path());
        let open = state.open.as_ref();
        let base = open.and_then(|open| open.base_in(work_id));
        let planned = change(directory, &kit, base)?;
        state.change_tree(directory, &planned)?;
        let edit = tree_now(directory, &kit);
        let directory = directory.clone();
        drop(hold);
        self.follow_her_moves(work_id, &planned.moves);
        self.refresh_mentions(directory.path(), work_id);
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
            kit::plan_label(&nodes[plan].level)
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
        let state = self.state();
        let work = state.work(work_id)?;
        let open = state
            .opened(work_id, branch_id)
            .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
        Ok((state.root()?.to_owned(), work, open.document().clone()))
    }

    /// What the «Añadir rama» menu offers around `around`, nearest first.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn add_options(
        &self,
        work_id: &str,
        around: Option<&str>,
    ) -> Result<Vec<AddOption>, EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan(&work, &kit);
        Ok(tree::add_options(&nodes, around, &kit))
    }

    /// Adds an empty branch of type `type_id` (or of none) inside the branch `parent_id`, or at the top
    /// of the work when there is none. A parent that is a file becomes a folder. Its file waits for the
    /// next version with the rest of what is saved.
    ///
    /// # Errors
    /// When the work or the parent is not there, or the file cannot be created.
    pub fn add_branch(
        &self,
        work_id: &str,
        parent_id: Option<&str>,
        type_id: Option<&str>,
    ) -> Result<AddedBranch, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let kit = self.work_kit(directory.path());
        let nodes = tree::scan_open(directory, &kit);
        let (planned, parent) = tree::add_branch(directory, &nodes, parent_id, type_id, &kit)?;
        state.change_tree(directory, &planned)?;
        drop(hold);
        self.follow_her_moves(work_id, &planned.moves);
        Ok(AddedBranch {
            id: planned.to,
            parent,
        })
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
        &kit::view_words(kit),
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
    use crate::tree::payload::NodeStatus::{Approved, Published, Scheduled};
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

/// The level of `species.md` that changes with a type: its id, and what it says now, or nothing when it goes.
type Level = (String, Option<SpeciesLevel>);

/// The level a type says it is in `species.md`.
fn level_of(id: &str, info: &TypeInfo) -> SpeciesLevel {
    let gender = match info.gender {
        Gender::Masculine => "masculine",
        Gender::Feminine => "feminine",
    };
    SpeciesLevel {
        id: id.to_owned(),
        singular: info.label.trim().to_owned(),
        plural: info.plural.trim().to_owned(),
        gender: gender.to_owned(),
        numbered: info.numbering != NumberingMode::None,
    }
}
