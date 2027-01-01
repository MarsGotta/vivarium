use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::kit::species::SPECIES;
use crate::kit::{self, KitData};
use crate::library::api::space::Library;
use crate::library::new_tree::{
    CreatedTree, NewTreeOptions, accepted_root, decided_kind, decision_lines, folder_of,
    not_created, plans, starting_files, tree_prompt, valid_name, valid_root,
};
use crate::library::species;
use crate::phone::api::outbox::tree_record;
use crate::store::{self, Outcome};
use crate::team::assistants::{self, Assistant, OneTurn, Ran, Task};
use crate::tree::draft::{RootDecision, TreeDetails, TreeDraft, TreeReply, what_the_turn_changed};
use crate::writing::event::WritingEvent;

impl Engine {
    /// Returns the installed kit and any new-tree conversation saved for this space.
    ///
    /// # Errors
    /// If the app is not in an author space.
    pub fn new_tree_options(&self) -> Result<NewTreeOptions, EngineError> {
        let state = self.state();
        let drafts = self.tree_drafts(&state.library, state.root()?);
        Ok(NewTreeOptions {
            kits: kit::new_tree_choices()?,
            drafts,
            new_draft_id: random::uuid()?,
        })
    }

    /// Saves a new or previously paused conversation in app settings (on the phone, in its own folder of the space, which never
    /// travels). On the phone a reply of the Mac may have been taken into the saved conversation while the screen held an older
    /// copy: the save keeps every turn the saved one has and this one lacks, with the roots and the Zeed they brought.
    ///
    /// # Errors
    /// If the space, the draft details or its app settings are unavailable.
    pub fn save_tree_draft(&self, draft: &TreeDraft) -> Result<(), EngineError> {
        check_tree_details(&draft.details)?;
        let today = self.today();
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let mut drafts = self.kept_tree_drafts(&state.library, &root)?;
        let saved = drafts.iter().position(|saved| saved.id == draft.id);
        let mut draft = match saved.map(|at| drafts.remove(at)) {
            Some(saved) if self.phone => draft.clone().caught_up(&saved),
            _ => draft.clone(),
        };
        draft.saved = Some(today);
        drafts.push(draft);
        Ok(self.keep_tree_drafts(&mut state.library, &root, &drafts)?)
    }

    /// Discards an explicitly selected paused conversation.
    ///
    /// # Errors
    /// If the space or its app settings are unavailable.
    pub fn discard_tree_draft(&self, id: &str) -> Result<(), EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        Ok(self.forget_tree_draft(&mut state.library, &root, id)?)
    }

    /// Whether a new work of the kit starts with an outline, as `create_tree` writes it: only a kit with a type that holds the
    /// plan has a use for one.
    #[must_use]
    pub fn new_tree_outline(&self, kit_id: &str) -> bool {
        kit::kit_data(kit_id).is_some_and(plans)
    }

    /// The saved conversation `id`, when there is one.
    pub(crate) fn saved_tree_draft(&self, id: &str) -> Option<TreeDraft> {
        let state = self.state();
        let drafts = self.tree_drafts(&state.library, state.root().ok()?);
        drafts.into_iter().find(|draft| draft.id == id)
    }

    /// Takes a reply into the saved conversation `id`, as `TreeDraft::take_reply` does, keeping only the roots of a type its kit
    /// knows. A conversation that is no longer saved takes nothing.
    pub(crate) fn take_tree_reply(
        &self,
        id: &str,
        question: &str,
        mut reply: TreeReply,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let mut drafts = self.kept_tree_drafts(&state.library, &root)?;
        let Some(draft) = drafts.iter_mut().find(|draft| draft.id == id) else {
            return Ok(());
        };
        let kit = check_tree_details(&draft.details)?;
        reply
            .roots
            .retain(|root| valid_root(&kit.root_types, &root.type_id, &root.name));
        draft.take_reply(question, reply);
        Ok(self.keep_tree_drafts(&mut state.library, &root, &drafts)?)
    }

    /// The paused conversations of the space: the app's settings on the Mac, the phone's own file on the phone.
    /// The paused conversations to show: what cannot be read is no draft, and stays as it is.
    fn tree_drafts(&self, library: &Library, root: &std::path::Path) -> Vec<TreeDraft> {
        let read = if self.phone {
            store::phone_record(root, store::TREE_DRAFTS)
        } else {
            library.drafts(root)
        };
        read.noted("tree", "drafts-unreadable").unwrap_or_default()
    }

    /// The same to write them back. On the Mac what cannot be read is an error; the phone, where nobody can mend it, puts it aside
    /// and begins again.
    fn kept_tree_drafts(
        &self,
        library: &Library,
        root: &std::path::Path,
    ) -> io::Result<Vec<TreeDraft>> {
        if self.phone {
            return store::phone_record_anew(root, store::TREE_DRAFTS);
        }
        library.drafts(root)
    }

    fn keep_tree_drafts(
        &self,
        library: &mut Library,
        root: &std::path::Path,
        drafts: &[TreeDraft],
    ) -> io::Result<()> {
        if self.phone {
            return store::set_tree_drafts(root, &serde_json::to_vec(drafts)?);
        }
        library.save_drafts(root, drafts)
    }

    fn forget_tree_draft(
        &self,
        library: &mut Library,
        root: &std::path::Path,
        id: &str,
    ) -> io::Result<()> {
        let mut drafts = self.kept_tree_drafts(library, root)?;
        let count = drafts.len();
        drafts.retain(|draft| draft.id != id);
        if drafts.len() == count {
            return Ok(());
        }
        self.keep_tree_drafts(library, root, &drafts)
    }

    /// Takes one editorial turn without giving the model access to any author files.
    ///
    /// # Errors
    /// If no AI is available or the turn cannot be completed.
    pub async fn discuss_tree(
        &self,
        draft: TreeDraft,
        question: String,
    ) -> Result<TreeReply, EngineError> {
        self.tree_turn(draft, question, OneTurn::TreeReply).await
    }

    /// The same turn as `turn`, which tells whether «Parar» here ends it.
    pub(crate) async fn tree_turn(
        &self,
        draft: TreeDraft,
        question: String,
        turn: OneTurn,
    ) -> Result<TreeReply, EngineError> {
        let kit = check_tree_details(&draft.details)?;
        let prompt = tree_prompt(&draft, &question, &kit.root_types)?;
        let (assistant, ran) = self.tree_assistant()?;
        let asked = (prompt, turn);
        let mut reply: TreeReply = self.programs.one_turn(assistant, asked).await?;
        if reply.answer.trim().is_empty() {
            return Err(EngineError::Invalid("the AI said nothing".to_owned()));
        }
        for root in &mut reply.roots {
            root.by = Some(ran.author().to_owned());
        }
        reply
            .roots
            .retain(|root| valid_root(&kit.root_types, &root.type_id, &root.name));
        (reply.changed, reply.roots_proposed) = what_the_turn_changed(&draft, &reply);
        Ok(reply)
    }

    /// «Parar» of a turn of that conversation: what she said stays unanswered.
    pub fn stop_tree_reply(&self) {
        self.programs.cancel_tree_reply();
    }

    /// Who takes a turn of the conversation that starts a tree, as the space has it chosen, written down
    /// in the space's journal: the tree has no work yet.
    fn tree_assistant(&self) -> Result<(Assistant, Ran), EngineError> {
        let root = self.state().root()?.to_path_buf();
        let model = assistants::model_in(&root, None, Task::Chat, None)?;
        let assistant = self.noted_in_space(model, &root, "new tree")?;
        let ran = assistant.ran();
        Ok((assistant, ran))
    }

    /// Writes a new work through the store and records its first version when enabled.
    ///
    /// # Errors
    /// If the tree details are invalid, the folder is taken, or the work cannot be saved.
    pub fn create_tree(&self, draft: &TreeDraft) -> Result<CreatedTree, EngineError> {
        let kit = check_tree_details(&draft.details)?;
        let id = folder_of(&draft.details.name)?;
        let now = (self.now)();
        let files = work_files(draft, kit, &now)?;
        let _recording = lock(&self.recording);
        let (root, saved, expected) = {
            let mut state = self.state();
            let root = state.root()?.to_path_buf();
            let saved = state
                .store
                .create_work(&root, &id, files)
                .map_err(not_created)?;
            let expected = state.store.keeps_versions(&root);
            (root, saved, expected)
        };
        // Git runs with only the recordings held, so that saves go on meanwhile.
        let outcome = store::record(&root, &saved, expected);
        let mut state = self.state();
        if outcome != Outcome::Failed {
            state.store.finish_creation(&saved);
        }
        self.forget_tree_draft(&mut state.library, &root, &draft.id)
            .noted("tree", "draft-not-forgotten");
        if self.phone {
            // What she decided in its conversation waits for the Mac's record, which no file of the work carries there.
            tree_record::keep_tree_record(&root, &id, &now, &draft.roots);
        }
        let library = self.library_status(&mut state, &root);
        if outcome.is_recorded() {
            self.tell(WritingEvent::VersionsChanged);
        }
        Ok(CreatedTree {
            library,
            version_pending: expected && outcome == Outcome::Failed,
        })
    }
}

fn work_files(
    draft: &TreeDraft,
    kit: &KitData,
    now: &str,
) -> Result<Vec<(PathBuf, String)>, EngineError> {
    let kinds = &kit.root_types;
    let mut files = starting_files(draft, kit);
    if kit::traits(&kit.kit.id).own_levels {
        let levels = draft.details.levels.as_deref().unwrap_or_default();
        let species = species::starting(&kit.kit.id, &draft.details.form, levels)?;
        files.push((SPECIES.into(), species));
    }
    let mut paths = BTreeSet::new();
    for root in &draft.roots {
        if root.decision == RootDecision::Accepted {
            let kind = decided_kind(kinds, &root.idea)?;
            files.push(accepted_root(kind, &root.idea, now, &mut paths));
        }
    }
    let decisions = decision_lines(&draft.roots, kinds, now)?;
    if !decisions.is_empty() {
        files.push((".vivarium/decisions.jsonl".into(), decisions));
    }
    Ok(files)
}

impl Library {
    pub(crate) fn drafts(&self, root: &std::path::Path) -> io::Result<Vec<TreeDraft>> {
        let Some(path) = self.draft_path(root) else {
            return Ok(self.unsaved_drafts.clone());
        };
        match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| unreadable(&path)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn save_drafts(
        &mut self,
        root: &std::path::Path,
        drafts: &[TreeDraft],
    ) -> io::Result<()> {
        if let Some(path) = self.draft_path(root) {
            store::creation::save_app_setting(&path, &serde_json::to_vec(drafts)?)?;
        } else {
            self.unsaved_drafts = drafts.to_vec();
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn draft_path_for_tests(&self, root: &std::path::Path) -> Option<PathBuf> {
        self.draft_path(root)
    }

    fn draft_path(&self, root: &std::path::Path) -> Option<PathBuf> {
        let directory = self.settings.as_ref()?.parent()?;
        let id = store::hash(root.as_os_str().as_encoded_bytes());
        Some(directory.join("new-trees").join(format!("{id}.json")))
    }
}

/// The error of the app's own file of drafts, named without the folders above it, which say who the author is.
fn unreadable(path: &std::path::Path) -> io::Error {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let said = format!("new-trees/{name} cannot be read");
    io::Error::new(io::ErrorKind::InvalidData, said)
}

/// The kit the details choose, when the name is a name and the kit has the form.
fn check_tree_details(details: &TreeDetails) -> Result<&'static KitData, EngineError> {
    let invalid = || EngineError::Invalid("invalid tree details".into());
    let kit = kit::kit_data(&details.kit_id).ok_or_else(invalid)?;
    let known = kit::form_name(&kit.kit.id, &details.form).is_some();
    if valid_name(&details.name) && known {
        Ok(kit)
    } else {
        Err(invalid())
    }
}
